//! @see https://v2.tauri.app/develop/calling-rust/
//! @see https://v2.tauri.app/develop/calling-frontend/
//! @see https://v2.tauri.app/plugin/autostart/
//! @see https://v2.tauri.app/plugin/global-shortcut/

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use crate::{account, error::AppError, shortcut};

/// Label of the window.
const LABEL: &str = "main";

/// Event that asks the window to run an action.
const ACTION_EVENT: &str = "action";

/// State of the app that the window shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    shortcut: String,
    is_shortcut_active: bool,
    is_signed_in: bool,
    is_launched_at_login: bool,
    version: String,
}

/// Shows the window over the other apps and gives it the focus.
pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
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

/// Shows the window and runs an action in it.
fn request(app: &AppHandle, action: &str) {
    show(app);
    if let Err(error) = app.emit(ACTION_EVENT, action) {
        eprintln!("Failed to run the action {action}: {error}");
    }
}

/// Shows the window with the cursor in the entry field.
pub fn start_task(app: &AppHandle) {
    request(app, "task");
}

/// Shows the window with the settings.
pub fn show_settings(app: &AppHandle) {
    request(app, "settings");
}

/// Shows the window and looks for a new version.
pub fn check_updates(app: &AppHandle) {
    request(app, "updates");
}

/// Returns the state of the app.
#[tauri::command(async)]
pub fn get_state(app: AppHandle) -> State {
    State {
        shortcut: shortcut::current_label(&app),
        is_shortcut_active: app.global_shortcut().is_registered(shortcut::current(&app)),
        is_signed_in: account::is_signed_in(),
        is_launched_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        version: app.package_info().version.to_string(),
    }
}

/// Replaces the shortcut and returns the text of the error if it fails.
#[tauri::command(async)]
pub fn set_shortcut(app: AppHandle, shortcut: &str) -> Result<(), String> {
    shortcut::change(&app, shortcut)
}

/// Turns the launch at login on or off.
#[tauri::command(async)]
pub fn set_launch_at_login(app: AppHandle, is_enabled: bool) -> Result<(), AppError> {
    let launcher = app.autolaunch();
    if is_enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(AppError::other)
}

/// Hides the app and returns the focus to the previous one.
#[tauri::command]
pub fn dismiss(app: AppHandle) -> tauri::Result<()> {
    app.hide()
}
