//! @see https://v2.tauri.app/develop/calling-rust/#error-handling

use std::fmt;

use serde::{Serialize, Serializer};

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
    /// The keys cannot be a global shortcut.
    ShortcutInvalid,
    /// Another app uses the shortcut.
    ShortcutTaken,
    /// Any other failure, with its description.
    Failed(String),
}

impl AppError {
    /// Wraps an unexpected error.
    pub fn other(error: impl fmt::Display) -> Self {
        Self::Failed(error.to_string())
    }
}

impl AppError {
    /// Returns the code by which the window finds the text of the error.
    fn code(&self) -> &'static str {
        match self {
            Self::SignedOut => "signedOut",
            Self::SignInCancelled => "signInCancelled",
            Self::Offline => "offline",
            Self::NoTeam => "noTeam",
            Self::ShortcutInvalid => "shortcutInvalid",
            Self::ShortcutTaken => "shortcutTaken",
            Self::Failed(_) => "failed",
        }
    }
}

impl Serialize for AppError {
    /// Converts the error for the window.
    ///
    /// - writes the description of an unexpected failure to the log
    /// - passes the code of the error
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if let Self::Failed(details) = self {
            eprintln!("The action failed: {details}");
        }
        serializer.serialize_str(self.code())
    }
}
