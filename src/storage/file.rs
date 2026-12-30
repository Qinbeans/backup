//! Reading and writing the small JSON files the game keeps.

use std::fmt;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::logging::events;

/// For how long somebody else may hold on to a file.
const WAITS: Duration = Duration::from_secs(1);
/// The same for a save. The game stands still meanwhile, and there may be one for each thing that is
/// moved. Whoever only looks at the file is done by then, and the next save has everything again.
const SAVE_WAITS: Duration = Duration::from_millis(250);

/// What a player is told of something that they own and that can neither be read nor set aside.
/// Whoever went on without it would save over it.
#[derive(Debug)]
pub struct Unreadable(pub &'static str);

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Only Windows keeps others from reading what somebody has open.
        let first = match cfg!(windows) {
            true => "Close whatever uses it",
            false => "Allow yourself to read and rename it,",
        };
        write!(f, "Your {} cannot be read. {first} and start again", self.0)
    }
}

/// On Windows, whatever looks for viruses may have a file open for a moment, and then nobody else
/// can read or move it.
pub fn patiently<T>(does: impl Fn() -> io::Result<T>) -> io::Result<T> {
    wait_for(WAITS, does)
}

fn wait_for<T>(waits: Duration, does: impl Fn() -> io::Result<T>) -> io::Result<T> {
    let since = Instant::now();
    // Windows says either that or that somebody else is using it or a part of it, which have no
    // names here.
    let is_held = |error: &io::Error| {
        error.kind() == ErrorKind::PermissionDenied || matches!(error.raw_os_error(), Some(32 | 33))
    };
    loop {
        match does() {
            Err(error) if cfg!(windows) && is_held(&error) && since.elapsed() < waits => {
                thread::sleep(Duration::from_millis(50));
            }
            done => return done,
        }
    }
}

/// The text of a file, or none if there is no such file.
pub fn text(path: &Path) -> Result<Option<Vec<u8>>> {
    match patiently(|| fs::read(path)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}

/// What `understand` makes of a file, or none if there is no such file. It stays as it is.
pub fn look<S: DeserializeOwned, T>(
    path: &Path,
    understand: impl FnOnce(S) -> Result<T>,
) -> Result<Option<T>> {
    text(path)?
        .map(|text| sense(path, &text, understand))
        .transpose()
}

/// The same, but one that makes no sense is put aside, and then there is none either. If it fails,
/// the file is still there, as it could not be read or put aside, and nothing may be written in its
/// place.
pub fn read<S: DeserializeOwned, T>(
    path: &Path,
    understand: impl FnOnce(S) -> Result<T>,
) -> Result<Option<T>> {
    let Some(text) = text(path)? else {
        return Ok(None);
    };
    match sense(path, &text, understand) {
        Ok(read) => Ok(Some(read)),
        Err(error) => {
            failed(&error);
            put_aside(path)?;
            Ok(None)
        }
    }
}

fn sense<S: DeserializeOwned, T>(
    path: &Path,
    text: &[u8],
    understand: impl FnOnce(S) -> Result<T>,
) -> Result<T> {
    let saved = serde_json::from_slice(text).map_err(Into::into);
    saved
        .and_then(understand)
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

/// Under another name first, so that a crash halfway leaves the old file whole.
pub fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let new = path.with_extension("json.new");
    let written = || -> Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&new, serde_json::to_vec_pretty(value)?)?;
        Ok(wait_for(SAVE_WAITS, || fs::rename(&new, path))?)
    };
    written().with_context(|| format!("writing {}", path.display()))
}

/// Rename a file that cannot be used, so that it is neither lost nor in the way. Neither are those
/// from before.
fn put_aside(path: &Path) -> Result<()> {
    let mut aside = path.with_extension("json.broken");
    let mut number = 1;
    while aside.exists() {
        number += 1;
        aside = path.with_extension(format!("json.broken{number}"));
    }
    patiently(|| fs::rename(path, &aside))
        .with_context(|| format!("setting {} aside", path.display()))
}

