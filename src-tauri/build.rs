//! @see https://v2.tauri.app/security/capabilities/
//! @see https://docs.rs/tauri-build/latest/tauri_build/struct.AppManifest.html

/// Commands of the app. A window can call only the ones that its capability lists.
const COMMANDS: &[&str] = &[
    "sign_in",
    "close_board",
    "open_board",
    "open_docs",
    "get_state",
    "set_shortcut",
    "set_launch_at_login",
    "dismiss",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    let attributes = tauri_build::Attributes::new().app_manifest(manifest);
    tauri_build::try_build(attributes).expect("the settings of the app are valid");
}
