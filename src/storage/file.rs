//! Reading and writing the small JSON files the game keeps.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::logging::events;

/// How often a file is tried that another program has open, and how long to wait each time.
const TRIES: u32 = 6;
const WAITS: Duration = Duration::from_millis(200);

/// What is in the file, or none if there is no such file. A virus scanner or a backup may have it open
/// for a moment, so it is tried again for about a second.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let mut text = fs::read(path);
    for _ in 1..TRIES {
        match &text {
            Err(error) if error.kind() != ErrorKind::NotFound => {}
            _ => break,
        }
        thread::sleep(WAITS);
        text = fs::read(path);
    }
    let text = match text {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    let value = serde_json::from_slice(&text);
    value
        .map(Some)
        .with_context(|| format!("understanding {}", path.display()))
}

/// What went wrong with something other than the game's own files, and what to do about it. Whoever is
/// told so needs no other advice.
#[derive(Debug)]
pub struct Advice(pub &'static str);

impl fmt::Display for Advice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Advice {}

/// Whether nobody could look into the file, so that what is in it may be as good as ever.
pub fn is_shut(error: &anyhow::Error) -> bool {
    error.downcast_ref::<std::io::Error>().is_some()
}

/// Under another name first, so that a crash halfway leaves the old file whole.
pub fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let new = path.with_extension("json.new");
    let written = || -> Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&new, serde_json::to_vec_pretty(value)?)?;
        Ok(fs::rename(&new, path)?)
    };
    written().with_context(|| format!("writing {}", path.display()))
}

/// Rename a file that cannot be used, so that it is neither lost nor in the way.
pub fn put_aside(path: &Path) {
    if let Err(error) = fs::rename(path, path.with_extension("json.broken")) {
        failed(&error.into());
    }
}

pub fn failed(error: &anyhow::Error) {
    tracing::warn!(
        event = events::STORAGE_FAILED,
        reason = format!("{error:#}")
    );
}
