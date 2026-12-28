//! Which versions go together. Two of the same minor version do, whatever their patch: the
//! rules, the numbers of the pack and the messages stay as they are in it, which
//! `tests/version.rs` watches over.

use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    /// The last one that does not say which it is.
    pub const SILENT: Self = Self {
        major: 0,
        minor: 1,
        patch: 0,
    };

    /// What this is.
    ///
    /// # Panics
    /// Never: a test reads it, too.
    pub fn own() -> Self {
        env!("CARGO_PKG_VERSION")
            .parse()
            .expect("a version in Cargo.toml")
    }

    pub fn goes_with(self, other: Self) -> bool {
        (self.major, self.minor) == (other.major, other.minor)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// It is not three numbers.
#[derive(Debug)]
pub struct NoVersion;

impl FromStr for Version {
    type Err = NoVersion;

    fn from_str(text: &str) -> Result<Self, NoVersion> {
        let mut parts = text.split('.').map(|part| part.parse().ok());
        let mut next = || parts.next().flatten().ok_or(NoVersion);
        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
        };
        match parts.next() {
            None => Ok(version),
            Some(_) => Err(NoVersion),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        text.parse().expect("a version")
    }

    #[test]
    fn only_the_same_minor_version_goes_together() {
        let ours = version("0.2.3");
        assert!(ours.goes_with(version("0.2.0")));
        assert!(ours.goes_with(version("0.2.11")));
        for other in ["0.1.3", "0.3.3", "1.2.3", "0.20.3"] {
            assert!(!ours.goes_with(version(other)), "{other}");
        }
        assert!(version("0.10.0") > version("0.9.9"), "they are numbers");
    }

    #[test]
    fn it_is_three_numbers() {
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
        for text in ["", "1", "1.2", "1.2.3.4", "1.2.x", "1.-2.3", "ok"] {
            assert!(text.parse::<Version>().is_err(), "{text}");
        }
    }
}
