//! Requests to the service on behalf of the signed-in user.
//!
//! @see https://github.com/rus-inozemtsev/plotno-desktop
//! @see https://github.com/rus-inozemtsev/kolas#api
//! @see https://docs.rs/ureq/latest/ureq/struct.RequestBuilder.html
//! @see https://docs.rs/ureq/latest/ureq/struct.Agent.html#method.run

use serde::Deserialize;
use ureq::{
    Body,
    http::{Method, Request, Response},
};

use crate::{account::ACCOUNT, config::KOLAS_URL, error::AppError, http::FILE_CLIENT};

/// Account of the user.
#[derive(Deserialize)]
struct Account {
    language: Option<String>,
}

/// Sends a request with an access token and returns the answer with any status.
///
/// - sends the request again with a new access token if the service rejects the current one
pub fn send(
    method: &Method,
    path: &str,
    content_type: Option<&str>,
    body: &[u8],
) -> Result<Response<Body>, AppError> {
    let attempt = |token: &str| -> Result<_, AppError> {
        let mut request = Request::builder()
            .method(method.clone())
            .uri(format!("{KOLAS_URL}{path}"))
            .header("authorization", format!("Bearer {token}"));
        if let Some(content_type) = content_type {
            request = request.header("content-type", content_type);
        }
        let request = request.body(body).map_err(AppError::other)?;
        Ok(FILE_CLIENT.run(request)?)
    };
    let token = ACCOUNT.access_token()?;
    let answer = attempt(&token)?;
    if answer.status() == 401 {
        ACCOUNT.expire_access_token(&token);
        return attempt(&ACCOUNT.access_token()?);
    }
    Ok(answer)
}

/// Returns the language that the user chose in the account, if there is one.
pub fn load_language() -> Result<Option<String>, AppError> {
    let mut answer = send(&Method::GET, "/api/me", None, &[])?;
    match answer.status().as_u16() {
        200 => {
            let account: Account = answer.body_mut().read_json()?;
            Ok(account.language)
        }
        401 => Err(AppError::SignedOut),
        status => Err(AppError::Failed(format!("service status {status}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the service and an auth server that signs in without a user"]
    fn signs_in_and_sends_requests() {
        ACCOUNT
            .sign_in("en", |page| {
                let page = page.to_string();
                std::thread::spawn(move || ureq::get(&page).call().unwrap());
                Ok::<_, AppError>(())
            })
            .unwrap();
        load_language().unwrap();
        ACCOUNT.expire_access_token(&ACCOUNT.access_token().unwrap());
        load_language().unwrap();
        ACCOUNT.sign_out().unwrap();
        assert!(matches!(load_language(), Err(AppError::SignedOut)));
    }
}
