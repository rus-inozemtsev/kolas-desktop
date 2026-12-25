//! Window with the board. The page is inside the app and keeps the data on this computer.
//!
//! @see https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindowBuilder.html
//! @see https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindowBuilder.html#method.background_throttling
//! @see https://docs.rs/tauri/latest/tauri/enum.WebviewUrl.html#variant.CustomProtocol

use std::thread;

use tauri::{
    AppHandle, LogicalPosition, Manager, Theme, TitleBarStyle, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
    utils::config::BackgroundThrottlingPolicy,
    webview::{Color, NewWindowResponse, PageLoadEvent},
};
use url::Url;

use crate::{account, config, downloads, error::AppError, language, open_url, scheme, window};

/// Label of the window.
pub const LABEL: &str = "board";

/// Path of the links that the app replaces with its own actions.
const ACTION_PATH: &str = "/app/desktop/";

/// Parts of the board that only the website has.
const WEBSITE_PATHS: [&str; 2] = ["/app/account", "/app/invite"];

/// Name of the parameter with the language that the user chose on the board.
const LANGUAGE_PARAMETER: &str = "lang";

/// Script that makes the page receive the news at once, as after the return of the connection.
const EXCHANGE_SCRIPT: &str = "window.dispatchEvent(new Event('online'))";

/// Script that opens the settings on the board, or the settings of the app if the page has none.
const SETTINGS_SCRIPT: &str = "\
    if (window.dispatchEvent(new Event('kolas:settings', { cancelable: true }))) {\
        window.location.assign('/app/desktop/settings');\
    }";

/// Colors of the window until the page appears.
const LIGHT: Color = Color(255, 247, 237, 255);
const DARK: Color = Color(10, 10, 10, 255);

/// Script that passes the state of the window to the page.
const SCRIPT: &str = include_str!("board.js");

/// Reaction to an attempt to open an address in the window.
#[derive(Debug, PartialEq)]
enum Decision {
    /// Opens the address in the window.
    Stay,
    /// Opens the address in the browser.
    Browser(Url),
    /// Saves the file with the path.
    Download(String),
    /// Runs an action of the app.
    Action(String),
    /// Does nothing.
    Ignore,
}

/// Returns the address of the website that corresponds to an address of the app.
fn website_address(url: &Url) -> Url {
    let mut site = Url::parse(config::KOLAS_URL).expect("the address of the website is valid");
    site.set_path(url.path());
    site.set_query(url.query());
    site
}

/// Chooses the reaction to an address.
///
/// - keeps the board in the window
/// - recognizes the actions of the app and the files of the tasks
/// - sends the other pages to the browser and ignores the unknown schemes
fn decide(url: &Url) -> Decision {
    if url.as_str() == "about:blank" {
        return Decision::Stay;
    }
    if matches!(url.scheme(), "https" | "http" | "mailto") {
        return Decision::Browser(url.clone());
    }
    if url.scheme() != scheme::NAME {
        return Decision::Ignore;
    }
    let path = url.path();
    if let Some(action) = path.strip_prefix(ACTION_PATH) {
        return Decision::Action(action.to_owned());
    }
    if scheme::is_inside(path, scheme::API_PATH) {
        return Decision::Download(path.to_owned());
    }
    let is_website = WEBSITE_PATHS
        .iter()
        .any(|parent| scheme::is_inside(path, parent));
    if scheme::is_inside(path, scheme::BOARD_PATH) && !is_website {
        Decision::Stay
    } else {
        Decision::Browser(website_address(url))
    }
}

/// Returns the window if it exists.
fn find(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// Runs a script in the page.
fn run_script(app: &AppHandle, script: &str) {
    if let Some(board) = find(app)
        && let Err(error) = board.eval(script)
    {
        eprintln!("Failed to run a script in the board: {error}");
    }
}

/// Tells the page whether the window is in full screen.
pub fn show_fullscreen(app: &AppHandle) {
    let is_fullscreen = find(app).is_some_and(|board| board.is_fullscreen().unwrap_or(false));
    run_script(
        app,
        &format!("document.documentElement.toggleAttribute('data-fullscreen', {is_fullscreen})"),
    );
}

/// Creates the window and keeps it hidden.
///
/// - opens the board in the window and everything else in the browser
fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let navigation_app = app.clone();
    let url = WebviewUrl::CustomProtocol(scheme::address(scheme::BOARD_PATH));
    let board = WebviewWindowBuilder::new(app, LABEL, url)
        .title("Kolas")
        .inner_size(1080.0, 720.0)
        .min_inner_size(640.0, 420.0)
        .center()
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(16.0, 24.0))
        .visible(false)
        .background_throttling(BackgroundThrottlingPolicy::Disabled)
        .disable_drag_drop_handler()
        .initialization_script(SCRIPT)
        .on_navigation(move |url| react(&navigation_app, url))
        .on_new_window(|url, _| {
            match decide(&url) {
                Decision::Browser(url) => report(open_url(url.as_str())),
                Decision::Stay => report(open_url(website_address(&url).as_str())),
                _ => {}
            }
            NewWindowResponse::Deny
        })
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished {
                show_fullscreen(window.app_handle());
            }
        })
        .build()?;
    let is_dark = matches!(board.theme(), Ok(Theme::Dark));
    board.set_background_color(Some(if is_dark { DARK } else { LIGHT }))?;
    Ok(board)
}

