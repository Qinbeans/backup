//! Asking others over HTTPS.

use std::time::Duration;

use ureq::Agent;

/// Until somebody has to answer, and until they have to be done with it.
const CONNECTS: Duration = Duration::from_secs(8);
const TAKES: Duration = Duration::from_secs(30);

/// Only what is on this computer, for trying things, is asked without encryption.
fn is_here(address: &str) -> bool {
    ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"]
        .iter()
        .any(|here| address.starts_with(here))
}

/// For asking at this address. `follows` is how often it may send us on.
pub fn agent(address: &str, agent: &str, follows: u32) -> Agent {
    Agent::config_builder()
        .http_status_as_error(false)
        .https_only(!is_here(address))
        .max_redirects(follows)
        .timeout_connect(Some(CONNECTS))
        .timeout_global(Some(TAKES))
        .user_agent(agent)
        .build()
        .new_agent()
}

/// The same for what may take as long as it likes, once it has begun.
pub fn patient(address: &str, follows: u32) -> Agent {
    Agent::config_builder()
        .http_status_as_error(false)
        .https_only(!is_here(address))
        .max_redirects(follows)
        .timeout_connect(Some(CONNECTS))
        .timeout_recv_response(Some(TAKES))
        .user_agent(LAUNCHER)
        .build()
        .new_agent()
}

pub const LAUNCHER: &str = concat!("backup-launcher/", env!("CARGO_PKG_VERSION"));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer_is_asked_without_encryption() {
        assert!(is_here("http://127.0.0.1:80/releases"));
        for not in [
            "https://example.org",
            "http://example.org",
            "http://127.0.0.1.example.org:80",
        ] {
            assert!(!is_here(not), "{not}");
        }
    }
}
