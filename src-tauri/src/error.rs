//! @see https://doc.rust-lang.org/std/fmt/trait.Display.html
//! @see https://v2.tauri.app/develop/calling-rust/#error-handling

use std::fmt;

use serde::{Serialize, Serializer, ser::SerializeStruct};

/// Reason why an action failed.
#[derive(Debug)]
pub enum AppError {
    /// The user is not signed in.
    SignedOut,
    /// The user did not finish the sign-in.
    SignInCancelled,
    /// The service cannot be reached.
    Offline,
    /// The user is no longer in the selected team.
    NoTeam,
    /// Any other failure, with its description.
    Failed(String),
}

impl AppError {
    /// Wraps an unexpected error.
    pub fn other(error: impl fmt::Display) -> Self {
        Self::Failed(error.to_string())
    }
}

impl fmt::Display for AppError {
    /// Writes a short text for the user.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::SignedOut => "Sign in first",
            Self::SignInCancelled => "Sign-in was not finished",
            Self::Offline => "No connection",
            Self::NoTeam => "This team is no longer available",
            Self::Failed(_) => "Something went wrong",
        })
    }
}

impl Serialize for AppError {
    /// Converts the error for the window.
    ///
    /// - writes the description of an unexpected failure to the log
    /// - passes the text and whether the user has to sign in
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if let Self::Failed(details) = self {
            eprintln!("The action failed: {details}");
        }
        let mut error = serializer.serialize_struct("AppError", 2)?;
        error.serialize_field("message", &self.to_string())?;
        error.serialize_field("isSignedOut", &matches!(self, Self::SignedOut))?;
        error.end()
    }
}
