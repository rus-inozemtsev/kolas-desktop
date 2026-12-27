//! @see https://github.com/rus-inozemtsev/plotno-desktop
//! @see https://github.com/rus-inozemtsev/plotno-updater#other-restarts
//! @see https://v2.tauri.app/plugin/autostart/
//! @see https://v2.tauri.app/plugin/window-state/
//! @see https://v2.tauri.app/develop/calling-rust/
//! @see https://github.com/rus-inozemtsev/plotno-updater#use
//! @see https://docs.rs/tauri/latest/tauri/enum.RunEvent.html
//! @see https://ss64.com/mac/open.html

mod account;
mod api;
mod board;
mod config;
mod downloads;
mod error;
mod http;
mod language;
mod menu;
mod messages;
mod scheme;
mod shortcut;
mod tray;
mod window;

use std::process::{self, Command};

use plotno_desktop::{installer, shortcuts};
use plotno_updater::relaunch::open_after_exit;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent, generate_handler};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_window_state::StateFlags;

use crate::{account::ACCOUNT, error::AppError};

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

/// Signs the user in through the browser and shows the board.
#[tauri::command(async)]
fn sign_in(app: AppHandle) -> Result<(), AppError> {
    ACCOUNT.sign_in(language::texts().language, open_url)?;
    language::refresh(&app);
    board::exchange(&app);
    open_board(app);
    Ok(())
}

/// Closes the board, so that it does not load the data again during the sign-out.
#[tauri::command(async)]
fn close_board(app: AppHandle) {
    board::close(&app);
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

/// Settings of the updates.
const UPDATES: plotno_updater::Options = plotno_updater::Options {
    windows: &[window::LABEL, board::LABEL],
    language: || language::texts().language,
    show_window: board::show_any,
    website: None,
};

fn main() {
    plotno_updater::attach(tauri::Builder::default(), UPDATES)
        .register_asynchronous_uri_scheme_protocol(scheme::NAME, scheme::respond)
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
            sign_in,
            close_board,
            open_board,
            open_docs,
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
            if installer::move_to_applications(app, language::texts().language, open_after_exit) {
                process::exit(0);
            }
            shortcuts::start(app, &shortcut::OPTIONS)?;
            menu::create(app)?;
            tray::create(app)?;
            window::create(app)?;
            language::refresh(app);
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
