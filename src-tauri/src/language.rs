//! Language of the app. The account has priority, then the language of the last launch, then the system.
//!
//! @see https://developer.apple.com/documentation/foundation/nslocale/preferredlanguages
//! @see https://docs.rs/tauri/latest/tauri/path/struct.PathResolver.html#method.app_config_dir

use std::{
    fs,
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
};

use objc2_foundation::NSLocale;
use tauri::{AppHandle, Manager};

use crate::{
    account, api, board,
    error::AppError,
    menu,
    messages::{self, Texts},
    tray, window,
};

/// Name of the file with the language of the last launch.
const FILE_NAME: &str = "language";

/// Texts in the current language.
static CURRENT: Mutex<Option<&'static Texts>> = Mutex::new(None);

/// Lock that prevents parallel updates of the language.
static UPDATE: Mutex<()> = Mutex::new(());

/// Locks the current texts.
fn lock_current() -> MutexGuard<'static, Option<&'static Texts>> {
    CURRENT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns the texts in the first supported language of the system.
fn system_texts() -> &'static Texts {
    messages::select(
        NSLocale::preferredLanguages()
            .iter()
            .map(|language| language.to_string()),
    )
}

/// Returns the texts in the current language.
pub fn texts() -> &'static Texts {
    lock_current().get_or_insert_with(system_texts)
}

/// Returns the path of the file with the language.
fn file_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path()
        .app_config_dir()
        .map(|folder| folder.join(FILE_NAME))
        .map_err(AppError::other)
}

/// Writes the language to the file.
fn store(app: &AppHandle, language: &str) -> Result<(), AppError> {
    let path = file_path(app)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(AppError::other)?;
    }
    fs::write(path, language).map_err(AppError::other)
}

/// Sets the language of the last launch.
pub fn start(app: &AppHandle) {
    let saved = file_path(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok());
    *lock_current() = saved.as_deref().and_then(messages::find);
}

/// Changes the language.
///
/// - does nothing if the language is the same
/// - shows it in the menus, in the small window and on the board
/// - saves it for the next launch
fn apply(app: &AppHandle, next: &'static Texts) -> Result<(), AppError> {
    let _guard = UPDATE.lock().unwrap_or_else(PoisonError::into_inner);
    if next.language == texts().language {
        return Ok(());
    }
    *lock_current() = Some(next);
    menu::create(app).map_err(AppError::other)?;
    tray::refresh(app);
    window::show_language(app);
    board::reload(app);
    store(app, next.language)
}

/// Sets the language that the user chose on the board.
pub fn choose(app: &AppHandle, language: String) {
    let app = app.clone();
    thread::spawn(move || {
        if let Some(next) = messages::find(&language) {
            report(apply(&app, next));
        }
    });
}

/// Takes the language of the account in the background. Keeps the current one without a sign-in or a connection.
pub fn refresh(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        if !account::is_signed_in() {
            return;
        }
        report(api::load_language().and_then(|language| {
            match language.as_deref().and_then(messages::find) {
                Some(next) => apply(&app, next),
                None => Ok(()),
            }
        }));
    });
}

/// Writes an error to the log. The missing connection is not an error.
fn report(result: Result<(), AppError>) {
    match result {
        Ok(()) | Err(AppError::Offline) => {}
        Err(error) => eprintln!("Failed to update the language: {error:?}"),
    }
}
