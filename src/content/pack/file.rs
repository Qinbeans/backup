//! Reading files of a pack. Every error names the file.

use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;

/// Packs may come from anybody.
const LARGEST: u64 = 16 << 20;

pub fn bytes(path: &Path) -> Result<Vec<u8>> {
    let shown = path.display();
    let size = fs::metadata(path)
        .with_context(|| format!("could not read {shown}"))?
        .len();
    ensure!(size <= LARGEST, "{shown} is too large");
    fs::read(path).with_context(|| format!("could not read {shown}"))
}

/// The error also names the field and the line.
pub fn json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_slice(&bytes(path)?).with_context(|| format!("{} is broken", path.display()))
}

/// The file that `path` calls `name`, which has to be in the same folder or below.
pub fn beside(path: &Path, name: &str) -> Result<PathBuf> {
    let inside = Path::new(name)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    ensure!(inside && !name.is_empty(), "{name:?} is outside the pack");
    let file = path.with_file_name(name);
    ensure!(file.is_file(), "there is no {name}");
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::paths;

    #[test]
    fn nothing_leaves_the_pack() {
        let path = paths::core_pack().unwrap().join("weapons/g9/weapon.json");
        assert!(beside(&path, "g9.vox").is_ok());
        for name in ["", "../smg9/smg9.vox", "/etc/passwd", "missing.vox"] {
            assert!(beside(&path, name).is_err(), "{name}");
        }
    }
}
