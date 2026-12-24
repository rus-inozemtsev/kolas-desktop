//! @see https://github.com/rus-inozemtsev/plotno-desktop#sign-in

use plotno_desktop::account::{Account, Options};

use crate::config::{AUTH_URL, KOLAS_URL};

/// Account of the user on this computer.
pub static ACCOUNT: Account = Account::new(Options {
    app: "Kolas",
    is_dark: false,
    auth_url: AUTH_URL,
    client_id: "kolas-desktop",
    resource: KOLAS_URL,
    keychain_service: "by.plotno.kolas",
});

/// Tells whether this computer has a refresh token.
pub fn is_signed_in() -> bool {
    ACCOUNT.is_signed_in().unwrap_or(false)
}
