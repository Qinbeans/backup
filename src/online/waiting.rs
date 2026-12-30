//! Raids that are over and wait to be sent, each in a file of its own: a line about it, and its
//! recording.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::messages::{End, MOST_BYTES, Start};
use crate::storage::file;

const KIND: &str = "raid";
/// Beyond so many, the oldest is let go of.
const MOST: usize = 100;
/// The same for those that could not be sent.
const MOST_ASIDE: usize = 10;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Raid {
    pub raid: Uuid,
    pub start: Start,
    pub end: End,
}

/// A raid that has begun and has no end yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Open {
    pub raid: Uuid,
    pub start: Start,
}

/// What it is called in the folder, for as long as it goes on.
const OPEN: &str = "open.json";
/// How often the game shows that it still runs, and after how long without that it does not.
pub const BEATS: Duration = Duration::from_secs(2);
const SILENT: Duration = Duration::from_secs(10);

/// The folder that they are in.
#[derive(Clone, Debug)]
pub struct Waiting(PathBuf);

impl Waiting {
    pub fn new(folder: PathBuf) -> Self {
        Self(folder)
    }

    pub fn keep(&self, raid: &Raid, recording: &[u8]) -> Result<()> {
        fs::create_dir_all(&self.0).with_context(|| self.shown())?;
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        // So that their names are in the order of time.
        let since = since.map_or(0, |since| since.as_millis());
        let path = self.0.join(format!("{since:015}-{}.{KIND}", raid.raid));
        let new = path.with_extension("new");
        let written = || -> Result<()> {
            let mut file = fs::File::create(&new)?;
            file.write_all(&serde_json::to_vec(raid)?)?;
            file.write_all(b"\n")?;
            file.write_all(recording)?;
            file.sync_all()?;
            Ok(fs::rename(&new, &path)?)
        };
        written().with_context(|| format!("writing {}", path.display()))?;
        self.trim(&self.0, MOST);
        Ok(())
    }

    /// It begins, which is known here before anywhere else: if the game is gone before its end, it
    /// is lost.
    pub fn begin(&self, open: &Open) -> Result<()> {
        file::write(&self.0.join(OPEN), open)
    }

    /// It still goes on. Whatever is wrong with that shows elsewhere.
    pub fn beat(&self) {
        let file = fs::File::options().write(true).open(self.0.join(OPEN));
        let _ = file.and_then(|file| file.set_modified(SystemTime::now()));
    }

    /// It has ended, or was given up.
    pub fn shut(&self) -> Result<()> {
        match fs::remove_file(self.0.join(OPEN)) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(error).with_context(|| self.shown())
            }
            _ => Ok(()),
        }
    }

    /// The one that has no end, and whether a game is still in it.
    pub fn open(&self) -> Result<Option<(Open, bool)>> {
        let path = self.0.join(OPEN);
        let Some(open) = file::look(&path, Ok)? else {
            return Ok(None);
        };
        let since = fs::metadata(&path)?.modified()?.elapsed();
        Ok(Some((open, since.is_ok_and(|since| since < SILENT))))
    }

    fn shown(&self) -> String {
        format!("in {}", self.0.display())
    }

    /// All of them, the oldest first.
    pub fn all(&self) -> Result<Vec<PathBuf>> {
        files(&self.0).with_context(|| self.shown())
    }

    /// None if it cannot be understood.
    pub fn read(path: &Path) -> Result<Option<(Raid, Vec<u8>)>> {
        let most = MOST_BYTES + backup_recording::MOST_BYTES;
        let mut bytes = Vec::new();
        let file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
        file.take(most as u64).read_to_end(&mut bytes)?;
        let Some(line) = bytes.iter().position(|byte| *byte == b'\n') else {
            return Ok(None);
        };
        let raid = serde_json::from_slice(&bytes[..line]).ok();
        Ok(raid.map(|raid| (raid, bytes.split_off(line + 1))))
    }

    /// Which raid a file is about, by its name.
    pub fn id(path: &Path) -> Option<Uuid> {
        let name = path.file_stem()?.to_str()?;
        name.split_once('-')?.1.parse().ok()
    }

    /// It has been dealt with.
    pub fn done(&self, path: &Path) -> Result<()> {
        fs::remove_file(path).with_context(|| format!("removing {}", path.display()))
    }

    /// It cannot be sent, but may still tell somebody why.
    pub fn set_aside(&self, path: &Path) -> Result<()> {
        let aside = self.0.join("aside");
        let moved = || -> Result<()> {
            fs::create_dir_all(&aside)?;
            let name = path.file_name().context("it has no name")?;
            Ok(fs::rename(path, aside.join(name))?)
        };
        moved().with_context(|| format!("setting {} aside", path.display()))?;
        self.trim(&aside, MOST_ASIDE);
        Ok(())
    }

    /// Whatever cannot be removed is tried again the next time.
    fn trim(&self, folder: &Path, most: usize) {
        let all = files(folder).unwrap_or_default();
        for path in &all[..all.len().saturating_sub(most)] {
            let _ = fs::remove_file(path);
        }
    }
}

fn files(folder: &Path) -> Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let paths = entries.map(|entry| Ok(entry?.path()));
    let mut paths = paths.collect::<Result<Vec<_>>>()?;
    paths.retain(|path| path.extension().is_some_and(|kind| kind == KIND));
    paths.sort();
    Ok(paths)
}

#[cfg(test)]
pub mod tests {
    use super::super::messages::{Data, Outcome};
    use super::super::things::Person;
    use super::*;

    pub fn folder() -> PathBuf {
        std::env::temp_dir().join(format!("backup-raids-{}", Uuid::new_v4()))
    }

    pub fn raid() -> Raid {
        Raid {
            raid: Uuid::new_v4(),
            start: Start {
                map: "factory".into(),
                seed: 1,
                chance: 2,
                time: 3,
                data: Data {
                    money: 500,
                    things: Vec::new(),
                    made: Default::default(),
                    person: Person::default(),
                },
            },
            end: End {
                outcome: Outcome::Left,
                kills: 0,
                health: [1; 6],
                things: Vec::new(),
            },
        }
    }

    #[test]
    fn they_wait_in_order_and_come_back_whole() {
        let folder = folder();
        let waiting = Waiting::new(folder.clone());
        assert!(waiting.all().unwrap().is_empty());
        let raids = [raid(), raid()];
        for (number, raid) in (0..).zip(&raids) {
            waiting.keep(raid, &[number, b'\n', 9]).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        let all = waiting.all().unwrap();
        assert_eq!(all.len(), 2);
        for ((number, raid), path) in (0..).zip(&raids).zip(&all) {
            let (read, recording) = Waiting::read(path).unwrap().unwrap();
            assert_eq!((&read, &recording[..]), (raid, &[number, b'\n', 9][..]));
        }
        waiting.done(&all[0]).unwrap();
        waiting.set_aside(&all[1]).unwrap();
        assert!(waiting.all().unwrap().is_empty());
        assert_eq!(files(&folder.join("aside")).unwrap().len(), 1);
        fs::write(folder.join("0-broken.raid"), b"no line").unwrap();
        let broken = &waiting.all().unwrap()[0];
        assert!(Waiting::read(broken).unwrap().is_none());
        fs::remove_dir_all(folder).unwrap();
    }
}
