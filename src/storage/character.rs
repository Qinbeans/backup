//! The character file: `~/.local/share/backup/character.json`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use backup_sim::character::{Character, Record, Stat, Stats};
use serde::{Deserialize, Serialize};

use super::file;
use crate::config::paths;
use crate::content::looks::Looks;

#[derive(Serialize, Deserialize)]
struct Saved {
    experience: u32,
    stats: SavedStats,
    record: SavedRecord,
    #[serde(default)]
    looks: SavedLooks,
}

#[derive(Serialize, Deserialize)]
struct SavedStats {
    strength: u8,
    dexterity: u8,
    agility: u8,
    /// Those from before there was any of this begin with it like everybody.
    #[serde(default = "first")]
    stamina: u8,
    intelligence: u8,
    /// The same, and that is with nothing.
    #[serde(default)]
    charisma: u8,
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

/// The ids of what they look like. Whoever was saved before there was any of it, or has something
/// that is gone, begins with the first of its kind.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct SavedLooks {
    face: String,
    hair: String,
    shirt: String,
    pants: String,
}

impl SavedLooks {
    fn of(looks: &Looks) -> Self {
        let [face, hair, shirt, pants] = looks.ids().map(String::from);
        Self {
            face,
            hair,
            shirt,
            pants,
        }
    }

    fn looks(&self) -> Looks {
        // In the order of `Kind::ALL`.
        Looks::named([&self.face, &self.hair, &self.shirt, &self.pants])
    }
}

impl Saved {
    fn of(character: &Character, looks: &Looks) -> Self {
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
                charisma: of(Stat::Charisma),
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
            looks: SavedLooks::of(looks),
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
            charisma,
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
        let stats = [
            strength,
            dexterity,
            agility,
            stamina,
            intelligence,
            charisma,
        ];
        let stats = Stats::new(stats)?;
        Character::restore(stats, self.experience, record)
    }
}

/// Who the player is, and where that is kept.
#[derive(Debug, Default)]
pub struct Sheet {
    pub character: Character,
    /// What they look like. It is kept on this computer only.
    pub looks: Looks,
    path: Option<PathBuf>,
}

impl Sheet {
    /// Whoever was saved, or a beginner. A file that makes no sense is put aside, and it only fails
    /// if there is one that can neither be read nor put aside. Whoever `is_online` is somebody else,
    /// who at first looks like the one here.
    pub fn open(is_online: bool) -> Result<Self> {
        match paths::whose(is_online) {
            Ok(folder) => {
                let path = folder.join("character.json");
                let is_first = is_online && !path.exists();
                let mut sheet = Self::at(path)?;
                if is_first {
                    sheet.looks = Self::open(false)?.looks;
                }
                Ok(sheet)
            }
            Err(error) => {
                file::failed(&error);
                Ok(Self::default())
            }
        }
    }

    /// Somebody with this much experience, who is kept nowhere.
    pub fn unsaved(experience: u32) -> Self {
        let mut sheet = Self::default();
        sheet.character.earn(experience);
        sheet
    }

    /// Who somebody is in a file, if that can be read. It stays as it is.
    pub fn kept(path: &Path) -> Option<Character> {
        file::look(path, |saved: Saved| Ok(saved.character())).ok()??
    }

    /// The same with another file.
    pub fn at(path: PathBuf) -> Result<Self> {
        let read = file::read(&path, |saved: Saved| {
            let looks = saved.looks.looks();
            let character = saved.character();
            let character = character.context("nobody can have these stats")?;
            Ok((character, looks))
        });
        let read = read.context(file::Unreadable("character"))?;
        let (character, looks) = read.unwrap_or_default();
        Ok(Self {
            character,
            looks,
            path: Some(path),
        })
    }

    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Err(error) = file::write(path, &Saved::of(&self.character, &self.looks)) {
            file::failed(&error);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::content::looks::Kind;

    #[test]
    fn somebody_is_the_same_after_a_restart() {
        let name = format!("backup-character-{}", uuid::Uuid::new_v4());
        let folder = std::env::temp_dir().join(name);
        let path = folder.join("character.json");
        let mut sheet = Sheet::at(path.clone()).unwrap();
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
        assert_eq!(Sheet::at(path.clone()).unwrap().character, sheet.character);

        // From before there was stamina or charisma.
        let old = fs::read_to_string(&path).unwrap();
        let old = old.replace("    \"stamina\": 3,\n", "");
        let old = old.replace(",\n    \"charisma\": 0", "");
        assert!(!old.contains("stamina") && !old.contains("charisma"));
        fs::write(&path, old).unwrap();
        assert_eq!(Sheet::at(path.clone()).unwrap().character, sheet.character);
        sheet.save();

        // What they look like, from before there was any of it and with something that is gone.
        assert_eq!(sheet.looks, Looks::default());
        sheet.looks = sheet.looks.with(Kind::Shirt, 3).with(Kind::Pants, 1);
        sheet.save();
        assert_eq!(Sheet::at(path.clone()).unwrap().looks, sheet.looks);
        let new = fs::read_to_string(&path).unwrap();
        let shirt = sheet.looks.get(Kind::Shirt).unwrap().id.as_str();
        let gone = new.replace(shirt, "a_shirt_of_gold");
        assert_ne!(gone, new);
        fs::write(&path, gone).unwrap();
        let other = Sheet::at(path.clone()).unwrap();
        assert_eq!(other.looks, sheet.looks.with(Kind::Shirt, 0));
        assert_eq!(other.character, sheet.character);
        let looks = new.find(",\n  \"looks\"").unwrap();
        fs::write(&path, format!("{}\n}}\n", &new[..looks])).unwrap();
        let old = Sheet::at(path.clone()).unwrap();
        assert_eq!(old.looks, Looks::default());
        assert_eq!(old.character, sheet.character);

        // More stats than experience pays for.
        let text = fs::read_to_string(&path).unwrap();
        let doctored = text.replace("\"strength\": 3", "\"strength\": 9");
        assert_ne!(doctored, text);
        fs::write(&path, doctored).unwrap();
        assert_eq!(
            Sheet::at(path.clone()).unwrap().character,
            Character::default()
        );
        assert!(path.with_extension("json.broken").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn nobody_begins_anew_because_the_file_cannot_be_read() {
        use crate::storage::file::tests::Kept;

        let sheet = Sheet::unsaved(350);
        let text = serde_json::to_string(&Saved::of(&sheet.character, &sheet.looks)).unwrap();
        let kept = Kept::new("character.json", &text);
        let held = kept.make_unreadable();
        let error = Sheet::at(kept.path()).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("Your character cannot be read. ")
        );
        drop(held);
        assert!(kept.is_untouched());
        assert_eq!(Sheet::at(kept.path()).unwrap().character, sheet.character);
    }
}
