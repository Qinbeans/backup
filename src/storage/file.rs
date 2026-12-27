//! Reading and writing the small JSON files the game keeps.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::logging::events;

/// What is in the file, or none if there is no such file.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let text = match fs::read(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    let value = serde_json::from_slice(&text);
    value
        .map(Some)
        .with_context(|| format!("understanding {}", path.display()))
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