pub fn failed(error: &anyhow::Error) {
    tracing::warn!(
        event = events::STORAGE_FAILED,
        reason = format!("{error:#}")
    );
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A file in a folder of its own.
    pub struct Kept {
        folder: PathBuf,
        name: &'static str,
        text: String,
    }

    /// For as long as this is there, nobody can read the file.
    pub struct Held<'a>(&'a Kept);

    impl Kept {
        pub fn new(name: &'static str, text: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("backup-kept-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&folder).unwrap();
            let text = text.into();
            let kept = Self { folder, name, text };
            fs::write(kept.path(), &kept.text).unwrap();
            kept
        }

        pub fn path(&self) -> PathBuf {
            self.folder.join(self.name)
        }

        fn away(&self) -> PathBuf {
            self.folder.join("away")
        }

        /// With a folder in its place, which nobody can read as a file on any system, whoever they
        /// are. It can be renamed.
        pub fn make_unreadable(&self) -> Held<'_> {
            fs::rename(self.path(), self.away()).unwrap();
            fs::create_dir(self.path()).unwrap();
            Held(self)
        }

        /// Open it as another program does that lets others do only so much meanwhile.
        #[cfg(windows)]
        pub fn hold(&self, share: u32) -> fs::File {
            use std::os::windows::fs::OpenOptionsExt;

            let mut options = fs::OpenOptions::new();
            options.read(true).share_mode(share);
            options.open(self.path()).unwrap()
        }

        pub fn is_set_aside(&self) -> bool {
            self.path().with_extension("json.broken").exists()
        }

        pub fn is_untouched(&self) -> bool {
            let text = fs::read_to_string(self.path());
            !self.is_set_aside() && text.is_ok_and(|text| text == self.text)
        }
    }

    impl Drop for Held<'_> {
        fn drop(&mut self) {
            // If it was set aside, the test says so.
            let _ = fs::remove_dir(self.0.path());
            let _ = fs::rename(self.0.away(), self.0.path());
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    fn number(kept: &Kept) -> Result<Option<u8>> {
        read(&kept.path(), |number: u8| {
            anyhow::ensure!(number < 100, "it is too much");
            Ok(number)
        })
    }

    #[test]
    fn only_what_makes_no_sense_is_set_aside() {
        let kept = Kept::new("some.json", "7");
        assert_eq!(number(&kept).unwrap(), Some(7));
        assert!(kept.is_untouched());
        for broken in ["{ not json", "200"] {
            fs::write(kept.path(), broken).unwrap();
            assert_eq!(number(&kept).unwrap(), None);
            assert!(!kept.path().exists());
        }
        // The second did not replace the first.
        for (aside, text) in [("json.broken", "{ not json"), ("json.broken2", "200")] {
            let aside = kept.path().with_extension(aside);
            assert_eq!(fs::read_to_string(&aside).unwrap(), text);
            fs::remove_file(aside).unwrap();
        }
        assert_eq!(number(&kept).unwrap(), None, "there is none");
        assert!(!kept.is_set_aside());
    }

    #[test]
    fn what_cannot_be_read_stays_where_it_is() {
        let kept = Kept::new("some.json", "7");
        let held = kept.make_unreadable();
        assert!(number(&kept).is_err());
        assert!(!kept.is_set_aside());
        drop(held);
        assert_eq!(number(&kept).unwrap(), Some(7));
    }

    #[test]
    fn whoever_only_looks_at_a_file_leaves_it_there() {
        let kept = Kept::new("some.json", "{ not json");
        assert!(look(&kept.path(), Ok::<u8, _>).is_err());
        assert!(kept.is_untouched());
    }

    #[cfg(windows)]
    #[test]
    fn whoever_lets_go_of_it_soon_is_waited_for() {
        // Nobody else may do anything, or others may rename it.
        for share in [0, 4] {
            let kept = Kept::new("some.json", "7");
            let held = kept.hold(share);
            assert!(number(&kept).is_err());
            assert!(!kept.is_set_aside());
            let lets_go = thread::spawn(move || {
                thread::sleep(Duration::from_millis(300));
                drop(held);
            });
            assert_eq!(number(&kept).unwrap(), Some(7));
            lets_go.join().unwrap();
            assert!(kept.is_untouched());
        }
    }

    #[cfg(windows)]
    #[test]
    fn what_makes_no_sense_and_cannot_be_set_aside_stays_where_it_is() {
        let kept = Kept::new("some.json", "200");
        // Others may read it, or write to it as well, but not rename it.
        for share in [1, 3] {
            let held = kept.hold(share);
            assert!(number(&kept).is_err());
            drop(held);
            assert!(kept.is_untouched());
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_save_waits_for_whoever_reads_the_file() {
        let kept = Kept::new("some.json", "7");
        let (held, new) = (kept.hold(1), kept.path().with_extension("json.new"));
        assert!(write(&kept.path(), &8).is_err());
        assert!(kept.is_untouched());
        fs::remove_file(&new).unwrap();
        let lets_go = thread::spawn(move || {
            while !new.exists() {
                thread::sleep(Duration::from_millis(1));
            }
            thread::sleep(Duration::from_millis(80));
            drop(held);
        });
        write(&kept.path(), &8).unwrap();
        lets_go.join().unwrap();
        assert_eq!(number(&kept).unwrap(), Some(8));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_one_may_not_read_stays_where_it_is() {
        use std::os::unix::fs::PermissionsExt;

        let kept = Kept::new("some.json", "7");
        let allow = |mode| fs::set_permissions(kept.path(), fs::Permissions::from_mode(mode));
        allow(0o000).unwrap();
        // Root may read everything.
        if fs::read(kept.path()).is_err() {
            assert!(number(&kept).is_err());
        }
        allow(0o600).unwrap();
        assert!(kept.is_untouched());
    }
}
