//! @see https://docs.rs/ureq/latest/ureq/struct.Agent.html

use std::{sync::LazyLock, time::Duration};

use ureq::{Agent, Error};

use crate::error::AppError;

/// Longest duration of a request.
const TIMEOUT: Duration = Duration::from_secs(20);

/// Longest duration of a request that may contain a file.
const FILE_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// Creates an HTTP client. Answers with an error status are returned as usual answers.
///
/// - limits the time of the connection and of the whole request
fn create_client(timeout: Duration) -> Agent {
    Agent::config_builder()
        .timeout_connect(Some(TIMEOUT))
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .build()
        .into()
}

/// HTTP client of the auth service.
pub static CLIENT: LazyLock<Agent> = LazyLock::new(|| create_client(TIMEOUT));

/// HTTP client of the service, which sends and receives files.
pub static FILE_CLIENT: LazyLock<Agent> = LazyLock::new(|| create_client(FILE_TIMEOUT));

/// Converts an error of the HTTP client.
pub fn convert_error(error: Error) -> AppError {
    match error {
        Error::Io(_) | Error::HostNotFound | Error::ConnectionFailed | Error::Timeout(_) => {
            AppError::Offline
        }
        error => AppError::other(error),
    }
}
