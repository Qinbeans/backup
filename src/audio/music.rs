use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use beam::{Manager, MusicPlayer};

use super::bank::MIDDLE;
use super::turns::{Do, Turns};
use crate::config::paths;
use crate::logging::events;

/// The longest that a frame counts for, so that loading something is no jump in a fade.
const LONGEST: f32 = 0.05;

/// Every song in the core pack's `music` folder, one after another.
pub struct Music {
    /// With their names.
    songs: Vec<(String, MusicPlayer)>,
    turns: Turns,
}

impl Music {
    pub fn load(manager: Option<&Manager>) -> Result<Self> {
        let folder = paths::core_pack()?.join("music");
        let mut files = Vec::new();
        if folder.is_dir() {
            for entry in fs::read_dir(&folder)? {
                files.push(entry?.path());
            }
        }
        files.retain(|path| path.extension().is_some_and(|kind| kind == "ogg"));
        files.sort();
        let mut songs = Vec::new();
        for file in files {
            let Some(manager) = manager else { break };
            let name = file.file_stem().unwrap_or_default().to_string_lossy();
            let path = file.to_str().context("a song's path is not UTF-8")?;
            let song = MusicPlayer::new(manager, &name, path)?;
            song.set_looping(false);
            song.set_pan(MIDDLE);
            songs.push((name.into_owned(), song));
        }
        // Not the same one first each time the game is started.
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let first = now.map_or(0, |now| now.as_secs() as usize);
        let turns = Turns::new(songs.len(), first);
        Ok(Self { songs, turns })
    }

    /// Has to be called every frame. `wanted` is whether there is music here.
    pub fn update(&mut self, delta: f32, wanted: bool, volume: f32, manager: &Manager) {
        let Some((_, song)) = self.songs.get(self.turns.now()) else {
            return;
        };
        song.set_volume(volume * self.turns.level());
        song.update(delta, manager);
        let over = !song.is_playing();
        let what = self.turns.update(delta.min(LONGEST), wanted, over);
        self.follow(what);
    }

    /// Stop at once, and go on from there when there is music again.
    pub fn hush(&mut self) {
        let what = self.turns.hush();
        self.follow(what);
    }

    fn follow(&self, what: Do) {
        let Some((name, song)) = self.songs.get(self.turns.now()) else {
            return;
        };
        match what {
            Do::Nothing => {}
            Do::Start(_) => {
                song.play();
                tracing::info!(event = events::SONG_STARTED, song = name);
            }
            Do::Pause => song.pause(),
            Do::Resume => song.resume(),
        }
    }
}
