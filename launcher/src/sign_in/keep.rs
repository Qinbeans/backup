//! Where the pass is kept: with the passwords of the system, which are the Secret Service on Linux
//! and the Credential Manager on Windows. It is never in a file of ours.

use anyhow::Result;
use keyring::v1::{Entry, Error};
use serde::{Deserialize, Serialize};

const SERVICE: &str = "backup-launcher";

/// Somebody who has signed in.
#[derive(Clone, Serialize, Deserialize)]
pub struct Kept {
    pub name: String,
    /// What new sessions are made with. Nobody but the server is told.
    pub pass: String,
}

/// One for each server.
#[derive(Clone)]
pub enum Keep {
    System {
        server: String,
    },
    /// Only for as long as the launcher runs, for tests.
    Nowhere,
}

impl Keep {
    fn entry(&self) -> Result<Option<Entry>, Error> {
        match self {
            Self::System { server } => Entry::new(SERVICE, server).map(Some),
            Self::Nowhere => Ok(None),
        }
    }

    pub fn read(&self) -> Result<Option<Kept>> {
        let Some(entry) = self.entry()? else {
            return Ok(None);
        };
        match entry.get_password() {
            // What we cannot read is of no use to anybody.
            Ok(text) => Ok(serde_json::from_str(&text).ok()),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub fn write(&self, kept: &Kept) -> Result<()> {
        if let Some(entry) = self.entry()? {
            entry.set_password(&serde_json::to_string(kept)?)?;
        }
        Ok(())
    }

    pub fn forget(&self) -> Result<()> {
        match self.entry()?.map(|entry| entry.delete_credential()) {
            None | Some(Ok(()) | Err(Error::NoEntry)) => Ok(()),
            Some(Err(error)) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "writes to the passwords of whoever runs it, and may ask them to unlock those"
    )]
    fn the_system_keeps_what_it_is_told() {
        let new = || Keep::System {
            server: format!("https://test-{}.invalid", std::process::id()),
        };
        let keep = new();
        assert!(keep.read().unwrap().is_none());
        keep.forget().unwrap();
        for pass in ["the pass", "another"] {
            let (name, pass) = ("Jörg 🦌".into(), pass.into());
            keep.write(&Kept { name, pass }).unwrap();
        }
        // The next launcher finds it.
        let kept = new().read().unwrap().unwrap();
        assert_eq!((&*kept.name, &*kept.pass), ("Jörg 🦌", "another"));
        keep.forget().unwrap();
        assert!(new().read().unwrap().is_none());
    }
}
