//! @see https://doc.rust-lang.org/std/macro.option_env.html

/// Public address of Kolas. It is also the resource for which access tokens are issued.
pub const KOLAS_URL: &str = match option_env!("KOLAS_URL") {
    Some(url) => url,
    None => "https://kolas.plotno.by",
};

/// Address of the documentation.
pub const DOCS_URL: &str = "https://plotno.by/docs/kolas";

/// Address of the auth API. It is also the issuer of the tokens.
pub const AUTH_URL: &str = match option_env!("KOLAS_AUTH_URL") {
    Some(url) => url,
    None => "https://auth.plotno.by/api/auth",
};

/// Identifier of the app in the auth service.
pub const CLIENT_ID: &str = "kolas-desktop";
