//! @see https://v2.tauri.app/learn/system-tray/

use tauri::{
    AppHandle, Manager, Wry, include_image,
    menu::{MenuBuilder, MenuItem, MenuItemBuilder},
    tray::TrayIconBuilder,
};

use crate::{shortcut, window};

/// Menu item that starts a task.
struct TaskItem(MenuItem<Wry>);

/// Builds a menu item that runs an action.
fn build_item(app: &AppHandle, text: &str, action: fn(&AppHandle)) -> tauri::Result<MenuItem<Wry>> {
    MenuItemBuilder::new(text)
        .handler(move |item: &MenuItem<Wry>, _event| action(item.app_handle()))
        .build(app)
}

/// Adds the app icon with its menu to the system menu bar.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let task = build_item(app, "New Task", window::start_task)?;
    let menu = MenuBuilder::new(app)
        .item(&task)
        .item(&build_item(app, "Open Kolas", window::show)?)
        .separator()
        .item(&build_item(app, "Settings…", window::show_settings)?)
        .item(&build_item(
            app,
            "Check for Updates…",
            window::check_updates,
        )?)
        .separator()
        .quit_with_text("Quit Kolas")
        .build()?;
    TrayIconBuilder::new()
        .icon_templated(include_image!("icons/tray.png"))
        .tooltip("Kolas")
        .menu(&menu)
        .build(app)?;
    app.manage(TaskItem(task));
    refresh(app);
    Ok(())
}

/// Shows the current shortcut in the menu.
pub fn refresh(app: &AppHandle) {
    let shortcut = shortcut::current(app).to_string();
    if let Err(error) = app.state::<TaskItem>().0.set_accelerator(Some(shortcut)) {
        eprintln!("Failed to update the menu: {error}");
    }
}
