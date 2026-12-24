//! @see https://v2.tauri.app/plugin/autostart/
//! @see https://v2.tauri.app/plugin/window-state/
//! @see https://v2.tauri.app/develop/calling-rust/
//! @see https://docs.rs/tauri/latest/tauri/enum.RunEvent.html
//! @see https://ss64.com/mac/open.html

mod account;
mod board;
mod callback;
mod config;
mod error;
mod http;
mod installer;
mod keychain;
mod language;
mod menu;
mod messages;
mod shortcut;
mod tasks;
mod tray;
mod updates;
mod window;

use std::process::{self, Command};

use tauri::{AppHandle, Manager, RunEvent, WindowEvent, generate_handler};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_window_state::StateFlags;

use crate::{error::AppError, tasks::Team};

/// Argument with which the system starts the app at login.
const LOGIN_ARGUMENT: &str = "--login";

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

/// Signs the user in through the browser and shows the board.
#[tauri::command(async)]
fn sign_in(app: AppHandle) -> Result<(), AppError> {
    account::sign_in(open_url)?;
    language::refresh(&app);
    open_board(app);
    Ok(())
}

/// Signs the user out.
#[tauri::command(async)]
fn sign_out(app: AppHandle) -> Result<(), AppError> {
    board::close(&app);
    account::sign_out()
}

/// Hides the small window and shows the board.
#[tauri::command(async)]
fn open_board(app: AppHandle) {
    if let Some(entry) = app.get_webview_window(window::LABEL)
        && let Err(error) = entry.hide()
    {
        eprintln!("Failed to hide the window: {error}");
    }
    board::open(&app);
}

/// Opens the documentation.
#[tauri::command(async)]
fn open_docs() -> Result<(), AppError> {
    open_url(language::texts().docs_url)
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
            open_board,
            open_docs,
            find_update,
            install_update,
            window::get_state,
            window::set_shortcut,
            window::set_launch_at_login,
            window::dismiss
        ])
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                if let Err(error) = window.hide() {
                    eprintln!("Failed to hide the window: {error}");
                }
            }
            WindowEvent::Focused(true) => {
                updates::refresh(window.app_handle());
                language::refresh(window.app_handle());
            }
            WindowEvent::Resized(_) if window.label() == board::LABEL => {
                board::show_fullscreen(window.app_handle());
            }
            _ => {}
        })
        .setup(|app| {
            let app = app.handle();
            language::start(app);
            if installer::move_to_applications(app, language::texts().language) {
                process::exit(0);
            }
            shortcut::start(app);
            menu::create(app)?;
            tray::create(app)?;
            language::refresh(app);
            updates::watch(app);
            board::keep_signed_in(app);
            if !std::env::args().any(|argument| argument == LOGIN_ARGUMENT) {
                board::open(app);
                installer::offer_removal(app, language::texts().language);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let RunEvent::Reopen { .. } = event {
                board::open(app);
            }
        });
}
