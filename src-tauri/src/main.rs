//! @see https://v2.tauri.app/plugin/autostart/
//! @see https://v2.tauri.app/plugin/window-state/
//! @see https://v2.tauri.app/develop/calling-rust/
//! @see https://docs.rs/tauri/latest/tauri/enum.RunEvent.html
//! @see https://ss64.com/mac/open.html

mod account;
mod callback;
mod config;
mod error;
mod http;
mod installer;
mod keychain;
mod menu;
mod shortcut;
mod tasks;
mod tray;
mod updates;
mod window;

use std::process::{self, Command};

use tauri::{AppHandle, RunEvent, WindowEvent, generate_handler};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_window_state::StateFlags;

use crate::{error::AppError, tasks::Team};

/// Argument with which the system starts the app at login.
const LOGIN_ARGUMENT: &str = "--login";

/// Language of the interface.
const LANGUAGE: &str = "en";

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
    window::show(&app);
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

/// Opens the documentation.
#[tauri::command(async)]
fn open_docs() -> Result<(), AppError> {
    open_url(config::DOCS_URL)
}

/// Returns the number of the new version if there is one.
#[tauri::command]
async fn find_update(app: AppHandle) -> Result<Option<String>, AppError> {
    let update = updates::find(&app).await?;
    Ok(update.map(|update| update.version))
}

/// Installs the new version and restarts the app.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), AppError> {
    updates::install(&app).await
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![LOGIN_ARGUMENT]),
        ))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION)
                .build(),
        )
        .invoke_handler(generate_handler![
            list_teams,
            create_task,
            sign_in,
            sign_out,
            open_website,
            open_docs,
            find_update,
            install_update,
            window::get_state,
            window::set_shortcut,
            window::set_launch_at_login,
            window::dismiss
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
            let app = app.handle();
            if installer::move_to_applications(app, LANGUAGE) {
                process::exit(0);
            }
            shortcut::start(app);
            menu::create(app)?;
            tray::create(app)?;
            if !std::env::args().any(|argument| argument == LOGIN_ARGUMENT) {
                window::show(app);
                installer::offer_removal(app, LANGUAGE);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::Reopen { .. } = event {
                window::show(app);
            }
        });
}
