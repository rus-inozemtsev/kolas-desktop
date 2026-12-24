//! @see https://github.com/rus-inozemtsev/kolas#api
//! @see https://docs.rs/ureq/latest/ureq/struct.RequestBuilder.html

use serde::{Deserialize, Serialize};
use ureq::{Body, http::Response};

use crate::{
    account,
    config::KOLAS_URL,
    error::AppError,
    http::{CLIENT, convert_error},
};

/// Team of the user.
#[derive(Debug, Deserialize, Serialize)]
pub struct Team {
    pub id: String,
    pub name: String,
}

/// Account of the user.
#[derive(Deserialize)]
struct Account {
    language: Option<String>,
}

/// Fields of a new task.
#[derive(Serialize)]
struct NewTask<'a> {
    title: &'a str,
}

/// Created task.
#[derive(Deserialize)]
struct Task {
    number: u32,
}

/// Sends a request with an access token.
///
/// - calls the given function with the authorization header
/// - calls it again with a new access token if the service rejects the current one
/// - returns the answer
fn authorize(
    send: impl Fn(&str) -> Result<Response<Body>, ureq::Error>,
) -> Result<Response<Body>, AppError> {
    let attempt = || {
        let token = account::access_token()?;
        send(&format!("Bearer {token}")).map_err(convert_error)
    };
    let mut answer = attempt()?;
    if answer.status() == 401 {
        account::expire_access_token();
        answer = attempt()?;
    }
    match answer.status().as_u16() {
        200 | 201 => Ok(answer),
        401 => Err(AppError::SignedOut),
        404 => Err(AppError::NoTeam),
        status => Err(AppError::Failed(format!("service status {status}"))),
    }
}

/// Returns the language that the user chose in the account, if there is one.
pub fn load_language() -> Result<Option<String>, AppError> {
    let account: Account = authorize(|token| {
        CLIENT
            .get(format!("{KOLAS_URL}/api/me"))
            .header("authorization", token)
            .call()
    })?
    .body_mut()
    .read_json()
    .map_err(convert_error)?;
    Ok(account.language)
}

/// Returns the teams of the user.
pub fn list_teams() -> Result<Vec<Team>, AppError> {
    authorize(|token| {
        CLIENT
            .get(format!("{KOLAS_URL}/api/teams"))
            .header("authorization", token)
            .call()
    })?
    .body_mut()
    .read_json()
    .map_err(convert_error)
}

/// Creates a task in a team and returns its number.
pub fn create(team_id: &str, title: &str) -> Result<u32, AppError> {
    let task: Task = authorize(|token| {
        CLIENT
            .post(format!("{KOLAS_URL}/api/teams/{team_id}/tasks"))
            .header("authorization", token)
            .send_json(NewTask { title })
    })?
    .body_mut()
    .read_json()
    .map_err(convert_error)?;
    Ok(task.number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the service and an auth server that signs in without a user"]
    fn signs_in_and_creates_a_task() {
        account::sign_in(|page| {
            let page = page.to_string();
            std::thread::spawn(move || ureq::get(&page).call().unwrap());
            Ok(())
        })
        .unwrap();
        let teams = list_teams().unwrap();
        let first = create(&teams[0].id, "Desktop").unwrap();
        account::expire_access_token();
        assert_eq!(create(&teams[0].id, "Desktop").unwrap(), first + 1);
        assert!(matches!(
            create("00000000-0000-4000-8000-000000000000", "Desktop"),
            Err(AppError::NoTeam)
        ));
        account::sign_out().unwrap();
        assert!(matches!(list_teams(), Err(AppError::SignedOut)));
    }
}
