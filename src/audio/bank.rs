use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use backup_sim::utils::vec3::Vec3;
use beam::{AudioSource, Manager};

/// How many times the same recording can be heard at once.
const VOICES: i32 = 4;
/// Packs may come from anybody.
const LARGEST: u64 = 4 << 20;
/// beam takes 0.5 for the middle, but raylib 0.
pub const MIDDLE: f32 = 0.0;
/// Up to where something is as loud as it gets, and from where nothing is heard, in metres.
const NEAR: f32 = 2.5;
const FAR: f32 = 45.0;
/// How much of a sound one ear can lose. The other always hears some.
const ASIDE: f32 = 0.8;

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
        self.play_from(name, volume, None)
    }

    /// The same, coming from somewhere: how far to the right, up and ahead, in metres.
    pub fn play_from(&self, name: &str, volume: f32, from: Option<Vec3>) -> bool {
        let Some(Takes { sources, next }) = self.sounds.get(name) else {
            return false;
        };
        let source = &sources[next.get()];
        next.set((next.get() + 1) % sources.len());
        let (gain, pan) = from.map_or((1.0, MIDDLE), heard);
        source.set_volume(volume * gain);
        source.set_pan(pan);
        source.play();
        true
    }
}

/// How loud something is from there, and how far to a side.
fn heard(from: Vec3) -> (f32, f32) {
    let distance = from.length();
    let gain = (NEAR / distance.max(NEAR)) * (1.0 - distance / FAR).clamp(0.0, 1.0);
    let flat = from.x.hypot(from.z);
    // Close to the head it is on neither side.
    (gain, from.x / flat.max(1.0) * ASIDE)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_far_away_is_quiet_and_what_is_beside_one_on_that_side() {
        let at = |x, z| heard(Vec3::new(x, 0.0, z));
        assert_eq!(at(0.0, 1.0), (1.0 - 1.0 / FAR, 0.0));
        assert!(at(0.0, 4.0).0 > at(0.0, 8.0).0 && at(0.0, 60.0).0 == 0.0);
        assert_eq!((at(5.0, 0.0).1, at(-5.0, 0.0).1), (ASIDE, -ASIDE));
        assert!(at(3.0, 3.0).1 < ASIDE);
    }
}
