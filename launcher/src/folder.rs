//! Where the launcher keeps the game: `~/.local/share/backup-launcher`, or
//! `%LOCALAPPDATA%\backup-launcher`. What the player owns is in the game's own folder beside it,
//! and nothing here ever touches that.

use std::fs::{self, File, TryLockError};
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use backup::config::paths;

pub struct Folder {
    pub path: PathBuf,
    /// Held for as long as this launcher runs.
    _lock: File,
}

impl Folder {
    pub fn usual() -> Result<Self> {
        Self::open(paths::share()?.with_file_name("backup-launcher"))
    }

    /// Fails if another launcher is at work there.
    pub fn open(path: PathBuf) -> Result<Self> {
        let written = || format!("writing to {}", path.display());
        fs::create_dir_all(&path).with_context(written)?;
        let lock = File::create(path.join("lock")).with_context(written)?;
        match lock.try_lock() {
            Ok(()) => Ok(Self { path, _lock: lock }),
            Err(TryLockError::WouldBlock) => bail!("the launcher is running already"),
            Err(TryLockError::Error(error)) => Err(error).with_context(written),
        }
    }
}
