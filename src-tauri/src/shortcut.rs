//! @see https://github.com/rus-inozemtsev/plotno-desktop#global-shortcuts

use plotno_desktop::shortcuts::{self, Action, Options, Storage};
use tauri::AppHandle;

use crate::{error::AppError, tray, window};

/// Id of the action with the shortcut.
pub const ID: &str = "shortcut";

/// Settings of the global shortcut.
pub static OPTIONS: Options = Options {
    actions: &[Action {
        id: ID,
        key: "KeyK",
        run: window::start_task,
    }],
    storage: Storage::File("settings.json"),
    is_space_allowed: false,
    is_control_or_option_required: false,
};

/// Replaces the shortcut and shows it in the menu.
pub fn change(app: &AppHandle, text: &str) -> Result<(), AppError> {
    shortcuts::change(app, ID, text)?;
    tray::refresh(app);
    Ok(())
}
