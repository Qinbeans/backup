//! Where raids can be, from `maps/<id>.json` in the core pack.

use std::fs;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use backup_sim::level::Level;
use backup_sim::level::rooms;
use serde::{Deserialize, Serialize};

use super::pack::{self, Air, Lies};
use crate::config::paths;

/// Makes a level from a number.
type Builder = fn(u64) -> Level;

/// The code that builds the levels that maps ask for by name.
fn builder(name: &str) -> Option<Builder> {
    match name {
        "factory" => Some(rooms::factory),
        "forest" => Some(rooms::forest),
        "dam" => Some(rooms::dam),
        "moor" => Some(rooms::moor),
        "carpathia" => Some(rooms::carpathia),
        "quarry" => Some(rooms::quarry),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Map {
    pub id: &'static str,
    pub name: &'static str,
    /// The same in capitals, as places are written on the picture of the region.
    pub sign: &'static str,
    pub says: &'static str,
    pub place: [f32; 2],
    /// The numbers of others that a way leads to.
    pub roads: Vec<usize>,
    pub air: Air,
    /// What lies around there now and then.
    pub lies: Vec<Lies>,
    /// Without these, nobody can go there yet.
    level: Option<(Builder, &'static str)>,
}

impl Map {
    pub fn is_open(&self) -> bool {
        self.level.is_some()
    }

    /// Everything that is there.
    pub fn build(&self, seed: u64) -> Result<Level> {
        let (build, _) = self.level.with_context(|| self.missing())?;
        Ok(build(seed))
    }

    /// Who comes, and when.
    pub fn raid(&self) -> Result<pack::Raid> {
        let (_, raid) = self.level.with_context(|| self.missing())?;
        pack::Raid::load(pack::name(raid)?)
    }

    fn missing(&self) -> String {
        format!("nobody can go to {} yet", self.name)
    }
}

/// All of them, from the north to the south. They are read once.
pub fn open() -> Result<&'static [Map]> {
    static ALL: OnceLock<Vec<Map>> = OnceLock::new();
    if let Some(all) = ALL.get() {
        return Ok(all);
    }
    let all = read()?;
    Ok(ALL.get_or_init(|| all))
}

/// The same for where nothing can be done about a broken file. The menu has opened them
/// before, and that is where it is told.
pub fn all() -> &'static [Map] {
    open().unwrap_or_default()
}

/// The number of the one with this id.
pub fn number(id: &str) -> Option<usize> {
    all().iter().position(|map| map.id == id)
}

fn read() -> Result<Vec<Map>> {
    let folder = paths::core_pack()?.join("maps");
    let shown = folder.display();
    let entries = fs::read_dir(&folder).with_context(|| format!("could not read {shown}"))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        let id = path.file_stem().and_then(|stem| stem.to_str());
        files.push(pack::Map::load(id.context("a map's name is not UTF-8")?)?);
    }
    files.sort_by(|a, b| {
        let north = a.place[1].total_cmp(&b.place[1]);
        north.then_with(|| a.id.cmp(&b.id))
    });
    let maps = files.iter().map(|file| {
        let map = known(file, &files);
        map.with_context(|| format!("maps/{}.json is broken", file.id))
    });
    maps.collect()
}

fn known(file: &pack::Map, all: &[pack::Map]) -> Result<Map> {
    // Kept for as long as the game runs.
    let keep = |words: &str| &*words.to_owned().leak();
    let roads = file.roads.iter().map(|id| {
        let name = pack::name(id)?;
        let to = all.iter().position(|map| map.id == name);
        to.with_context(|| format!("roads: there is no map {id}"))
    });
    let level = file.level.as_ref().zip(file.raid.as_ref());
    let level = level.map(|(level, raid)| {
        let build = builder(level).with_context(|| format!("level: nothing builds {level:?}"))?;
        pack::Raid::load(pack::name(raid)?)?;
        anyhow::Ok((build, keep(raid)))
    });
    Ok(Map {
        id: keep(&file.id),
        name: keep(&file.name),
        sign: keep(&file.name.to_uppercase()),
        says: keep(&file.says),
        place: file.place,
        roads: roads.collect::<Result<_>>()?,
        air: file.air,
        lies: file.lies.clone(),
        level: level.transpose()?,
    })
}

/// What maps were called once, for settings that remember that.
const RENAMED: [(&str, &str); 1] = [("woods", "forest")];

/// The id of a map, as settings remember it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Id(pub &'static str);

impl Id {
    const LONGEST: usize = 64;
    /// Where one goes who has not been anywhere yet.
    pub const FIRST: Self = Self("factory");

    /// `None` if there is no such map.
    pub fn of(id: &str) -> Option<Self> {
        let map = all().iter().find(|map| map.id == id)?;
        Some(Self(map.id))
    }

    /// The one of the map with this number.
    pub fn of_number(map: usize) -> Self {
        all().get(map).map_or(Self::FIRST, |map| Self(map.id))
    }

    /// The number of that map, or of the first one if it is no longer there.
    pub fn number(self) -> usize {
        number(self.0).or(number(Self::FIRST.0)).unwrap_or(0)
    }
}

impl Default for Id {
    fn default() -> Self {
        Self::FIRST
    }
}

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        // Settings are read once in a game, so that this is kept is no matter.
        let id = String::deserialize(from)?;
        if let Some((_, now)) = RENAMED.iter().find(|(before, _)| *before == id) {
            return Ok(Self(now));
        }
        Ok(match id.len() <= Self::LONGEST {
            true => Self(id.leak()),
            false => Self::FIRST,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_map_in_the_pack_loads_and_can_be_played() {
        let maps = open().unwrap();
        let places = maps.iter().map(|map| map.place[1]);
        assert!(places.is_sorted());
        for map in maps {
            assert_eq!(
                number(map.id),
                Some(all().iter().position(|m| m.id == map.id).unwrap())
            );
            assert_eq!(map.build(1).is_ok(), map.is_open(), "{}", map.id);
            assert_eq!(map.raid().is_ok(), map.is_open(), "{}", map.id);
        }
        assert!(maps[Id::FIRST.number()].is_open());
        assert!(maps.iter().any(|map| !map.roads.is_empty()));
    }

    #[test]
    fn a_map_that_is_gone_is_replaced_by_the_first() {
        let id: Id = serde_json::from_str("\"atlantis\"").unwrap();
        assert_eq!(id.number(), Id::FIRST.number());
        assert_eq!(serde_json::to_string(&Id("forest")).unwrap(), "\"forest\"");
    }

    #[test]
    fn settings_that_remember_an_old_name_still_work() {
        for (before, now) in RENAMED {
            let id: Id = serde_json::from_str(&format!("{before:?}")).unwrap();
            assert_eq!(id, Id(now));
            assert!(number(now).is_some() && number(before).is_none());
        }
    }
}
