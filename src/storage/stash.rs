//! The stash file: `~/.local/share/backup/stash.json`. For development only: once there is
//! a server, it keeps everybody's stash.

use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use backup_sim::stash::{Catalogue, Grid, Item, Place, Slot, Stash};
use serde::{Deserialize, Serialize};

use super::file;
use crate::config::paths;
use crate::content::kit::Kit;
use crate::content::placeholders;

/// What things were called in stashes saved before the guns had their names.
const RENAMED: [(&str, &str); 6] = [
    ("placeholder:pistol", "placeholder:g9"),
    ("placeholder:pistol_magazine", "placeholder:g9_magazine"),
    ("placeholder:shotgun", "placeholder:bernard"),
    ("placeholder:shotgun_s", "placeholder:add"),
    ("placeholder:smg", "placeholder:smg9"),
    ("placeholder:smg_magazine", "placeholder:smg9_magazine"),
];

fn present_name(kind: String) -> String {
    let renamed = RENAMED.iter().find(|(old, _)| *old == kind);
    renamed.map_or(kind, |(_, new)| (*new).into())
}

#[derive(Serialize, Deserialize)]
struct Saved {
    things: Vec<Thing>,
}

#[derive(Serialize, Deserialize)]
struct Thing {
    kind: String,
    #[serde(flatten)]
    place: SavedPlace,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "in", rename_all = "snake_case")]
enum SavedPlace {
    Stash { x: u8, y: u8, turned: bool },
    Backpack { x: u8, y: u8, turned: bool },
    Worn { slot: usize },
}

impl SavedPlace {
    fn of(place: Place) -> Self {
        match place {
            Place::Tiles { grid, x, y, turned } => match grid {
                Grid::Stash => Self::Stash { x, y, turned },
                Grid::Backpack => Self::Backpack { x, y, turned },
            },
            Place::Worn(slot) => Self::Worn {
                slot: Slot::ALL.iter().position(|s| *s == slot).unwrap_or(0),
            },
        }
    }

    fn place(&self) -> Option<Place> {
        let tiles = |grid, x, y, turned| Some(Place::Tiles { grid, x, y, turned });
        match *self {
            Self::Stash { x, y, turned } => tiles(Grid::Stash, x, y, turned),
            Self::Backpack { x, y, turned } => tiles(Grid::Backpack, x, y, turned),
            Self::Worn { slot } => Slot::ALL.get(slot).copied().map(Place::Worn),
        }
    }
}

/// Where the stash is kept, and what is in it.
pub struct Locker {
    pub stash: Stash,
    pub catalogue: Catalogue,
    path: Option<PathBuf>,
}

impl Locker {
    /// What was saved, or what everybody starts with.
    pub fn open() -> Self {
        match paths::share() {
            Ok(folder) => Self::at(folder.join("stash.json")),
            Err(error) => {
                file::failed(&error);
                Self::unsaved()
            }
        }
    }

    /// What everybody starts with, and it is kept nowhere. For tests.
    pub fn unsaved() -> Self {
        Self {
            stash: placeholders::first_stash(),
            catalogue: placeholders::catalogue(),
            path: None,
        }
    }

    fn at(path: PathBuf) -> Self {
        let mut locker = Self::unsaved();
        match read(&path, &locker.catalogue) {
            Ok(Some(stash)) => {
                locker.stash = stash;
                placeholders::top_up(&mut locker.stash, &locker.catalogue);
            }
            Ok(None) => {}
            Err(error) => {
                file::failed(&error);
                file::put_aside(&path);
            }
        }
        locker.path = Some(path);
        locker
    }

    /// What comes along into a raid: the weapons that are worn, and the magazines in the
    /// backpack.
    pub fn kit(&self) -> Kit {
        let things = self.stash.things().map(|(_, packed)| packed);
        let packed = things.filter(|packed| {
            let place = packed.place;
            matches!(place, Place::Tiles { grid, .. } if grid == Grid::Backpack)
        });
        Kit {
            weapons: [Slot::FirstWeapon, Slot::SecondWeapon]
                .map(|slot| placeholders::looks(&self.stash.worn(slot)?.item.kind).model),
            magazines: packed
                .filter_map(|packed| placeholders::magazine(&packed.item.kind))
                .collect(),
        }
    }

    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        let things = self.stash.things().map(|(_, packed)| Thing {
            kind: packed.item.kind.clone(),
            place: SavedPlace::of(packed.place),
        });
        let things = things.collect();
        if let Err(error) = file::write(path, &Saved { things }) {
            file::failed(&error);
        }
    }
}

