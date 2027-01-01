//! What the names in a recording stand for, from the core pack.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use anyhow::{Context, Result};
use backup_recording::{Begin, Book, hash};
use backup_sim::character::Stats;
use backup_sim::explosives::{GRENADES, Grenade};
use backup_sim::player::{Begins, Loadout, Magazines, Weapon};
use backup_sim::raid::Raid;
use backup_sim::stash::Slot;
use backup_sim::time::Time;

use crate::config::paths;
use crate::content::cast::Cast;
use crate::content::kit::Gun;
use crate::content::pack::{self, Npc};
use crate::content::{maps, placeholders};
use crate::storage::stash::{Locker, Stock};

/// The folders with files that the rules get their numbers from.
const NUMBERS: [&str; 9] = [
    "ammo",
    "containers",
    "items",
    "magazines",
    "maps",
    "npcs",
    "raids",
    "recipes",
    "weapons",
];
/// How many guns are remembered. There are more ways to put one together than anybody needs.
const MOST_GUNS: usize = 512;

pub struct Core {
    hash: u64,
    /// Everything that can be in a gun's name or on it: folders of the pack.
    folders: Vec<&'static str>,
    guns: Mutex<BTreeMap<Gun, Weapon>>,
}

/// How a recording calls a gun.
pub fn named(gun: &Gun) -> backup_recording::Gun {
    let fitted = gun.fitted.iter();
    backup_recording::Gun {
        name: gun.folder.into(),
        fitted: fitted.map(|(at, on)| (at.clone(), (*on).into())).collect(),
        slots: gun
            .slots
            .iter()
            .map(|(at, slot)| (at.clone(), *slot))
            .collect(),
    }
}

/// What the rules know of somebody who takes this along.
pub fn loadout(taken: &Locker, stats: Stats) -> Result<Loadout> {
    let kit = taken.kit();
    let Stock { magazines, shells } = taken.stock()?;
    let slots = [Slot::FirstWeapon, Slot::SecondWeapon];
    let mut begins = [Begins::Full; 2];
    for (begins, slot) in begins.iter_mut().zip(slots) {
        let gun = taken.worn(slot);
        let Some((id, gun)) = gun.and_then(|id| Some((id, taken.gun(id)?))) else {
            continue;
        };
        let inside = taken.tube_in(id, &gun.rules()?)?;
        let inside = inside.or(taken.magazine_in(id)?);
        *begins = match taken.chamber_of(id)? {
            Some(round) => Begins::Ready(inside, round),
            None => Begins::With(inside),
        };
    }
    Ok(Loadout {
        begins,
        dials: slots.map(|slot| {
            let gun = taken.worn(slot).and_then(|id| taken.stash.get(id));
            gun.map_or([0; 3], |packed| packed.item.dials)
        }),
        magazines: Magazines::new(magazines),
        shells,
        grenades: placeholders::grenades_of(taken.grenades())?,
        stats,
        grams: taken.grams(),
        ..kit.rules()?
    })
}

/// How a raid begins for somebody who takes this along. The first wave comes first.
pub fn begin(pack: u64, raid: Place, taken: &Locker, stats: Stats) -> Result<Begin> {
    let Place {
        map,
        seed,
        chance,
        time,
    } = raid;
    let guns = taken.kit().weapons;
    Ok(Begin {
        pack,
        map: map.into(),
        seed,
        chance,
        time,
        skipped: 0,
        guns: guns.each_ref().map(|gun| gun.as_ref().map(named)),
        loadout: loadout(taken, stats)?,
    })
}

/// Which raid it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place<'a> {
    pub map: &'a str,
    pub seed: u64,
    pub chance: u64,
    /// The time of the day at which it begins.
    pub time: Time,
}

/// With everybody who comes.
fn filled(raid: Raid, cast: &Cast) -> Result<Raid> {
    let kinds = cast.kinds()?;
    let raid = raid.with_waves(cast.waves(&kinds));
    Ok(cast.ends(raid, &kinds))
}

/// A raid of several who go together, and who comes in it. The place's own chance decides only
/// that, and `secret` everything else.
pub fn together(place: Place, secret: u64, loadouts: &[Loadout]) -> Result<(Raid, Cast)> {
    let map = maps::open()?.iter().find(|map| map.id == place.map);
    let map = map.context("there is no such map")?;
    let (first, others) = loadouts.split_first().context("nobody goes")?;
    let raid = Raid::new(map.build(place.seed)?, secret, first);
    let raid = others.iter().fold(raid, Raid::with_player);
    let raid = raid.with_time(place.time);
    let cast = Cast::of_raid(&map.raid()?, 0, place.chance)?;
    Ok((filled(raid, &cast)?, cast))
}

impl Core {
    pub fn open() -> Result<Self> {
        let kinds = placeholders::tagged()?.into_iter().map(|(kind, _)| kind);
        Ok(Self {
            hash: numbers()?,
            folders: kinds.filter_map(|k| placeholders::looks(k).model).collect(),
            guns: Mutex::default(),
        })
    }

