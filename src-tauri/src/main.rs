//! @see https://v2.tauri.app/plugin/global-shortcut/
//! @see https://v2.tauri.app/develop/calling-rust/
//! @see https://docs.rs/tauri/latest/tauri/enum.RunEvent.html
//! @see https://ss64.com/mac/open.html

mod account;
mod callback;
mod config;
mod error;
mod http;
mod keychain;
mod tasks;
mod tray;
mod updates;

use std::process::Command;

use tauri::{AppHandle, Manager, RunEvent, WindowEvent, generate_handler};
use tauri_plugin_global_shortcut::{
    Builder, Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

use crate::{error::AppError, tasks::Team};

/// Label of the window with the entry field.
const WINDOW: &str = "main";

/// Returns the global shortcut that opens the entry field.
fn get_shortcut() -> Shortcut {
    Shortcut::new(
        Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER),
        Code::KeyK,
    )
}

/// Opens an address in the default browser.
fn open_url(url: &str) -> Result<(), AppError> {
    let status = Command::new("/usr/bin/open")
        .arg(url)
        .status()
        .map_err(AppError::other)?;
    if status.success() {
        Ok(())
    } else {
        Err(AppError::other("the browser did not open"))
    }
}

/// Shows the window over the other apps and gives it the focus.
fn show_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(WINDOW) else {
        return;
    };
    let result = app
        .show()
        .and_then(|_| window.unminimize())
        .and_then(|_| window.show())
        .and_then(|_| window.set_focus());
    if let Err(error) = result {
        eprintln!("Failed to show the window: {error}");
    }
}

/// Returns the teams of the signed-in user.
#[tauri::command(async)]
fn list_teams() -> Result<Vec<Team>, AppError> {
    tasks::list_teams()
}

/// Creates a task and returns its number.
#[tauri::command(async)]
fn create_task(team_id: String, title: String) -> Result<u32, AppError> {
    tasks::create(&team_id, &title)
}

/// Signs the user in through the browser and returns to the window.
#[tauri::command(async)]
fn sign_in(app: AppHandle) -> Result<(), AppError> {
    account::sign_in(open_url)?;
    show_window(&app);
    Ok(())
}

/// Signs the user out.
#[tauri::command(async)]
fn sign_out() -> Result<(), AppError> {
    account::sign_out()
}

/// Opens the website, on the board of a team if it is given.
#[tauri::command(async)]
fn open_website(team_id: Option<String>) -> Result<(), AppError> {
    let mut url = url::Url::parse(config::KOLAS_URL).map_err(AppError::other)?;
    if let Some(id) = team_id {
        url.query_pairs_mut().append_pair("team", &id);
    }
    open_url(url.as_str())
}

/// Tells whether the global shortcut belongs to this app.
#[tauri::command]
fn has_shortcut(app: AppHandle) -> bool {
    app.global_shortcut().is_registered(get_shortcut())
}

/// Hides the app and returns the focus to the previous one.
#[tauri::command]
fn dismiss(app: AppHandle) -> tauri::Result<()> {
    app.hide()
}

/// Tells whether a new version is available.
#[tauri::command]
async fn has_update(app: AppHandle) -> Result<bool, AppError> {
    updates::find(&app).await.map(|update| update.is_some())
}

/// Installs the new version and restarts the app.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), AppError> {
    updates::install(&app).await
}

fn main() {
    tauri::Builder::default()
        .plugin(Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(generate_handler![
            list_teams,
            create_task,
            sign_in,
            sign_out,
            open_website,
            has_shortcut,
            dismiss,
            has_update,
            install_update
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Err(error) = window.hide() {
                    eprintln!("Failed to hide the window: {error}");
                }
            }
        })
        .setup(|app| {
            tray::create(app.handle())?;
            let shortcut = get_shortcut();
            let registration =
                app.global_shortcut()
                    .on_shortcut(shortcut, |app, _shortcut, event| {
                        if event.state() == ShortcutState::Pressed {
                            show_window(app);
                        }
                    });
            if let Err(error) = registration {
                eprintln!("Global shortcut {shortcut} is not available: {error}");
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::Reopen { .. } = event {
                show_window(app);
            }
        });
}
