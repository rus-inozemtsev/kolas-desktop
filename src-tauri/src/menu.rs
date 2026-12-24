//! @see https://v2.tauri.app/learn/window-menu/
//! @see https://docs.rs/tauri/latest/tauri/menu/constant.HELP_SUBMENU_ID.html

use tauri::{
    AppHandle, Wry,
    menu::{HELP_SUBMENU_ID, Menu, MenuItem, MenuItemBuilder},
};

use crate::{config, open_url, window};

/// Position of the settings in the menu with the name of the app.
const SETTINGS_POSITION: usize = 2;

/// Builds a menu item that runs an action.
pub fn build_item(
    app: &AppHandle,
    text: &str,
    action: fn(&AppHandle),
) -> tauri::Result<MenuItem<Wry>> {
    MenuItemBuilder::new(text)
        .handler(move |item: &MenuItem<Wry>, _event| action(item.app_handle()))
        .build(app)
}

/// Opens the documentation in the default browser.
fn open_docs(_app: &AppHandle) {
    if let Err(error) = open_url(config::DOCS_URL) {
        eprintln!("Failed to open the documentation: {error:?}");
    }
}

/// Creates the menu of the app.
///
/// - takes the standard menu of the system
/// - adds the settings to the submenu with the name of the app
/// - adds the documentation to the "Help" submenu
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::default(app)?;
    if let Some(main) = menu
        .items()?
        .first()
        .and_then(|item| item.as_submenu().cloned())
    {
        let settings = build_item(app, "Settings…", window::show_settings)?;
        settings.set_accelerator(Some("Command+Comma"))?;
        main.insert(&settings, SETTINGS_POSITION)?;
    }
    if let Some(help) = menu
        .get(HELP_SUBMENU_ID)
        .and_then(|item| item.as_submenu().cloned())
    {
        help.append(&build_item(app, "Kolas Documentation", open_docs)?)?;
    }
    app.set_menu(menu)?;
    Ok(())
}
