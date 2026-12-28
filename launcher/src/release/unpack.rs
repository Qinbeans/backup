use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, bail, ensure};
use tar::EntryType;

use super::Stopped;

/// The most that comes out of an archive, in bytes.
const MOST: u64 = 8 << 30;

const BROKEN: &str = "The download cannot be unpacked";

/// Unpack an archive into a folder that is not there yet. All of it is in one folder in there,
/// which is left out.
pub fn unpack(archive: &Path, is_zip: bool, to: &Path, cancel: &AtomicBool) -> Result<(), Stopped> {
    fs::create_dir_all(to)?;
    let file = BufReader::new(File::open(archive)?);
    let out = Out {
        to,
        cancel,
        left: MOST,
    };
    if is_zip {
        zip(file, out)
    } else {
        tar(file, out)
    }
}

struct Out<'a> {
    to: &'a Path,
    cancel: &'a AtomicBool,
    left: u64,
}

/// Where this belongs, without the folder that everything is in. None for that folder itself.
/// Fails if it leads anywhere else.
fn place(name: &Path) -> Result<Option<PathBuf>> {
    let mut parts = name.components().filter(|part| *part != Component::CurDir);
    let mut inside = PathBuf::new();
    let mut is_first = true;
    for part in &mut parts {
        let Component::Normal(part) = part else {
            bail!("{} leads out of its folder", name.display());
        };
        // On Windows, this is another file or something that is none.
        ensure!(
            !part.to_string_lossy().contains(':'),
            "{} is no name",
            name.display()
        );
        if !std::mem::take(&mut is_first) {
            inside.push(part);
        }
    }
    Ok((!inside.as_os_str().is_empty()).then_some(inside))
}

impl Out<'_> {
    fn folder(&self, name: &Path) -> Result<()> {
        if let Some(place) = place(name)? {
            fs::create_dir_all(self.to.join(place))?;
        }
        Ok(())
    }

    fn file(&mut self, name: &Path, runs: bool, from: &mut impl Read) -> Result<(), Stopped> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(Stopped::Cancelled);
        }
        let place = place(name).context(BROKEN)?;
        let path = self
            .to
            .join(place.context("a file outside").context(BROKEN)?);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut options = fs::OpenOptions::new();
        // Nothing is written twice, nor through anything that is there already.
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, if runs { 0o755 } else { 0o644 });
        #[cfg(not(unix))]
        let _ = runs;
        let mut file = options.open(&path)?;
        let long = io::copy(&mut from.take(self.left + 1), &mut file);
        let long = long.context("The game could not be unpacked. Is the disk full?")?;
        self.left = self.left.checked_sub(long).context(BROKEN)?;
        Ok(())
    }
}

fn tar(file: impl Read, mut out: Out) -> Result<(), Stopped> {
    let file = ruzstd::decoding::StreamingDecoder::new(file);
    let file = file.map_err(|error| anyhow::anyhow!("{error}").context(BROKEN))?;
    let mut archive = tar::Archive::new(file);
    for entry in archive.entries()? {
        let mut entry = entry.context(BROKEN)?;
        let name = entry.path().context(BROKEN)?.into_owned();
        match entry.header().entry_type() {
            EntryType::Directory => out.folder(&name).context(BROKEN)?,
            EntryType::Regular => {
                let runs = entry.header().mode().is_ok_and(|mode| mode & 0o100 != 0);
                out.file(&name, runs, &mut entry)?;
            }
            // Links could lead anywhere, and there are none in the game.
            kind => {
                let what = anyhow::anyhow!("{} is a {kind:?}", name.display());
                return Err(what.context(BROKEN).into());
            }
        }
    }
    Ok(())
}

fn zip(file: impl Read + io::Seek, mut out: Out) -> Result<(), Stopped> {
    let mut archive = zip::ZipArchive::new(file).context(BROKEN)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).context(BROKEN)?;
        // Some programs for Windows write their own kind of slash.
        let name = PathBuf::from(entry.name()?.replace('\\', "/"));
        if entry.is_dir() || entry.name()?.ends_with('\\') {
            out.folder(&name).context(BROKEN)?;
        } else if entry.is_file() {
            let runs = entry.unix_mode().is_some_and(|mode| mode & 0o100 != 0);
            out.file(&name, runs, &mut entry)?;
        } else {
            let what = anyhow::anyhow!("{} is a link", name.display());
            return Err(what.context(BROKEN).into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_leads_out_of_the_folder() {
        let at = |name: &str| place(Path::new(name));
        assert_eq!(at("game/").unwrap(), None);
        assert_eq!(
            at("./game/packs/a.json").unwrap().unwrap(),
            Path::new("packs/a.json")
        );
        for bad in ["/etc/passwd", "../a", "game/../../a", "game/a:b", "/"] {
            assert!(at(bad).is_err(), "{bad}");
        }
    }
}
