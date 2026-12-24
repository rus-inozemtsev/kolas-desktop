//! @see https://github.com/rus-inozemtsev/plotno-desktop
//! @see https://v2.tauri.app/learn/system-tray/

use plotno_desktop::shortcuts;
use tauri::{
    AppHandle, Wry, include_image,
    menu::{Menu, MenuBuilder},
    tray::TrayIconBuilder,
};

use crate::{board, language, menu::build_item, shortcut, window};

/// Identifier of the icon.
const ID: &str = "main";

/// Builds the menu in the current language with the current shortcut.
fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let texts = language::texts();
    let task = build_item(app, texts.new_task, window::start_task)?;
    task.set_accelerator(shortcuts::accelerator(app, shortcut::ID))?;
    MenuBuilder::new(app)
        .item(&task)
        .item(&build_item(app, texts.open, board::open)?)
        .separator()
        .item(&build_item(app, texts.settings, window::show_settings)?)
        .item(&build_item(
            app,
            texts.check_updates,
            plotno_updater::check,
        )?)
        .separator()
        .quit_with_text(texts.quit)
        .build()
}

/// Adds the app icon with its menu to the system menu bar.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ID)
        .icon_templated(include_image!("icons/tray.png"))
        .tooltip("Kolas")
        .menu(&build_menu(app)?)
        .build(app)?;
    Ok(())
}

/// Shows the current language and shortcut in the menu.
pub fn refresh(app: &AppHandle) {
    let result = build_menu(app).and_then(|menu| {
        app.tray_by_id(ID)
            .map_or(Ok(()), |icon| icon.set_menu(Some(menu)))
    });
    if let Err(error) = result {
        eprintln!("Failed to update the menu: {error}");
    }
}
