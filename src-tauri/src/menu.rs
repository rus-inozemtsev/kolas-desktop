//! @see https://v2.tauri.app/learn/window-menu/
//! @see https://docs.rs/tauri/latest/tauri/menu/struct.SubmenuBuilder.html
//! @see https://docs.rs/tauri/latest/tauri/menu/constant.HELP_SUBMENU_ID.html

use tauri::{
    AppHandle, Wry,
    menu::{
        HELP_SUBMENU_ID, MenuBuilder, MenuItem, MenuItemBuilder, SubmenuBuilder, WINDOW_SUBMENU_ID,
    },
};

use crate::{language, open_url, window};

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
    if let Err(error) = open_url(language::texts().docs_url) {
        eprintln!("Failed to open the documentation: {error:?}");
    }
}

/// Creates the menu of the app in the current language and replaces the previous one.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let texts = language::texts();
    let settings = build_item(app, texts.settings, window::show_settings)?;
    settings.set_accelerator(Some("Command+Comma"))?;
    let main = SubmenuBuilder::new(app, "Kolas")
        .about_with_text(texts.about, None)
        .item(&build_item(
            app,
            texts.check_updates,
            plotno_updater::check,
        )?)
        .separator()
        .item(&settings)
        .separator()
        .services_with_text(texts.services)
        .separator()
        .hide_with_text(texts.hide)
        .hide_others_with_text(texts.hide_others)
        .show_all_with_text(texts.show_all)
        .separator()
        .quit_with_text(texts.quit)
        .build()?;
    let file = SubmenuBuilder::new(app, texts.file)
        .close_window_with_text(texts.close_window)
        .build()?;
    let edit = SubmenuBuilder::new(app, texts.edit)
        .undo_with_text(texts.undo)
        .redo_with_text(texts.redo)
        .separator()
        .cut_with_text(texts.cut)
        .copy_with_text(texts.copy)
        .paste_with_text(texts.paste)
        .select_all_with_text(texts.select_all)
        .build()?;
    let view = SubmenuBuilder::new(app, texts.view)
        .fullscreen_with_text(texts.full_screen)
        .build()?;
    let window = SubmenuBuilder::with_id(app, WINDOW_SUBMENU_ID, texts.window)
        .minimize_with_text(texts.minimize)
        .maximize_with_text(texts.zoom)
        .build()?;
    let help = SubmenuBuilder::with_id(app, HELP_SUBMENU_ID, texts.help)
        .item(&build_item(app, texts.docs, open_docs)?)
        .build()?;
    let menu = MenuBuilder::new(app)
        .items(&[&main, &file, &edit, &view, &window, &help])
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}
