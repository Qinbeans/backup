//! Up to 0.6.1, what is kept was in a folder on Windows that other programs have, too. Whoever has
//! played before finds everything again in the new one.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};

use super::file;
use crate::config::paths::{self, Kept};
use crate::logging::events;

/// For how long somebody else may hold on to a file.
const WAITS: Duration = Duration::from_secs(1);

/// Move what is still in the old folders. To be called before anything is read. If it fails, all of
/// it stays in the old folder and is used there, until the next start. It is only an error if a part
/// was moved and cannot be put back: whoever played then would lose the rest.
pub fn move_in() -> Result<()> {
    // Whoever asks for a folder that there is none for says so.
    for kept in paths::kept().into_iter().flatten() {
        let brought = bring(&kept);
        // Even if it has worked: another game that started at the same time may have failed, and put
        // back what it had moved.
        if kept.is_split() {
            let split =
                "What you own is in two folders now. Close whatever uses them and start again";
            return Err(match brought {
                Ok(_) => anyhow!(split),
                Err(error) => error.context(split),
            });
        }
        match brought {
            Ok(0) => {}
            Ok(count) => tracing::info!(event = events::FILES_MOVED, count),
            Err(error) => file::failed(&error),
        }
    }
    Ok(())
}

/// Everything or nothing, and only what we know by its name. Nothing is overwritten: what is in the
/// new folder already is newer. Returns how many there were.
fn bring(kept: &Kept) -> Result<usize> {
    let Some(before) = &kept.before else {
        return Ok(0);
    };
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    for name in kept.names {
        let (from, to) = (before.join(name), kept.now.join(name));
        if !from.exists() {
            continue;
        }
        let bring = || {
            if to.try_exists()? {
                return Ok(false);
            }
            fs::create_dir_all(&kept.now)?;
            put(&from, &to).map(|()| true)
        };
        match bring() {
            Ok(true) => moved.push((from, to)),
            Ok(false) => {}
            // Another game has started at the same time, and was faster.
            Err(_) if !from.exists() && to.exists() => {}
            Err(error) => {
                for (from, to) in moved.iter().rev() {
                    let back = put(to, from);
                    let back = back.with_context(|| format!("putting back {}", from.display()));
                    if let Err(error) = back {
                        file::failed(&error);
                    }
                }
                let shown = || format!("moving {} to {}", from.display(), to.display());
                return Err(error).with_context(shown);
            }
        }
    }
    Ok(moved.len())
}