    /// Who is in a raid like this.
    pub fn cast(&self, begin: &Begin) -> Result<Cast> {
        let map = maps::open()?.iter().find(|map| map.id == begin.map);
        let raid = map.context("there is no such map")?.raid()?;
        Cast::of_raid(&raid, begin.skipped.into(), begin.chance)
    }

    /// The gun of that name, if somebody can have it.
    pub fn gun(&self, gun: &backup_recording::Gun) -> Option<Gun> {
        let folder = |name: &str| self.folders.iter().copied().find(|f| *f == name);
        let is_gun = |folder: &&str| folder.starts_with("weapons/");
        let mut known = Gun::bare(folder(&gun.name).filter(is_gun)?);
        for (place, on) in &gun.fitted {
            known = known.with(place, folder(on)?);
        }
        for (place, slot) in &gun.slots {
            known = known.in_slot(place, *slot);
        }
        Some(known)
    }

    /// The raid that this is the beginning of. Its loadout has to have its weapons.
    fn begin(&self, begin: &Begin) -> Result<Raid> {
        let map = maps::open()?.iter().find(|map| map.id == begin.map);
        let map = map.context("there is no such map")?;
        let raid = Raid::new(map.build(begin.seed)?, begin.chance, &begin.loadout);
        filled(raid.with_time(begin.time), &self.cast(begin)?)
    }
}

impl Book for Core {
    fn pack(&self) -> u64 {
        self.hash
    }

    fn weapon(&self, gun: &backup_recording::Gun) -> Option<Weapon> {
        let gun = self.gun(gun)?;
        let mut known = self.guns.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(weapon) = known.get(&gun) {
            return Some(*weapon);
        }
        let weapon = gun.rules().ok()?;
        if known.len() < MOST_GUNS {
            known.insert(gun, weapon);
        }
        Some(weapon)
    }

    fn under(&self, gun: &backup_recording::Gun) -> Option<Weapon> {
        self.gun(gun)?.under().ok()?
    }

    fn grenades(&self) -> [Option<Grenade>; GRENADES] {
        placeholders::grenade_rules().unwrap_or_default()
    }

    fn raid(&self, begin: &Begin) -> Option<Raid> {
        self.begin(begin).ok()
    }
}

/// A hash over every number that the rules get from the pack, but not over how things look or
/// sound.
pub fn numbers() -> Result<u64> {
    let core = paths::core_pack()?;
    let mut files = Vec::new();
    for folder in NUMBERS {
        find(&core, folder, &mut files)?;
    }
    files.sort();
    let mut all = Vec::new();
    for name in files {
        let text = pack::file::bytes(&core.join(&name))?;
        all.extend(name.as_bytes());
        // Some systems end lines in their own way.
        all.extend(text.into_iter().filter(|byte| *byte != b'\r'));
    }
    // The boxes that can be hit come from models, and what things weigh is not in the pack yet.
    let mut npcs = Vec::new();
    find(&core, "npcs", &mut npcs)?;
    npcs.sort();
    for name in npcs {
        let id = name
            .strip_prefix("npcs/")
            .and_then(|n| n.strip_suffix(".json"));
        if let Some(id) = id.filter(|id| !id.contains('/')) {
            let npc = Npc::load(id)?;
            all.extend(format!("{:?}", npc.rules(&npc.shape()?)?).into_bytes());
        }
    }
    all.extend(format!("{:?}", placeholders::catalogue()?).into_bytes());
    Ok(hash(all))
}

/// The JSON files below a folder, by their names in the pack.
fn find(core: &Path, folder: &str, all: &mut Vec<String>) -> Result<()> {
    let shown = || format!("reading {folder} of the core pack");
    for entry in fs::read_dir(core.join(folder)).with_context(shown)? {
        let entry = entry.with_context(shown)?;
        let name = entry.file_name();
        let name = name.to_str().context("a name in the pack is not UTF-8")?;
        let name = format!("{folder}/{name}");
        if entry.file_type().with_context(shown)?.is_dir() {
            find(core, &name, all)?;
        } else if name.ends_with(".json") {
            all.push(name);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gun_is_known_by_its_name_and_nothing_else_is() {
        let core = Core::open().unwrap();
        for kind in placeholders::weapons() {
            let gun = placeholders::new_gun(placeholders::looks(kind).model.unwrap()).unwrap();
            assert_eq!(core.weapon(&named(&gun)), Some(gun.rules().unwrap()));
        }
        // Where on a rail something is comes back too.
        let gun = placeholders::new_gun("weapons/mk4").unwrap();
        let gun = gun.with("left", "items/shurfire_torch").in_slot("left", 9);
        assert_eq!(core.gun(&named(&gun)), Some(gun));
        // What is only swung is carried like them.
        let hammer = placeholders::new_gun("weapons/breakers_hammer").unwrap();
        let hammer = core.weapon(&named(&hammer)).unwrap();
        assert!(hammer.swing.is_some() && hammer.grams > 8000);
        for name in ["weapons/none", "items/helmet", "../../etc/passwd", ""] {
            let gun = backup_recording::Gun {
                name: name.into(),
                fitted: Vec::new(),
                slots: Vec::new(),
            };
            assert_eq!(core.weapon(&gun), None, "{name}");
        }
        assert_eq!(core.pack(), Core::open().unwrap().pack());
    }
}
