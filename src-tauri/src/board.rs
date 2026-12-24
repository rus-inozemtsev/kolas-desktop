//! Window with the board. It shows the website, to which the app proves the sign-in with a cookie.
//!
//! @see https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindowBuilder.html
//! @see https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Set-Cookie#cookie_prefixes
//! @see https://v2.tauri.app/security/capabilities/#remote-api-access

use std::{
    process::Command,
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, SystemTime},
};

use tauri::{
    AppHandle, LogicalPosition, Manager, Theme, TitleBarStyle, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
    webview::{Color, Cookie, DownloadEvent, NewWindowResponse, PageLoadEvent},
};
use url::Url;

use crate::{account, config, error::AppError, language, open_url, updates, window};

/// Label of the window.
pub const LABEL: &str = "board";

/// Path of the first screen of the board.
const HOME_PATH: &str = "/app";

/// Parts of the website that open in the window.
const INNER_PATHS: [&str; 3] = [HOME_PATH, "/api", "/cdn-cgi"];

/// Path of the links that the app replaces with its own actions.
const ACTION_PATH: &str = "/app/desktop/";

/// Interval between the checks of the access token.
const TOKEN_INTERVAL: Duration = Duration::from_secs(30);

/// Cookie in which the website keeps the language of the user.
const LANGUAGE_COOKIE: &str = "language";

/// Shortest time between two sign-ins that the website requests.
const RENEWAL_INTERVAL: Duration = Duration::from_secs(10);

/// Colors of the window until the page appears.
const LIGHT: Color = Color(255, 247, 237, 255);
const DARK: Color = Color(10, 10, 10, 255);

/// Script that tells the page that it is open in the app, and passes the state of the window to it.
const SCRIPT: &str = include_str!("board.js");

/// Access token that the cookie contains.
static SAVED_TOKEN: Mutex<Option<String>> = Mutex::new(None);

/// Time of the last sign-in that the website requested.
static RENEWED_AT: Mutex<Option<SystemTime>> = Mutex::new(None);

/// Reaction to an attempt to open an address in the window.
#[derive(Debug, PartialEq)]
enum Decision {
    /// Opens the address in the window.
    Stay,
    /// Opens the address in the browser.
    Browser,
    /// Renews the sign-in and opens the page to which the user goes.
    Renew(Option<Url>),
    /// Runs an action of the app.
    Action(String),
    /// Does nothing.
    Ignore,
}

/// Returns the address of the website.
fn site() -> Url {
    Url::parse(config::KOLAS_URL).expect("the address of the website is valid")
}