/// On Windows, whatever looks for viruses may have a file open for a moment, and then it cannot be
/// moved.
fn put(from: &Path, to: &Path) -> io::Result<()> {
    let since = Instant::now();
    // Windows says either that or that somebody else is using it, which has no name here.
    let is_held = |error: &io::Error| {
        error.kind() == ErrorKind::PermissionDenied || error.raw_os_error() == Some(32)
    };
    loop {
        match fs::rename(from, to) {
            Err(error) if cfg!(windows) && is_held(&error) && since.elapsed() < WAITS => {
                thread::sleep(Duration::from_millis(50));
            }
            done => return done,
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    const NAMES: [&str; 4] = ["away.json", "stash.json", "character.json", "raids"];

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let folder = std::env::temp_dir().join(format!("backup-moving-{}", Uuid::new_v4()));
            fs::create_dir_all(folder.join("backup")).unwrap();
            Self(folder)
        }

        fn kept(&self) -> Kept {
            Kept {
                now: self.0.join("insat.io/Backup"),
                before: Some(self.0.join("backup")),
                names: &NAMES,
            }
        }

        fn write(&self, name: &str, text: &str) {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn read(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.0.join(name)).ok()
        }

        fn is_in_use(&self, folder: &str) -> bool {
            self.kept().in_use() == self.0.join(Path::new(folder))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn whoever_played_before_finds_everything_again() {
        let at = Scratch::new();
        at.write("backup/stash.json", "a stash");
        at.write("backup/character.json", "somebody");
        at.write("backup/raids/1.raid", "a raid");
        at.write("backup/away.json", "a raid with friends");
        // What others have there is theirs.
        at.write("backup/lastCompatBackupTime.txt", "0");
        assert!(at.is_in_use("backup"));

        assert_eq!(bring(&at.kept()).unwrap(), 4);
        assert!(at.is_in_use("insat.io/Backup"));
        let read = |name: &str| at.read(&format!("insat.io/Backup/{name}"));
        assert_eq!(read("stash.json").as_deref(), Some("a stash"));
        assert_eq!(read("character.json").as_deref(), Some("somebody"));
        assert_eq!(read("raids/1.raid").as_deref(), Some("a raid"));
        assert_eq!(read("away.json").as_deref(), Some("a raid with friends"));
        assert_eq!(read("lastCompatBackupTime.txt"), None);
        assert!(at.read("backup/lastCompatBackupTime.txt").is_some());
        assert_eq!(at.read("backup/stash.json"), None);
        assert_eq!(bring(&at.kept()).unwrap(), 0);
    }

    #[test]
    fn whoever_is_new_begins_in_the_new_folder() {
        let at = Scratch::new();
        at.write("backup/lastCompatBackupTime.txt", "0");
        assert_eq!(bring(&at.kept()).unwrap(), 0);
        assert!(at.is_in_use("insat.io/Backup"));
        assert!(!at.0.join("insat.io").exists());
    }

    /// The launcher logs there before the game has moved anything.
    #[test]
    fn a_new_folder_with_only_logs_is_in_nobodys_way() {
        let at = Scratch::new();
        at.write("insat.io/Backup/logs/backup.jsonl", "");
        at.write("backup/stash.json", "a stash");
        assert!(at.is_in_use("backup"));
        assert_eq!(bring(&at.kept()).unwrap(), 1);
        assert!(at.is_in_use("insat.io/Backup"));
    }

    /// Such as when an older version was played in between.
    #[test]
    fn nothing_in_the_new_folder_is_overwritten() {
        let at = Scratch::new();
        at.write("insat.io/Backup/stash.json", "the newer one");
        at.write("backup/stash.json", "the older one");
        assert_eq!(bring(&at.kept()).unwrap(), 0);
        assert!(at.is_in_use("insat.io/Backup"));
        let stash = at.read("insat.io/Backup/stash.json");
        assert_eq!(stash.as_deref(), Some("the newer one"));
        assert_eq!(
            at.read("backup/stash.json").as_deref(),
            Some("the older one")
        );
    }

    #[test]
    fn what_cannot_be_moved_is_used_where_it_is() {
        let at = Scratch::new();
        at.write("backup/stash.json", "a stash");
        // A file where the new folder should be.
        at.write("insat.io", "");
        assert!(bring(&at.kept()).is_err());
        assert!(at.is_in_use("backup"));
        assert_eq!(at.read("backup/stash.json").as_deref(), Some("a stash"));
    }

    #[test]
    fn a_move_that_was_cut_short_is_finished() {
        let at = Scratch::new();
        at.write("insat.io/Backup/stash.json", "a stash");
        at.write("backup/character.json", "somebody");
        assert!(at.kept().is_split());
        assert_eq!(bring(&at.kept()).unwrap(), 1);
        assert!(!at.kept().is_split());
        let character = at.read("insat.io/Backup/character.json");
        assert_eq!(character.as_deref(), Some("somebody"));
    }

    /// Windows does not move what somebody has open without letting others remove it.
    #[cfg(windows)]
    #[test]
    fn it_is_everything_or_nothing() {
        use std::os::windows::fs::OpenOptionsExt;

        let at = Scratch::new();
        at.write("backup/stash.json", "a stash");
        at.write("backup/character.json", "somebody");
        let path = at.0.join("backup/character.json");
        // Others may read and write it.
        let open = fs::OpenOptions::new().read(true).share_mode(3).open(path);
        let open = open.unwrap();
        assert!(bring(&at.kept()).is_err());
        assert!(!at.kept().is_split());
        assert!(at.is_in_use("backup"));
        assert_eq!(at.read("backup/stash.json").as_deref(), Some("a stash"));
        assert_eq!(at.read("insat.io/Backup/stash.json"), None);

        drop(open);
        assert_eq!(bring(&at.kept()).unwrap(), 2);
        assert!(at.is_in_use("insat.io/Backup"));
    }
}
