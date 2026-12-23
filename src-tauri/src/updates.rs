//! @see https://v2.tauri.app/plugin/updater/
//! @see https://docs.rs/tauri/latest/tauri/struct.AppHandle.html#method.restart

use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::AppError;

/// Looks for a new version.
pub async fn find(app: &AppHandle) -> Result<Option<Update>, AppError> {
    let updater = app.updater().map_err(AppError::other)?;
    updater.check().await.map_err(AppError::other)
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