/// Writes an error to the log.
fn report(result: Result<(), AppError>) {
    if let Err(error) = result {
        eprintln!("The board failed: {error:?}");
    }
}

/// Reacts to an attempt to open an address and tells whether the window opens it.
fn react(app: &AppHandle, url: &Url) -> bool {
    let app = app.clone();
    match decide(url) {
        Decision::Stay => return true,
        Decision::Ignore => {}
        Decision::Browser(url) => report(open_url(url.as_str())),
        Decision::Download(path) => {
            thread::spawn(move || report(downloads::save(&app, &path)));
        }
        Decision::Action(action) => match action.as_str() {
            "language" => {
                if let Some((_, code)) = url
                    .query_pairs()
                    .find(|(name, _)| name == LANGUAGE_PARAMETER)
                {
                    language::choose(&app, code.into_owned());
                }
            }
            "settings" => window::show_settings(&app),
            "sign-in" => window::show(&app),
            "sign-out" => {
                thread::spawn(move || {
                    close(&app);
                    window::show(&app);
                });
            }
            _ => {}
        },
    }
    false
}

/// Opens the current page again in the current language of the app.
pub fn reload(app: &AppHandle) {
    run_script(app, "window.location.reload()");
}

/// Makes the open board receive the news, for example after a sign-in.
pub fn exchange(app: &AppHandle) {
    run_script(app, EXCHANGE_SCRIPT);
}

/// Shows the settings.
///
/// - opens them on the board if it has the focus
/// - otherwise shows the small window with the settings of the app
pub fn show_settings(app: &AppHandle) {
    let is_focused = find(app).is_some_and(|board| board.is_focused().unwrap_or(false));
    if is_focused {
        run_script(app, SETTINGS_SCRIPT);
    } else {
        window::show_settings(app);
    }
}

/// Shows the board and gives it the focus.
///
/// - shows an existing window at once
/// - creates the window if the user is signed in
/// - otherwise shows the small window, which offers to sign in
pub fn open(app: &AppHandle) {
    if let Some(board) = find(app) {
        window::focus(app, &board);
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        if !account::is_signed_in() {
            window::show(&app);
            return;
        }
        match create(&app) {
            Ok(board) => window::focus(&app, &board),
            Err(error) => {
                report(Err(AppError::other(error)));
                window::show(&app);
            }
        }
    });
}

/// Shows the board if it is open, or the small window.
pub fn show_any(app: &AppHandle) {
    match find(app) {
        Some(board) => window::focus(app, &board),
        None => window::show(app),
    }
}

/// Closes the window.
pub fn close(app: &AppHandle) {
    if let Some(board) = find(app)
        && let Err(error) = board.destroy()
    {
        eprintln!("Failed to close the board: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the reaction to an address, which may be a path of the app.
    fn react_to(address: &str) -> Decision {
        decide(&scheme::address("/app").join(address).unwrap())
    }

    /// Returns the reaction that opens a path of the website in the browser.
    fn browser(path: &str) -> Decision {
        let site = Url::parse(config::KOLAS_URL).unwrap();
        Decision::Browser(site.join(path).unwrap())
    }

    #[test]
    fn keeps_only_the_board_in_the_window() {
        assert_eq!(react_to("/app"), Decision::Stay);
        assert_eq!(react_to("/app/team?task=1"), Decision::Stay);
        assert_eq!(react_to("/ru"), browser("/ru"));
        assert_eq!(react_to("/app/invite/1"), browser("/app/invite/1"));
        assert_eq!(react_to("/application"), browser("/application"));
        assert_eq!(
            react_to("https://example.com/app"),
            Decision::Browser(Url::parse("https://example.com/app").unwrap())
        );
        assert_eq!(react_to("file:///etc/passwd"), Decision::Ignore);
        assert_eq!(react_to("javascript:alert(1)"), Decision::Ignore);
    }

    #[test]
    fn recognizes_actions_and_files() {
        assert_eq!(
            react_to("/app/desktop/language?lang=be"),
            Decision::Action("language".into())
        );
        assert_eq!(
            react_to("/api/teams/1/files/2"),
            Decision::Download("/api/teams/1/files/2".into())
        );
    }
}
