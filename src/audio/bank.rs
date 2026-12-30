use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use backup_sim::utils::vec3::Vec3;
use beam::{AudioSource, Manager};

use super::echo;

/// How many times the same recording can be heard at once.
const VOICES: i32 = 4;
/// How many times one of these can be. Of an echo there are as many recordings as may ring at once.
fn voices(file: &Path) -> i32 {
    let is_echo = file
        .parent()
        .is_some_and(|folder| folder.ends_with(echo::FOLDER));
    if is_echo { 1 } else { VOICES }
}

/// Packs may come from anybody.
const LARGEST: u64 = 4 << 20;
/// Up to where something is as loud as it gets, and from where nothing is heard, in metres.
const NEAR: f32 = 2.5;
const FAR: f32 = 45.0;

/// The sounds in one folder. `fire_1.wav` and `fire_2.wav` are both `fire`, and take turns.
#[derive(Default)]
pub struct Bank {
    sounds: BTreeMap<String, Takes>,
}

#[derive(Default)]
struct Takes {
    sources: Vec<AudioSource>,
    next: Cell<usize>,
}

impl Bank {
    /// Without the folder, nothing is heard.
    pub fn load(folder: &Path, manager: &Manager) -> Result<Self> {
        let mut bank = Self::default();
        for (name, files) in files(folder)? {
            for file in files {
                bank.add(&name, &file, manager)?;
            }
        }
        Ok(bank)
    }

    /// One more recording of a sound.
    pub fn add(&mut self, name: &str, file: &Path, manager: &Manager) -> Result<()> {
        let path = file.to_str().context("a sound's path is not UTF-8")?;
        let source = AudioSource::new(manager, name, path)?;
        source.set_voices(manager, voices(file))?;
        // How loud it is from how far is worked out here, so beam is to leave that be.
        source.set_reference_distance(FAR);
        let takes = self.sounds.entry(name.to_owned()).or_default();
        takes.sources.push(source);
        Ok(())
    }

    pub fn has(&self, name: &str) -> bool {
        self.sounds.contains_key(name)
    }

    /// Whether there is such a sound. What a pack leaves out is silent.
    pub fn play(&self, name: &str, volume: f32) -> bool {
        self.play_from(name, volume, None)
    }

    /// The same for what is heard at any distance, as loud as `volume` says. Only its direction counts.
    pub fn play_towards(&self, name: &str, volume: f32, from: Vec3) -> bool {
        let near = from.length().max(NEAR) / NEAR;
        let here = Vec3::new(from.x / near, from.y / near, from.z / near);
        self.play_from(name, volume / loudness(here.length()), Some(here))
    }

    /// The same, coming from somewhere: how far to the right, up and ahead, in metres. Over
    /// headphones it is heard from there. What has no place is in the middle of the head.
    pub fn play_from(&self, name: &str, volume: f32, from: Option<Vec3>) -> bool {
        let Some(Takes { sources, next }) = self.sounds.get(name) else {
            return false;
        };
        let source = &sources[next.get()];
        next.set((next.get() + 1) % sources.len());
        source.set_volume(volume * from.map_or(1.0, |from| loudness(from.length())));
        match from {
            Some(from) => source.place(from.x, from.y, from.z),
            None => source.unplace(),
        }
        source.play();
        true
    }
}

/// Between which distances in metres a shot begins to be heard as one far away does, and is only that.
const ROLLS: [f32; 2] = [15.0, 45.0];
/// From where on nothing is heard of that either.
const ROLLS_OUT: f32 = 1500.0;

/// How loud a shot far away is, beside the same one near by.
pub fn rolls(distance: f32) -> f32 {
    let [from, all] = ROLLS;
    let begins = ((distance - from) / (all - from)).clamp(0.0, 1.0);
    let falls = 2.0 * all / (all + distance.max(all));
    begins * falls * (1.0 - distance / ROLLS_OUT).clamp(0.0, 1.0)
}

/// How loud something is from that far.
pub fn loudness(distance: f32) -> f32 {
    (NEAR / distance.max(NEAR)) * (1.0 - distance / FAR).clamp(0.0, 1.0)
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
    fn what_is_far_away_is_quiet() {
        assert_eq!(loudness(1.0), 1.0 - 1.0 / FAR);
        assert!(loudness(4.0) > loudness(8.0) && loudness(60.0) == 0.0);
    }

    #[test]
    fn a_shot_rolls_over_the_hills() {
        assert_eq!(rolls(10.0), 0.0);
        assert!(rolls(45.0) > rolls(300.0) && rolls(300.0) > rolls(800.0));
        assert!(rolls(800.0) > 0.02 && rolls(1600.0) == 0.0);
    }
}
