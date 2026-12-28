//! What this version of the game is called.

use std::sync::LazyLock;

/// The name of the release that this is, or is becoming. None if it has none: then there is only
/// its number, which is in the root `Cargo.toml`.
const NAME: Option<&str> = Some("Fury Over The Hills");

/// Its number, and its name if it has one.
pub fn title() -> &'static str {
    static TITLE: LazyLock<String> = LazyLock::new(|| titled(env!("CARGO_PKG_VERSION"), NAME));
    &TITLE
}

fn titled(number: &str, name: Option<&str>) -> String {
    match name {
        Some(name) => format!("{number}  {name}"),
        None => number.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_name_there_is_only_the_number() {
        assert_eq!(titled("1.2.3", Some("A Name")), "1.2.3  A Name");
        assert_eq!(titled("1.2.3", None), "1.2.3");
    }
}
