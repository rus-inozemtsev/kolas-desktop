//! Own scheme of the app. It serves the pages from the app and passes the requests of the pages to the service.
//!
//! @see https://github.com/rus-inozemtsev/plotno-desktop
//! @see https://docs.rs/tauri/latest/tauri/struct.Builder.html#method.register_asynchronous_uri_scheme_protocol
//! @see https://docs.rs/tauri/latest/tauri/struct.AssetResolver.html
//! @see https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy

use std::thread;

use tauri::{
    AppHandle, UriSchemeContext, UriSchemeResponder, Wry,
    http::{Request, Response, StatusCode, header},
};
use url::Url;

use crate::{account::ACCOUNT, api, error::AppError, language};

/// Name of the scheme.
pub const NAME: &str = "kolas";

/// Path of the board. The page finds the screen by the rest of the address.
pub const BOARD_PATH: &str = "/app";

/// Path of the requests to the service.
pub const API_PATH: &str = "/api";

/// Request that ends the session. The app has its own session, so the service does not receive it.
const SIGN_OUT_PATH: &str = "/api/sign-out";

/// Largest answer that the page receives, in bytes.
const MAX_ANSWER: u64 = 64 * 1024 * 1024;

/// Returns the address of a page of the app.
pub fn address(path: &str) -> Url {
    Url::parse(&format!("{NAME}://localhost{path}")).expect("the address of the page is valid")
}

/// Tells whether a path is inside another one.
pub fn is_inside(path: &str, parent: &str) -> bool {
    path.strip_prefix(parent)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Returns an answer without a body.
fn empty(status: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = status;
    response
}

/// Returns a file of the app.
///
/// - opens the page of the board in the current language at every address of the board
/// - adds the security policy from the settings of the app to a page
fn read_file(app: &AppHandle, path: &str) -> Response<Vec<u8>> {
    let file = if is_inside(path, BOARD_PATH) {
        format!("board/{}.html", language::texts().language)
    } else {
        path.trim_start_matches('/').to_owned()
    };
    let Some(asset) = app.asset_resolver().get(file) else {
        return empty(StatusCode::NOT_FOUND);
    };
    let mut builder = Response::builder()
        .header(header::CONTENT_TYPE, asset.mime_type())
        .header(header::CACHE_CONTROL, "no-cache");
    if let Some(policy) = asset.csp_header() {
        builder = builder.header(header::CONTENT_SECURITY_POLICY, policy);
    }
    builder
        .body(asset.bytes)
        .unwrap_or_else(|_| empty(StatusCode::INTERNAL_SERVER_ERROR))
}

/// Passes a request of a page to the service.
///
/// - sends the method, the address, the type and the body
/// - returns the status, the type and the body of the answer
fn forward(request: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, AppError> {
    let path = request
        .uri()
        .path_and_query()
        .map_or("", |address| address.as_str());
    let content_type = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok());
    let mut answer = api::send(request.method(), path, content_type, request.body())?;
    let mut builder = Response::builder().status(answer.status());
    if let Some(value) = answer.headers().get(header::CONTENT_TYPE) {
        builder = builder.header(header::CONTENT_TYPE, value);
    }
    let body = answer
        .body_mut()
        .with_config()
        .limit(MAX_ANSWER)
        .read_to_vec()?;
    builder.body(body).map_err(AppError::other)
}

/// Answers a request to the service.
///
/// - ends the session of the app without the service
/// - turns the missing connection and the missing sign-in into the statuses that the page knows
fn call_service(request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let result = if request.uri().path() == SIGN_OUT_PATH {
        Ok(empty(match ACCOUNT.sign_out() {
            Ok(()) => StatusCode::NO_CONTENT,
            Err(error) => {
                eprintln!("Failed to sign out: {error}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }))
    } else {
        forward(request)
    };
    result.unwrap_or_else(|error| match error {
        AppError::SignedOut => empty(StatusCode::UNAUTHORIZED),
        AppError::Offline => empty(StatusCode::SERVICE_UNAVAILABLE),
        error => {
            eprintln!("A request to the service failed: {error:?}");
            empty(StatusCode::BAD_GATEWAY)
        }
    })
}

/// Answers a request of a page. A request to the service runs in the background.
pub fn respond(
    context: UriSchemeContext<'_, Wry>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let path = request.uri().path();
    if is_inside(path, API_PATH) {
        thread::spawn(move || responder.respond(call_service(&request)));
    } else {
        responder.respond(read_file(context.app_handle(), path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_paths_by_their_parts() {
        assert!(is_inside("/app", BOARD_PATH));
        assert!(is_inside("/app/team", BOARD_PATH));
        assert!(!is_inside("/application", BOARD_PATH));
    }
}
