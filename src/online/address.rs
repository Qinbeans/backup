//! Where the server is. That is decided when the game is built, by the variable
//! `BACKUP_SERVER`, and nothing can change it later.

/// None is to play without one. That is what a release is built for if nobody says otherwise,
/// and what an empty variable stands for.
pub const ADDRESS: Option<&str> = match option_env!("BACKUP_SERVER") {
    Some(address) if address.is_empty() => None,
    Some(address) => Some(address),
    None if cfg!(debug_assertions) => Some("http://127.0.0.1:4780"),
    None => None,
};

// The game is not even built with an address that is not safe.
const _: () = assert!(
    match ADDRESS {
        Some(address) => is_safe(address),
        None => true,
    },
    "BACKUP_SERVER has to be https://host[:port], or http:// on this computer"
);

/// Without encryption, only this computer itself can be talked to.
const ALONE: [&str; 3] = ["http://127.0.0.1", "http://localhost", "http://[::1]"];

/// Whether what is sent there cannot be read by anybody on the way.
pub const fn is_safe(address: &str) -> bool {
    if let Some(at) = after(address, "https://") {
        return is_host(address, at);
    }
    let mut i = 0;
    while i < ALONE.len() {
        if let Some(at) = after(address, ALONE[i]) {
            return is_port(address, at);
        }
        i += 1;
    }
    false
}

/// Whether it is a server on this computer. Such a one lets anybody in, for trying things.
pub fn is_here(address: &str) -> bool {
    address.starts_with("http://") && is_safe(address)
}

/// Where the rest begins, if it starts like this.
const fn after(text: &str, start: &str) -> Option<usize> {
    let (text, start) = (text.as_bytes(), start.as_bytes());
    if text.len() < start.len() {
        return None;
    }
    let mut i = 0;
    while i < start.len() {
        if text[i] != start[i] {
            return None;
        }
        i += 1;
    }
    Some(start.len())
}

/// Letters, digits, dots and dashes, and then perhaps a port.
const fn is_host(address: &str, from: usize) -> bool {
    let bytes = address.as_bytes();
    let mut i = from;
    while i < bytes.len() && bytes[i] != b':' {
        if !(bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'.' | b'-')) {
            return false;
        }
        i += 1;
    }
    i > from && is_port(address, i)
}

/// Nothing more, or a colon and digits.
const fn is_port(address: &str, from: usize) -> bool {
    let bytes = address.as_bytes();
    if from == bytes.len() {
        return true;
    }
    let mut i = from + 1;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            return false;
        }
        i += 1;
    }
    bytes[from] == b':' && (from + 2 <= i && i <= from + 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer_is_talked_to_without_encryption() {
        for safe in [
            "https://play.example.org",
            "https://play.example.org:8443",
            "http://127.0.0.1:4780",
            "http://localhost:4780",
            "http://[::1]:4780",
            "http://localhost",
        ] {
            assert!(is_safe(safe), "{safe}");
            assert_eq!(is_here(safe), !safe.contains("example"), "{safe}");
        }
        for not in [
            "http://play.example.org",
            "http://192.168.1.4:4780",
            "http://localhost.example.org",
            "http://127.0.0.1:80@example.org",
            "http://127.0.0.10:80",
            "https://",
            "https://name:word@example.org",
            "https://example.org/path",
            "example.org",
            "ftp://example.org",
            "",
        ] {
            assert!(!is_safe(not), "{not}");
        }
    }
}