/// Tells whether an address belongs to the working part of the website.
fn is_inner(url: &Url) -> bool {
    url.origin() == site().origin()
        && INNER_PATHS.iter().any(|path| {
            url.path()
                .strip_prefix(path)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
}

/// Chooses the reaction to an address.
///
/// - keeps the working part of the website in the window
/// - recognizes the actions of the app and the request to sign in
/// - sends the other web pages to the browser and ignores the unknown schemes
fn decide(url: &Url) -> Decision {
    if url.as_str() == "about:blank" {
        return Decision::Stay;
    }
    if !matches!(url.scheme(), "https" | "http" | "mailto") {
        return Decision::Ignore;
    }
    if is_inner(url) {
        return match url.path().strip_prefix(ACTION_PATH) {
            Some(action) => Decision::Action(action.to_owned()),
            None => Decision::Stay,
        };
    }
    let auth = Url::parse(config::AUTH_URL).expect("the address of the auth service is valid");
    let target = url.query_pairs().find(|(name, _)| name == "redirect");
    match target {
        Some((_, target)) if url.origin() == auth.origin() => {
            Decision::Renew(Url::parse(&target).ok().filter(is_inner))
        }
        _ => Decision::Browser,
    }
}

/// Returns the window if it exists.
fn find(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// Builds the cookie with an access token.
///
/// - binds the cookie to the exact address of the website
/// - hides it from the scripts of the page
fn build_cookie(token: &str) -> Cookie<'static> {
    let site = site();
    let is_secure = site.scheme() == "https";
    let name = if is_secure {
        "__Host-kolas-token"
    } else {
        "kolas-token"
    };
    let mut cookie = Cookie::new(name, token.to_owned());
    cookie.set_domain(site.host_str().unwrap_or_default().to_owned());
    cookie.set_path("/");
    cookie.set_http_only(true);
    if is_secure {
        cookie.set_secure(true);
    }
    cookie
}

/// Puts the current access token into the cookie, if it is not there yet.
fn save_token(app: &AppHandle) -> Result<(), AppError> {
    let token = account::access_token()?;
    let mut saved = SAVED_TOKEN.lock().unwrap_or_else(PoisonError::into_inner);
    if saved.as_ref() != Some(&token)
        && let Some(entry) = app.get_webview_window(window::LABEL)
    {
        entry
            .set_cookie(build_cookie(&token))
            .map_err(AppError::other)?;
        *saved = Some(token);
    }
    Ok(())
}

/// Tells whether a cookie of a domain belongs to the website.
fn is_site_domain(domain: &str) -> bool {
    let site = site();
    let host = site.host_str().unwrap_or_default();
    let domain = domain.trim_start_matches('.');
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
}

/// Returns the language that the user chose on the board, if there is one.
pub fn language(app: &AppHandle) -> Option<String> {
    let cookies = app.get_webview_window(window::LABEL)?.cookies().ok()?;
    cookies
        .iter()
        .find(|cookie| {
            cookie.name() == LANGUAGE_COOKIE && cookie.domain().is_some_and(is_site_domain)
        })
        .map(|cookie| cookie.value().to_owned())
}

/// Runs a script in the page.
fn run_script(app: &AppHandle, script: &str) {
    if let Some(board) = find(app)
        && let Err(error) = board.eval(script)
    {
        eprintln!("Failed to run a script in the board: {error}");
    }
}

/// Shows in the page whether a new version of the app is available.
pub fn show_update(app: &AppHandle) {
    let is_available = updates::available().is_some();
    run_script(
        app,
        &format!("document.documentElement.toggleAttribute('data-update', {is_available})"),
    );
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
/// - opens the working part of the website in the window and everything else in the browser
/// - saves the downloaded files to the folder of the system and shows them in the Finder
fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let mut url = site();
    url.set_path(HOME_PATH);
    let navigation_app = app.clone();
    let board = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title("Kolas")
        .inner_size(1080.0, 720.0)
        .min_inner_size(640.0, 420.0)
        .center()
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(16.0, 24.0))
        .visible(false)
        .disable_drag_drop_handler()
        .initialization_script(SCRIPT)
        .on_navigation(move |url| react(&navigation_app, url))
        .on_new_window(|url, _| {
            if decide(&url) != Decision::Ignore {
                report(open_url(url.as_str()));
            }
            NewWindowResponse::Deny
        })
        .on_download({
            let destination = Mutex::new(None);
            move |_, event| {
                let mut saved = destination.lock().unwrap_or_else(PoisonError::into_inner);
                match event {
                    DownloadEvent::Requested { destination, .. } => {
                        *saved = Some(destination.clone());
                    }
                    DownloadEvent::Finished { success: true, .. } => {
                        if let Some(path) = saved.take() {
                            let result = Command::new("/usr/bin/open").arg("-R").arg(path).status();
                            report(result.map(drop).map_err(AppError::other));
                        }
                    }
                    _ => {}
                }
                true
            }
        })
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished {
                show_update(window.app_handle());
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
        Decision::Browser => report(open_url(url.as_str())),
        Decision::Renew(target) => {
            thread::spawn(move || renew(&app, target));
        }
        Decision::Action(action) => match action.as_str() {
            "language" => language::refresh(&app),
            "settings" => window::show_settings(&app),
            "update" => {
                tauri::async_runtime::spawn(async move {
                    if updates::install(&app).await.is_err() {
                        window::check_updates(&app);
                    }
                });
            }
            "sign-out" => {
                thread::spawn(move || {
                    report(account::sign_out());
                    close(&app);
                    window::show(&app);
                });
            }
            _ => {}
        },
    }
    false
}

/// Renews the sign-in after the website rejected the access token.
///
/// - replaces the token and opens the requested page
/// - shows the small window if the user has to sign in, or if the website rejected the new token too
fn renew(app: &AppHandle, target: Option<Url>) {
    let now = SystemTime::now();
    let previous = RENEWED_AT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .replace(now);
    let is_repeated = previous
        .and_then(|time| now.duration_since(time).ok())
        .is_some_and(|passed| passed < RENEWAL_INTERVAL);
    account::expire_access_token();
    let result = save_token(app);
    match (result, target, find(app)) {
        (Ok(()), Some(target), Some(board)) if !is_repeated => {
            report(board.navigate(target).map_err(AppError::other));
        }
        (result, ..) => {
            report(result);
            close(app);
            window::show(app);
        }
    }
}

/// Shows the board and gives it the focus.
///
/// - shows an existing window at once and renews its access token
/// - creates the window if the user is signed in
/// - otherwise shows the small window, which offers to sign in
pub fn open(app: &AppHandle) {
    if let Some(board) = find(app) {
        window::focus(app, &board);
    }
    let app = app.clone();
    thread::spawn(move || {
        let result = save_token(&app).and_then(|()| {
            if find(&app).is_none() {
                let board = create(&app).map_err(AppError::other)?;
                window::focus(&app, &board);
            }
            Ok(())
        });
        if result.is_err() && find(&app).is_none() {
            window::show(&app);
        }
        report(result);
    });
}

/// Closes the window and removes the access token from it.
pub fn close(app: &AppHandle) {
    if let Some(board) = find(app)
        && let Err(error) = board.destroy()
    {
        eprintln!("Failed to close the board: {error}");
    }
    let mut saved = SAVED_TOKEN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(token) = saved.take()
        && let Some(entry) = app.get_webview_window(window::LABEL)
        && let Err(error) = entry.delete_cookie(build_cookie(&token))
    {
        eprintln!("Failed to delete the access token: {error}");
    }
}

/// Replaces the access token of the board before it expires, while the app runs.
pub fn keep_signed_in(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(TOKEN_INTERVAL);
            if find(&app).is_some() {
                report(save_token(&app));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the reaction to an address, which may be a path of the website.
    fn react_to(address: &str) -> Decision {
        decide(&site().join(address).unwrap())
    }

    #[test]
    fn keeps_only_the_working_part_in_the_window() {
        assert_eq!(react_to("/app"), Decision::Stay);
        assert_eq!(react_to("/app/team?task=1"), Decision::Stay);
        assert_eq!(react_to("/api/teams/1/files/2"), Decision::Stay);
        assert_eq!(react_to("/ru"), Decision::Browser);
        assert_eq!(react_to("/application"), Decision::Browser);
        assert_eq!(
            react_to("https://kolas.plotno.by.evil.test/app"),
            Decision::Browser
        );
        assert_eq!(react_to("file:///etc/passwd"), Decision::Ignore);
        assert_eq!(react_to("javascript:alert(1)"), Decision::Ignore);
        assert_eq!(
            react_to("/app/desktop/settings"),
            Decision::Action("settings".into())
        );
    }

    #[test]
    fn accepts_only_the_domains_of_the_website() {
        let site = site();
        let host = site.host_str().unwrap();
        assert!(is_site_domain(host));
        if let Some((_, parent)) = host.split_once('.') {
            assert!(is_site_domain(&format!(".{parent}")));
        }
        assert!(!is_site_domain("example.com"));
        assert!(!is_site_domain(&host[1..]));
    }

    #[test]
    fn renews_the_sign_in_only_for_its_own_pages() {
        let auth = Url::parse(config::AUTH_URL).unwrap();
        let sign_in = |target: &str| {
            let mut url = auth.join("/sign-in").unwrap();
            url.query_pairs_mut().append_pair("redirect", target);
            decide(&url)
        };
        let page = site().join("/app/1").unwrap();
        assert_eq!(sign_in(page.as_str()), Decision::Renew(Some(page)));
        assert_eq!(sign_in("https://evil.test/app"), Decision::Renew(None));
        assert_eq!(
            react_to(auth.join("/ru").unwrap().as_str()),
            Decision::Browser
        );
    }
}
