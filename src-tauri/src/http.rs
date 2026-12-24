//! @see https://github.com/rus-inozemtsev/plotno-desktop
//! @see https://docs.rs/ureq/latest/ureq/struct.Agent.html

use std::{sync::LazyLock, time::Duration};

use plotno_desktop::http::create_client;
use ureq::Agent;

/// Longest duration of a request that may contain a file.
const FILE_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// HTTP client of the service, which sends and receives files.
pub static FILE_CLIENT: LazyLock<Agent> = LazyLock::new(|| create_client(FILE_TIMEOUT));
