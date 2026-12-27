use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use beam::{AudioSource, Manager};

/// How many times the same recording can be heard at once.
const VOICES: i32 = 4;
/// Packs may come from anybody.
const LARGEST: u64 = 4 << 20;
/// beam takes 0.5 for the middle, but raylib 0.
pub const MIDDLE: f32 = 0.0;

/// The sounds in one folder. `fire_1.wav` and `fire_2.wav` are both `fire`, and take turns.
#[derive(Default)]
pub struct Bank {
    sounds: BTreeMap<String, Takes>,
}

struct Takes {
    sources: Vec<AudioSource>,
    next: Cell<usize>,
}

impl Bank {
    /// Without the folder, nothing is heard.
    pub fn load(folder: &Path, manager: &Manager) -> Result<Self> {
        let mut sounds = BTreeMap::new();
        for (name, files) in files(folder)? {
            let mut sources = Vec::new();
            for file in files {
                let path = file.to_str().context("a sound's path is not UTF-8")?;
                let source = AudioSource::new(manager, &name, path)?;
                source.set_voices(manager, VOICES)?;
                source.set_pan(MIDDLE);
                sources.push(source);
            }
            let next = Cell::new(0);
            sounds.insert(name, Takes { sources, next });
        }
        Ok(Self { sounds })
    }

    /// Whether there is such a sound. What a pack leaves out is silent.
    pub fn play(&self, name: &str, volume: f32) -> bool {
        let Some(Takes { sources, next }) = self.sounds.get(name) else {
            return false;
        };
        let source = &sources[next.get()];
        next.set((next.get() + 1) % sources.len());
        source.set_volume(volume);
        source.play();
        true
    }
}

/// Every sound in a folder by its name, with the files it is in.
pub fn files(folder: &Path) -> Result<BTreeMap<String, Vec<PathBuf>>> {
    let mut found = BTreeMap::<_, Vec<_>>::new();
    if !folder.is_dir() {
        return Ok(found);
    }
    let shown = folder.display();
    let entries = fs::read_dir(folder).with_context(|| format!("could not read {shown}"))?;
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|kind| kind != "wav") {
            continue;
        }
        let size = path.metadata()?.len();
        ensure!(size <= LARGEST, "{} is too large", path.display());
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let name = stem.trim_end_matches(|c: char| c.is_ascii_digit());
        let name = name.strip_suffix('_').unwrap_or(&stem).to_owned();
        found.entry(name).or_default().push(path);
    }
    for files in found.values_mut() {
        files.sort();
    }
    Ok(found)
}
