//! @see https://v2.tauri.app/plugin/updater/
//! @see https://docs.rs/tauri/latest/tauri/struct.AppHandle.html#method.restart
//! @see https://doc.rust-lang.org/std/time/struct.SystemTime.html

use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, SystemTime},
};

use tauri::{AppHandle, async_runtime};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{board, error::AppError, window};

/// Time after which the app looks for a new version again.
const CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// Interval at which the app compares the clock with the time of the last check.
const CLOCK_INTERVAL: Duration = Duration::from_secs(5 * 60);

/// Number of the new version that is available.
static AVAILABLE: Mutex<Option<String>> = Mutex::new(None);

/// Time of the last successful check. The lock also prevents parallel checks.
static CHECKED_AT: Mutex<Option<SystemTime>> = Mutex::new(None);

/// Returns the number of the new version if the app has found one.
pub fn available() -> Option<String> {
    AVAILABLE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Looks for a new version and shows it in the windows.
pub async fn find(app: &AppHandle) -> Result<Option<Update>, AppError> {
    let updater = app.updater().map_err(AppError::other)?;
    let update = updater.check().await.map_err(AppError::other)?;
    *AVAILABLE.lock().unwrap_or_else(PoisonError::into_inner) =
        update.as_ref().map(|update| update.version.clone());
    board::show_update(app);
    window::show_update(app);
    Ok(update)
}

/// Installs a new version if there is one.
///
/// - downloads and installs the new version
/// - restarts the app
pub async fn install(app: &AppHandle) -> Result<(), AppError> {
    if let Some(update) = find(app).await? {
        update
            .download_and_install(|_, _| {}, || {})
            .await
            .map_err(AppError::other)?;
        app.restart();
    }
    Ok(())
}

/// Looks for a new version if the interval has passed by the clock of the system.
///
/// - skips the check if another one is running
/// - remembers only a successful check
fn check_if_due(app: &AppHandle) {
    let Ok(mut checked_at) = CHECKED_AT.try_lock() else {
        return;
    };
    let is_recent = checked_at
        .and_then(|time| time.elapsed().ok())
        .is_some_and(|passed| passed < CHECK_INTERVAL);
    if is_recent {
        return;
    }
    match async_runtime::block_on(find(app)) {
        Ok(_) => *checked_at = Some(SystemTime::now()),
        Err(error) => eprintln!("Failed to look for a new version: {error:?}"),
    }
}

/// Looks for a new version in the background, without waiting for the result.
pub fn refresh(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || check_if_due(&app));
}

/// Looks for new versions while the app runs, also after the sleep of the computer.
pub fn watch(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        loop {
            check_if_due(&app);
            thread::sleep(CLOCK_INTERVAL);
        }
    });
}
