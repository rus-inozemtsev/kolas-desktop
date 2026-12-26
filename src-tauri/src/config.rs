//! @see https://doc.rust-lang.org/std/macro.option_env.html

/// Public address of Kolas. It is also the resource for which access tokens are issued.
pub const KOLAS_URL: &str = match option_env!("KOLAS_URL") {
    Some(url) => url,
    None => "https://kolas.plotno.by",
};

/// Address of the auth API. It is also the issuer of the tokens.
pub const AUTH_URL: &str = match option_env!("KOLAS_AUTH_URL") {
    Some(url) => url,
    None => "https://account.plotno.by/api/auth",
};
