//! The game's releases: which is the newest, and how it gets onto this computer.

mod download;
mod installed;
mod manifest;
mod unpack;

use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use anyhow::Context;

pub use installed::Installed;
pub use manifest::{Build, Latest, Manifest, PLATFORM, look};

/// Why something did not come to its end.
#[derive(Debug)]
pub enum Stopped {
    Cancelled,
    Failed(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for Stopped {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

/// How far it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Far {
    /// So many bytes of all are here.
    Downloading(u64, u64),
    Unpacking,
}

/// Bring this release here, beside the one there is, and only switch over once all of it is.
pub fn install(
    manifest: &Manifest,
    installed: &mut Installed,
    cancel: &AtomicBool,
    mut tell: impl FnMut(Far),
) -> Result<(), Stopped> {
    let build = manifest
        .build()
        .context("There is none for this computer")?;
    let folder = installed.folder().join("download");
    // Whatever an earlier try has left.
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).context("The folder of the launcher cannot be written to")?;
    let done = bring(build, manifest, installed, &folder, cancel, &mut tell);
    let _ = fs::remove_dir_all(&folder);
    done
}

fn bring(
    build: &Build,
    manifest: &Manifest,
    installed: &mut Installed,
    folder: &Path,
    cancel: &AtomicBool,
    tell: &mut dyn FnMut(Far),
) -> Result<(), Stopped> {
    let (archive, game) = (folder.join("archive"), folder.join("game"));
    download::download(build, &archive, cancel, tell)?;
    tell(Far::Unpacking);
    unpack::unpack(&archive, build.is_zip(), &game, cancel)?;
    installed.switch(manifest.version, &game)?;
    Ok(())
}
