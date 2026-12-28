//! The character file: `~/.local/share/backup/character.json`.

use std::path::PathBuf;

use anyhow::{Context, Result};
use backup_sim::character::{Character, Record, Stat, Stats};
use serde::{Deserialize, Serialize};

use super::file;
use crate::config::paths;

#[derive(Serialize, Deserialize)]
struct Saved {
    experience: u32,
    stats: SavedStats,
    record: SavedRecord,
}

#[derive(Serialize, Deserialize)]
struct SavedStats {
    strength: u8,
    dexterity: u8,
    agility: u8,
    /// Those from before there was any begin with it like everybody.
    #[serde(default = "first")]
    stamina: u8,
    intelligence: u8,
}

fn first() -> u8 {
    Stats::FIRST
}

/// Something that was not counted yet when it was saved begins at 0.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct SavedRecord {
    raids: u32,
    escapes: u32,
    deaths: u32,
    kills: u32,
    looted: u32,
    metres: f64,
    seconds: f64,
}

impl Saved {
    fn of(character: &Character) -> Self {
        let of = |stat| character.stats().get(stat);
        let Record {
            raids,
            escapes,
            deaths,
            kills,
            looted,
            metres,
            seconds,
        } = character.record;
        Self {
            experience: character.experience(),
            stats: SavedStats {
                strength: of(Stat::Strength),
                dexterity: of(Stat::Dexterity),
                agility: of(Stat::Agility),
                stamina: of(Stat::Stamina),
                intelligence: of(Stat::Intelligence),
            },
            record: SavedRecord {
                raids,
                escapes,
                deaths,
                kills,
                looted,
                metres,
                seconds,
            },
        }
    }

    /// None if nobody can be like that.
    fn character(self) -> Option<Character> {
        let SavedStats {
            strength,
            dexterity,
            agility,
            stamina,
            intelligence,
        } = self.stats;
        let SavedRecord {
            raids,
            escapes,
            deaths,
            kills,
            looted,
            metres,
            seconds,
        } = self.record;
        let record = Record {
            raids,
            escapes,
            deaths,
            kills,
            looted,
            metres,
            seconds,
        };
        // In the order of `Stat::ALL`.
        let stats = Stats::new([strength, dexterity, agility, stamina, intelligence])?;
        Character::restore(stats, self.experience, record)
    }
}

/// Who the player is, and where that is kept.
#[derive(Debug, Default)]
pub struct Sheet {
    pub character: Character,
    path: Option<PathBuf>,
}

impl Sheet {
    /// Whoever was saved, or a beginner. A file that cannot be used is put aside.
    pub fn open() -> Self {
        match paths::share() {
            Ok(folder) => Self::at(folder.join("character.json")),
            Err(error) => {
                file::failed(&error);
                Self::default()
            }
        }
    }

    /// Somebody with this much experience, who is kept nowhere.
    pub fn unsaved(experience: u32) -> Self {
        let mut sheet = Self::default();
        sheet.character.earn(experience);
        sheet
    }

    fn at(path: PathBuf) -> Self {
        let read = || -> Result<Option<Character>> {
            let Some(saved) = file::read::<Saved>(&path)? else {
                return Ok(None);
            };
            let character = saved.character();
            character.context("nobody can have these stats").map(Some)
        };
        let character = read().unwrap_or_else(|error| {
            file::failed(&error);
            file::put_aside(&path);
            None
        });
        Self {
            character: character.unwrap_or_default(),
            path: Some(path),
        }
    }

    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Err(error) = file::write(path, &Saved::of(&self.character)) {
            file::failed(&error);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn somebody_is_the_same_after_a_restart() {
        let name = format!("backup-character-{}", uuid::Uuid::new_v4());
        let folder = std::env::temp_dir().join(name);
        let path = folder.join("character.json");
        let mut sheet = Sheet::at(path.clone());
        assert_eq!(sheet.character, Character::default());
        sheet.character.earn(350);
        assert!(sheet.character.spend(Stat::Agility));
        sheet.character.record = Record {
            raids: 3,
            kills: 12,
            metres: 1234.5,
            ..Record::default()
        };
        sheet.save();
        assert_eq!(Sheet::at(path.clone()).character, sheet.character);

        // From before there was stamina.
        let old = fs::read_to_string(&path).unwrap();
        let old = old.replace("    \"stamina\": 3,\n", "");
        assert!(!old.contains("stamina"));
        fs::write(&path, old).unwrap();
        assert_eq!(Sheet::at(path.clone()).character, sheet.character);
        sheet.save();

        // More stats than experience pays for.
        let text = fs::read_to_string(&path).unwrap();
        let doctored = text.replace("\"strength\": 3", "\"strength\": 9");
        assert_ne!(doctored, text);
        fs::write(&path, doctored).unwrap();
        assert_eq!(Sheet::at(path.clone()).character, Character::default());
        assert!(path.with_extension("json.broken").exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
