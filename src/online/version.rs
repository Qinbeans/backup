//! Which versions go together. Two of the same minor version do, whatever their patch: the
//! rules, the numbers of the pack and the messages stay as they are in it, which
//! `tests/version.rs` watches over. A patch that could not wait can be an exception: see
//! [`Version::SINCE`].
//!
//! Before a release there can be candidates, such as 0.6.0-rc1. Anything may still change between
//! them, so each only goes with itself.

use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
    /// Which candidate it is, or [`FINAL`].
    candidate: u32,
}

/// The release itself, which comes after all of its candidates.
const FINAL: u32 = u32::MAX;

impl Version {
    /// The last one that does not say which it is.
    pub const SILENT: Self = Self {
        major: 0,
        minor: 1,
        patch: 0,
        candidate: FINAL,
    };

    /// The last patch that changed the rules within its minor version. Those before it and those from
    /// it on do not go together.
    pub const SINCE: Self = Self {
        major: 0,
        minor: 8,
        patch: 2,
        candidate: FINAL,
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
        let are_final = self.candidate == FINAL && other.candidate == FINAL;
        let is_same = (self.major, self.minor) == (other.major, other.minor)
            && (self >= Self::SINCE) == (other >= Self::SINCE);
        self == other || are_final && is_same
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        match self.candidate {
            FINAL => Ok(()),
            candidate => write!(f, "-rc{candidate}"),
        }
    }
}

/// It is not three numbers, with or without a candidate.
#[derive(Debug)]
pub struct NoVersion;

impl FromStr for Version {
    type Err = NoVersion;

    fn from_str(text: &str) -> Result<Self, NoVersion> {
        let (text, candidate) = match text.split_once("-rc") {
            Some((text, candidate)) => (text, candidate.parse().map_err(|_| NoVersion)?),
            None => (text, FINAL),
        };
        let mut parts = text.split('.').map(|part| part.parse().ok());
        let mut next = || parts.next().flatten().ok_or(NoVersion);
        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
            candidate,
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
    fn a_patch_with_other_rules_does_not_go_with_those_before_it() {
        let (before, since) = (version("0.8.1"), Version::SINCE);
        assert_eq!(since.to_string(), "0.8.2");
        assert!(!before.goes_with(since) && !since.goes_with(before));
        assert!(since.goes_with(version("0.8.4")));
        assert!(!since.goes_with(version("0.9.0")));
    }

    #[test]
    fn a_candidate_comes_before_its_release_and_only_goes_with_itself() {
        let (first, second, release) = ("0.6.0-rc1", "0.6.0-rc2", "0.6.0");
        assert!(version("0.5.9") < version(first));
        assert!(version(first) < version(second) && version(second) < version(release));
        assert!(version(first).goes_with(version(first)));
        for other in [second, release, "0.6.1"] {
            assert!(!version(first).goes_with(version(other)), "{other}");
            assert!(!version(other).goes_with(version(first)), "{other}");
        }
        assert_eq!(version(first).to_string(), first);
    }

    #[test]
    fn it_is_three_numbers() {
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
        for text in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "1.-2.3",
            "ok",
            "1.2-rc1",
            "1.2.3-rc",
            "1.2.3-rcx",
            "1.2.3-1",
        ] {
            assert!(text.parse::<Version>().is_err(), "{text}");
        }
    }
}
