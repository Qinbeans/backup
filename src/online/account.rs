//! Who the player is without signing in: an account that a server on this computer has made for
//! whoever asked, by its key in a file. The launcher gives that key along when somebody signs in
//! for the first time, so that they keep what they have.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::storage::file;

/// The file in the folder of what the player owns.
pub const FILE: &str = "account.json";

/// It is told to nobody else, and never logged.
#[derive(Clone, Serialize, Deserialize)]
pub struct Known {
    pub account: Uuid,
    pub token: String,
}

impl Known {
    /// Accounts are kept by the address of their server, so that none learns the key of another.
    /// It only fails if the file cannot be read, and may have one in it.
    pub fn read(path: &Path, address: &str) -> Result<Option<Self>> {
        let text = file::text(path)?.unwrap_or_default();
        let all = serde_json::from_slice::<BTreeMap<String, Self>>(&text);
        Ok(all.ok().and_then(|mut all| all.remove(address)))
    }

    pub fn keep(&self, path: &Path, address: &str) -> Result<()> {
        let mut all = accounts(path)?;
        all.insert(address.into(), self.clone());
        write_secretly(path, &all)
    }
}

/// A file that cannot be understood is one with nobody in it. It is kept beside the new one.
fn accounts(path: &Path) -> Result<BTreeMap<String, Known>> {
    let Some(text) = file::text(path)? else {
        return Ok(BTreeMap::new());
    };
    Ok(serde_json::from_slice(&text).unwrap_or_else(|_| {
        // Without its old name it is in nobody's way.
        let _ = fs::rename(path, path.with_extension("json.broken"));
        BTreeMap::new()
    }))
}

/// Only the player can read it.
fn write_secretly(path: &Path, all: &BTreeMap<String, Known>) -> Result<()> {
    let new = path.with_extension("json.new");
    let written = || -> Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        // One that was left there could be open to others.
        let _ = fs::remove_file(&new);
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&new)?;
        file.write_all(&serde_json::to_vec_pretty(all)?)?;
        file.sync_all()?;
        Ok(fs::rename(&new, path)?)
    };
    written().with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_server_has_an_account_of_its_own() {
        let folder = std::env::temp_dir().join(format!("backup-account-{}", Uuid::new_v4()));
        let path = folder.join(FILE);
        let known = |token: &str| Known {
            account: Uuid::new_v4(),
            token: token.into(),
        };
        let read = |address| {
            Known::read(&path, address)
                .unwrap()
                .map(|known| known.token)
        };
        assert_eq!(read("http://localhost"), None);
        known("one").keep(&path, "http://localhost").unwrap();
        known("two").keep(&path, "http://[::1]").unwrap();
        assert_eq!(read("http://localhost").as_deref(), Some("one"));
        assert_eq!(read("https://play.example.org"), None);

        fs::write(&path, "{").unwrap();
        assert_eq!(read("http://localhost"), None);
        known("three").keep(&path, "http://localhost").unwrap();
        assert_eq!(read("http://localhost").as_deref(), Some("three"));
        assert!(path.with_extension("json.broken").is_file());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_account_that_cannot_be_read_is_not_replaced() {
        use crate::storage::file::tests::Kept;

        let (account, token) = (Uuid::new_v4(), "one".into());
        let one = Known { account, token };
        let all = BTreeMap::from([("http://localhost", &one)]);
        let kept = Kept::new(FILE, &serde_json::to_string(&all).unwrap());
        let held = kept.make_unreadable();
        assert!(Known::read(&kept.path(), "http://localhost").is_err());
        assert!(one.keep(&kept.path(), "http://[::1]").is_err());
        drop(held);
        assert!(kept.is_untouched());
        let read = Known::read(&kept.path(), "http://localhost").unwrap();
        assert_eq!(read.unwrap().token, "one");
    }
}