/// Everything goes through the rules again, so a doctored file cannot pack more than fits.
fn read(path: &Path, catalogue: &Catalogue) -> Result<Option<Stash>> {
    let Some(Saved { mut things }) = file::read(path)? else {
        return Ok(None);
    };
    // Worn things first: without the backpack there is no room in it.
    things.sort_by_key(|thing| !matches!(thing.place, SavedPlace::Worn { .. }));
    let mut stash = Stash::new(placeholders::STASH_SIZE);
    for Thing { kind, place } in things {
        let kind = present_name(kind);
        let place = place
            .place()
            .ok_or_else(|| anyhow!("{kind} is worn nowhere"))?;
        stash
            .add(Item { kind: kind.clone() }, place, catalogue)
            .map_err(|why| anyhow!("{kind} cannot be at {place:?}: {why:?}"))?;
    }
    Ok(Some(stash))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn places(locker: &Locker) -> Vec<(String, String)> {
        let things = locker.stash.things();
        let mut all: Vec<_> = things
            .map(|(_, p)| (p.item.kind.clone(), format!("{:?}", p.place)))
            .collect();
        all.sort();
        all
    }

    #[test]
    fn nothing_is_lost_that_was_saved_under_an_old_name() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let old = r#"{"things": [
            {"kind": "placeholder:smg", "in": "worn", "slot": 0},
            {"kind": "placeholder:pistol", "in": "worn", "slot": 1},
            {"kind": "placeholder:backpack", "in": "worn", "slot": 4},
            {"kind": "placeholder:smg_magazine", "in": "backpack", "x": 0, "y": 0, "turned": false},
            {"kind": "placeholder:pistol_magazine", "in": "backpack", "x": 1, "y": 0, "turned": false},
            {"kind": "placeholder:pistol_magazine", "in": "backpack", "x": 2, "y": 0, "turned": false},
            {"kind": "placeholder:shotgun", "in": "stash", "x": 6, "y": 0, "turned": true},
            {"kind": "placeholder:shotgun_s", "in": "stash", "x": 8, "y": 0, "turned": true}]}"#;
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, old).unwrap();
        let locker = Locker::at(path.clone());
        assert!(!path.with_extension("json.broken").exists());
        let expected = Kit {
            weapons: [Some("weapons/smg9"), Some("weapons/g9")],
            magazines: vec!["core:g9_magazine"; 2],
        };
        assert_eq!(locker.kit(), expected);
        let all = places(&locker);
        for (name, x) in [("placeholder:bernard", 6), ("placeholder:add", 8)] {
            let place = Place::Tiles {
                grid: Grid::Stash,
                x,
                y: 0,
                turned: true,
            };
            let kept = (name.to_owned(), format!("{place:?}"));
            assert_eq!(all.iter().filter(|(kind, _)| kind == name).count(), 1);
            assert!(all.contains(&kept), "{all:?}");
        }
        // Whoever has one gets no second one, and it is saved under its present name.
        locker.save();
        let saved = fs::read_to_string(&path).unwrap();
        assert!(
            RENAMED
                .iter()
                .all(|(old, _)| !saved.contains(&format!("\"{old}\"")))
        );
        assert_eq!(places(&Locker::at(path.clone())), all);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn places_survive_a_restart() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::at(path.clone());
        let find = |locker: &Locker, kind: &str| {
            let mut things = locker.stash.things();
            things.find(|(_, p)| p.item.kind == kind).unwrap().0
        };
        let backpack = find(&locker, "placeholder:backpack");
        let bandage = find(&locker, "placeholder:bandage");
        let catalogue = locker.catalogue.clone();
        let worn = Place::Worn(Slot::Backpack);
        // The bandage has a lower number than the backpack, and still needs it first.
        locker.stash.put(backpack, worn, &catalogue).unwrap();
        let inside = Place::Tiles {
            grid: Grid::Backpack,
            x: 2,
            y: 3,
            turned: true,
        };
        locker.stash.put(bandage, inside, &catalogue).unwrap();
        locker.save();
        assert_eq!(places(&Locker::at(path.clone())), places(&locker));

        let doctored = r#"{"things": [
            {"kind": "placeholder:helmet", "in": "stash", "x": 0, "y": 0, "turned": false},
            {"kind": "placeholder:helmet", "in": "stash", "x": 1, "y": 1, "turned": false}]}"#;
        fs::write(&path, doctored).unwrap();
        assert_eq!(
            places(&Locker::at(path.clone())),
            places(&Locker::unsaved())
        );
        assert!(path.with_extension("json.broken").exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
