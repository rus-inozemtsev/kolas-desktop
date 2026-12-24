//! @see https://v2.tauri.app/develop/calling-rust/
//! @see https://v2.tauri.app/develop/calling-frontend/
//! @see https://v2.tauri.app/plugin/autostart/
//! @see https://v2.tauri.app/plugin/global-shortcut/
//! @see https://developer.apple.com/documentation/appkit/nsworkspace/frontmostapplication

use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use objc2::rc::Retained;
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use crate::{account, board, error::AppError, language, shortcut, updates};

/// Label of the small window with the entry field and the settings.
pub const LABEL: &str = "main";

/// Event that asks the window to run an action.
const ACTION_EVENT: &str = "action";

/// Event that tells the window which new version of the app is available.
const UPDATE_EVENT: &str = "update";

/// Identifier of the process of the app that was active before the shortcut.
static PREVIOUS_APP: Mutex<Option<i32>> = Mutex::new(None);

/// Whether a window of this app was active before the entry field appeared.
static WAS_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Event that tells the window that the language of the app has changed.
const LANGUAGE_EVENT: &str = "language";

/// State of the app that the window shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    shortcut: String,
    is_shortcut_active: bool,
    is_signed_in: bool,
    is_launched_at_login: bool,
    version: String,
    /// Number of the new version if there is one.
    update: Option<String>,
    /// Language of the app.
    language: &'static str,
}

/// Shows a window over the other apps and gives it the focus.
pub fn focus(app: &AppHandle, window: &WebviewWindow) {
    let result = app
        .show()
        .and_then(|_| window.unminimize())
        .and_then(|_| window.show())
        .and_then(|_| window.set_focus());
    if let Err(error) = result {
        eprintln!("Failed to show the window: {error}");
    }
}

/// Shows the small window.
pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        focus(app, &window);
    }
}

/// Tells the small window that the language of the app has changed.
pub fn show_language(app: &AppHandle) {
    if let Err(error) = app.emit_to(LABEL, LANGUAGE_EVENT, ()) {
        eprintln!("Failed to show the language: {error}");
    }
}

/// Sends the number of the available version to the small window.
pub fn show_update(app: &AppHandle) {
    if let Err(error) = app.emit_to(LABEL, UPDATE_EVENT, updates::available()) {
        eprintln!("Failed to show the new version: {error}");
    }
}

/// Tells whether a window of this app has the focus.
fn is_active(app: &AppHandle) -> bool {
    app.webview_windows()
        .values()
        .any(|window| window.is_focused().unwrap_or(false))
}

/// Remembers the active app, so that it gets the focus back after the task is written.
fn remember_active(app: &AppHandle) {
    let is_own = is_active(app);
    let entry_is_open = app
        .get_webview_window(LABEL)
        .is_some_and(|window| window.is_visible().unwrap_or(false));
    if is_own && entry_is_open {
        return;
    }
    WAS_ACTIVE.store(is_own, Ordering::Relaxed);
    let previous = NSWorkspace::sharedWorkspace().frontmostApplication();
    *PREVIOUS_APP.lock().unwrap_or_else(PoisonError::into_inner) =
        previous.map(|previous| previous.processIdentifier());
}

/// Gives the focus back to the app that was active before the shortcut.
fn return_focus() {
    let previous: Option<Retained<NSRunningApplication>> = PREVIOUS_APP
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
        .and_then(NSRunningApplication::runningApplicationWithProcessIdentifier);
    if let Some(previous) = previous {
        previous.activateWithOptions(NSApplicationActivationOptions::empty());
    }
}

/// Shows the window and runs an action in it.
fn request(app: &AppHandle, action: &str) {
    show(app);
    if let Err(error) = app.emit_to(LABEL, ACTION_EVENT, action) {
        eprintln!("Failed to run the action {action}: {error}");
    }
}

/// Shows the window with the cursor in the entry field.
pub fn start_task(app: &AppHandle) {
    remember_active(app);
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
        update: updates::available(),
        language: language::texts().language,
    }
}

/// Replaces the shortcut.
#[tauri::command(async)]
pub fn set_shortcut(app: AppHandle, shortcut: &str) -> Result<(), AppError> {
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

/// Closes the small window and returns the focus.
///
/// - hides the whole app if the board is not visible
/// - otherwise hides only the small window
/// - returns the focus to the board, or to the app that was active before
#[tauri::command]
pub fn dismiss(app: AppHandle) -> tauri::Result<()> {
    let board = app
        .get_webview_window(board::LABEL)
        .filter(|board| board.is_visible().unwrap_or(false));
    let Some(board) = board else {
        return app.hide();
    };
    if let Some(entry) = app.get_webview_window(LABEL) {
        entry.hide()?;
    }
    if WAS_ACTIVE.swap(true, Ordering::Relaxed) {
        board.set_focus()?;
    } else {
        return_focus();
    }
    Ok(())
}
