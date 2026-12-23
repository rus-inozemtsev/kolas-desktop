//! @see https://v2.tauri.app/learn/system-tray/

use tauri::{
    AppHandle, Wry, include_image,
    menu::{MenuBuilder, MenuItem, MenuItemBuilder},
    tray::TrayIconBuilder,
};

use crate::{get_shortcut, open_website, show_window};

/// Adds the app icon with its menu to the system menu bar.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let add = MenuItemBuilder::new("New task")
        .accelerator(get_shortcut().to_string())
        .handler(|item: &MenuItem<Wry>, _event| show_window(item.app_handle()))
        .build(app)?;
    let open = MenuItemBuilder::new("Open Kolas")
        .handler(|_item: &MenuItem<Wry>, _event| {
            if let Err(error) = open_website(None) {
                eprintln!("Failed to open the website: {error}");
            }
        })
        .build(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&add, &open])
        .separator()
        .quit_with_text("Quit Kolas")
        .build()?;
    TrayIconBuilder::new()
        .icon_templated(include_image!("icons/tray.png"))
        .tooltip("Kolas")
        .menu(&menu)
        .build(app)?;
    Ok(())
}
