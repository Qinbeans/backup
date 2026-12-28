//! Which versions are here. Each has a folder of its own, and a small file says which one is
//! played: writing that is all that switching over takes, so it happens at once or not at all.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use backup::online::version::Version;
use serde::{Deserialize, Serialize};

const PROGRAM: &str = if cfg!(windows) {
    "backup.exe"
} else {
    "backup"
};

/// For how long somebody else may hold on to a file.
const WAITS: Duration = Duration::from_secs(10);

#[derive(Default, Serialize, Deserialize)]
struct Written {
    now: Option<String>,
    /// The one before, to go back to.
    before: Option<String>,
}

/// On Windows, whatever looks for viruses may have a new file open for a moment, and then neither it
/// nor its folder can be moved.
fn put(from: &Path, to: &Path) -> io::Result<()> {
    let since = Instant::now();
    loop {
        match fs::rename(from, to) {
            Err(error)
                if cfg!(windows)
                    && error.kind() == io::ErrorKind::PermissionDenied
                    && since.elapsed() < WAITS =>
            {
                std::thread::sleep(Duration::from_millis(100));
            }
            done => return done,
        }
    }
}

pub struct Installed {
    folder: PathBuf,
    now: Option<Version>,
    before: Option<Version>,
}

impl Installed {
    pub fn open(folder: &Path) -> Self {
        let written = fs::read(folder.join("installed.json")).ok();
        let written = written.and_then(|text| serde_json::from_slice(&text).ok());
        let Written { now, before } = written.unwrap_or_default();
        let new = |now, before| Self {
            folder: folder.into(),
            now,
            before,
        };
        let there = |version: Option<String>| {
            let version = version?.parse().ok()?;
            new(None, None)
                .program_of(version)
                .is_file()
                .then_some(version)
        };
        // If somebody has removed the newest, there is still the one before.
        match (there(now), there(before)) {
            (None, before) => new(before, None),
            (now, before) => new(now, before),
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn version(&self) -> Option<Version> {
        self.now
    }

    /// What is started.
    pub fn program(&self) -> Option<PathBuf> {
        self.now.map(|version| self.program_of(version))
    }

    fn games(&self) -> PathBuf {
        self.folder.join("games")
    }

    fn program_of(&self, version: Version) -> PathBuf {
        self.games().join(version.to_string()).join(PROGRAM)
    }

    /// Play the one in this folder from now on, which is moved to the others.
    pub fn switch(&mut self, version: Version, from: &Path) -> Result<()> {
        ensure!(
            from.join(PROGRAM).is_file(),
            "There is no game in the download"
        );
        let place = self.games().join(version.to_string());
        fs::create_dir_all(self.games())?;
        if place.exists() {
            // It was left there half way, or is to be mended.
            fs::remove_dir_all(&place).context("The old files cannot be removed")?;
        }
        put(from, &place).context("The game could not be put in its place")?;
        let before = self.now.filter(|now| *now != version).or(self.before);
        self.write(version, before)?;
        (self.now, self.before) = (Some(version), before);
        self.tidy();
        Ok(())
    }

    fn write(&self, now: Version, before: Option<Version>) -> Result<()> {
        let written = Written {
            now: Some(now.to_string()),
            before: before.map(|before| before.to_string()),
        };
        let new = self.folder.join("installed.json.new");
        let mut file = fs::File::create(&new)?;
        file.write_all(&serde_json::to_vec_pretty(&written)?)?;
        file.sync_all()?;
        put(&new, &self.folder.join("installed.json"))
            .context("The new version could not be made the current one")
    }

    /// Remove all others. If that fails, they only take up room.
    fn tidy(&self) {
        let keep = [self.now, self.before].map(|version| version.map(|v| v.to_string()));
        for entry in fs::read_dir(self.games()).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !keep.contains(&Some(name)) {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
}
