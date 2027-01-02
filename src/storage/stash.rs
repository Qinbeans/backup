//! The stash file: `~/.local/share/backup/stash2.json`.
//!
//! Up to 0.6.2 it was `stash.json`. Those games read whatever is in that, leave out what they do not
//! know, such as things in bags, and write it again without. So this is another file, which they do
//! not touch, and theirs is only read, by whoever has none of these yet.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, ensure};
use backup_sim::character::{Stat, Stats};
use backup_sim::explosives::GRENADES;
use backup_sim::health::{Health, Region};
use backup_sim::player::{KINDS, Loaded, Loading, Magazine, Weapon};
use backup_sim::stash::{
    Catalogue, Denied, Grid, Id, Item, Layers, Packed, Place, Recipe, Size, Slot, Stash, Unmade,
};
use serde::{Deserialize, Deserializer, Serialize};

use super::fitting::Gives;
use super::presets::{self, Preset};
use super::{file, fitting, scopes};
use crate::config::paths;
use crate::content::appearance::Appearance;
use crate::content::kit::{Gun, Kit};
use crate::content::looks::Looks;
use crate::content::outfit::Outfit;
use crate::content::pack::{self, MASK, Protection, SIDES};
use crate::content::placeholders::{self, Loads, MOST_ROWS, STASH_SIZE};
use crate::content::recipes;
use crate::trade;

/// What things were called in stashes saved before the guns had their names, and before there was a
/// DTT for each gun.
const RENAMED: [(&str, &str); 9] = [
    ("placeholder:shells", "placeholder:00_buck"),
    ("placeholder:pistol", "placeholder:g9"),
    ("placeholder:pistol_magazine", "placeholder:g9_magazine"),
    ("placeholder:shotgun", "placeholder:bernard"),
    ("placeholder:shotgun_s", "placeholder:add"),
    ("placeholder:smg", "placeholder:smg9"),
    ("placeholder:smg_magazine", "placeholder:smg9_magazine"),
    ("placeholder:dtt", "placeholder:dtt_ar15"),
    ("placeholder:mk7_dtt", "placeholder:dtt_mk7"),
];

pub(crate) fn present_name(kind: String) -> String {
    let renamed = RENAMED.iter().find(|(old, _)| *old == kind);
    renamed.map_or(kind, |(_, new)| (*new).into())
}

/// What a new player has, and whoever saved before there was money.
const FIRST_MONEY: u32 = 500;

/// Raised when old files need more than their fields to be understood. Since [`in_parts_since`], what
/// a gun comes with can be taken off, so that it is only missing if it is not in the file. Since
/// [`scopes::IN_TWO_PARTS`], a scope needs a mount, and since [`fitting::LIKE_REAL_ONES`] parts only
/// go where the real ones do. Since [`SECURED`], things can be in a secured container: an older game
/// has to refuse such a file, or it would take it for a broken one.
const VERSION: u32 = RAILED;
/// The first one in which lights and grips on a handguard with holes need a section of rail there.
const RAILED: u32 = SECURED + 1;
const SECURED: u32 = fitting::LIKE_REAL_ONES + 1;

pub const FILE: &str = "stash2.json";
/// What it was called up to 0.6.2.
const OLD_FILE: &str = "stash.json";

/// Whether this is from a later version, which may know of things that would be lost here.
fn is_newer(path: &Path) -> bool {
    #[derive(Deserialize)]
    struct Of {
        #[serde(default)]
        version: u32,
    }
    let of = file::look(path, Ok::<Of, _>).ok().flatten();
    of.is_some_and(|of| of.version > VERSION)
}

/// The first version in which what this gun comes with could be taken off.
fn in_parts_since(kind: &str) -> u32 {
    match kind {
        "placeholder:bernard" | "placeholder:add" => 2,
        _ => 1,
    }
}

#[derive(Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    version: u32,
    /// In the same file as the things, so that neither is ever lost without the other.
    #[serde(default = "first_money")]
    money: u32,
    /// The full ids of what was made at the workbench. In the same file as what it was made of, so
    /// that neither is ever there or gone without the other.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    made: BTreeSet<String>,
    /// How many rows of tiles there are at home. It follows from what was made, but things must
    /// keep their places even if the pack changes. Files from before anything could be made do not
    /// have it.
    #[serde(default = "first_rows")]
    rows: u8,
    /// Whether the free kit was given since the last raid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    was_helped: bool,
    /// What can be built again at the gunbench.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    presets: Vec<Preset>,
    things: Vec<Thing>,
}

fn first_rows() -> u8 {
    STASH_SIZE.high
}

fn first_money() -> u32 {
    FIRST_MONEY
}

#[derive(Serialize, Deserialize)]
struct Thing {
    kind: String,
    #[serde(flatten)]
    place: SavedPlace,
    /// The kinds that are on it, by the names of their places. Files from before anything
    /// could be fitted do not have it, and then it has on it what it comes with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fitted: Option<BTreeMap<String, String>>,
    /// How much it can still take if it is armour. Or how many rounds it is or holds, or are in the magazine in it if it is a gun. Files from
    /// before that was kept do not have it, and then it is all that it can: a gun had no
    /// magazine of its own, but was full.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    count: Option<u16>,
    /// The kinds of those rounds from the bottom up, if there are several, and always for a gun with a
    /// tube. Files from before that was kept do not have it, and then such a gun is full.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rounds: Option<Layers>,
    /// The kind of round that is ready to fire in a gun.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chamber: Option<String>,
    /// How much the armour that is on it can still take, by the names of the places. What is
    /// new is not in here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    left: BTreeMap<String, u16>,
    /// The slots of the rails that the parts are in, by the names of the places. Files from before there
    /// were any do not have them, and then each goes where it goes by itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    slots: BTreeMap<String, u8>,
    /// What is in it, if it is a bag or a vest that is not worn. Files from before that was kept do
    /// not have it, and then nothing is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    holds: Vec<Thing>,
    /// How the selector, the sight and the stock of a gun were left, if not as they are at
    /// first. Files from before stocks folded have two of them.
    #[serde(
        default,
        skip_serializing_if = "is_untouched",
        deserialize_with = "read_dials"
    )]
    dials: [u8; 3],
}

fn is_untouched(dials: &[u8; 3]) -> bool {
    *dials == [0; 3]
}

fn read_dials<'de, D: Deserializer<'de>>(from: D) -> Result<[u8; 3], D::Error> {
    let saved = Vec::<u8>::deserialize(from)?;
    Ok(std::array::from_fn(|i| saved.get(i).copied().unwrap_or(0)))
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "in", rename_all = "snake_case")]
enum SavedPlace {
    Stash {
        x: u8,
        y: u8,
        turned: bool,
    },
    Backpack {
        x: u8,
        y: u8,
        turned: bool,
    },
    Vest {
        x: u8,
        y: u8,
        turned: bool,
    },
    Container {
        x: u8,
        y: u8,
        turned: bool,
    },
    Worn {
        slot: usize,
    },
    /// In the bag that it is saved with.
    Bag {
        x: u8,
        y: u8,
        turned: bool,
    },
}

impl SavedPlace {
    /// None if it is saved with what it is on.
    fn of(place: Place) -> Option<Self> {
        Some(match place {
            Place::Tiles { grid, x, y, turned } => match grid {
                Grid::Stash => Self::Stash { x, y, turned },
                Grid::Backpack => Self::Backpack { x, y, turned },
                Grid::Vest => Self::Vest { x, y, turned },
                Grid::Container => Self::Container { x, y, turned },
                Grid::Inside(_) => Self::Bag { x, y, turned },
            },
            Place::Worn(slot) => Self::Worn {
                slot: Slot::ALL.iter().position(|s| *s == slot).unwrap_or(0),
            },
            Place::Fitted { .. } => return None,
        })
    }

    /// `bag` is what it is saved with, if anything.
    fn place(&self, bag: Option<Id>) -> Option<Place> {
        let tiles = |grid, x, y, turned| Some(Place::Tiles { grid, x, y, turned });
        match *self {
            Self::Stash { x, y, turned } => tiles(Grid::Stash, x, y, turned),
            Self::Backpack { x, y, turned } => tiles(Grid::Backpack, x, y, turned),
            Self::Vest { x, y, turned } => tiles(Grid::Vest, x, y, turned),
            Self::Container { x, y, turned } => tiles(Grid::Container, x, y, turned),
            Self::Bag { x, y, turned } => tiles(Grid::Inside(bag?), x, y, turned),
            Self::Worn { slot } => Slot::ALL.get(slot).copied().map(Place::Worn),
        }
    }
}

/// Magazines and loose rounds, as the rules know them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stock {
    pub magazines: Vec<Magazine>,
    pub shells: [u16; KINDS],
}

impl Default for Stock {
    fn default() -> Self {
        Self {
            magazines: Vec::new(),
            shells: [0; KINDS],
        }
    }
}

/// What a piece of armour is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    Region(Region),
    /// By its number in [`SIDES`].
    Plate(usize),
}

/// Where the stash is kept, and what is in it.
#[derive(Clone, Debug)]
pub struct Locker {
    pub stash: Stash,
    pub catalogue: Catalogue,
    /// What the player can spend. It stays at home.
    pub money: u32,
    /// The full ids of what was made at the workbench. That stays at home too.
    pub made: BTreeSet<String>,
    /// Whether the free kit was given since the last raid. There is only one for each, or it could be
    /// sold again and again.
    pub was_helped: bool,
    /// What can be built again at the gunbench. It is only kept here, and nobody else knows of it.
    pub presets: Vec<Preset>,
    /// How much charisma they have, which decides what traders sell them. Their character keeps it: here it
    /// is only as it was told last.
    pub charisma: u8,
    /// What has not been looked at yet, on a body that is searched.
    pub unknown: BTreeSet<Id>,
    path: Option<PathBuf>,
    /// Where the stash is kept that this was taken along from.
    home: Option<PathBuf>,
}

impl Locker {
    /// What was saved, or what everybody starts with. It only fails if the game's own files
    /// are broken, or if what was saved can neither be read nor put aside. For whoever `is_online`
    /// this is only what was seen last of what they have at the server, and it has a file of its own.
    pub fn open(is_online: bool) -> Result<Self> {
        match paths::whose(is_online) {
            Ok(folder) => Self::of(&folder),
            Err(error) => {
                file::failed(&error);
                Self::unsaved()
            }
        }
    }

    /// The one that is kept in a folder.
    pub fn of(folder: &Path) -> Result<Self> {
        Self::at(folder.join(FILE))
    }

    /// What is in a folder, to take it over elsewhere. None if there is nothing or it cannot be read.
    /// It stays as it is.
    pub fn kept(folder: &Path) -> Option<Self> {
        let mut locker = Self::unsaved().ok()?;
        let mut path = folder.join(FILE);
        if !path.try_exists().unwrap_or(true) {
            path = folder.join(OLD_FILE);
        }
        if is_newer(&path) {
            return None;
        }
        let kept = file::look(&path, |saved| understand(saved, &locker.catalogue)).unwrap_or_else(
            |error| {
                file::failed(&error);
                None
            },
        );
        let read = kept?;
        (locker.stash, locker.money, locker.made) = (read.stash, read.money, read.made);
        (locker.was_helped, locker.presets) = (read.was_helped, read.presets);
        Some(locker)
    }

    /// What everybody starts with, and it is kept nowhere.
    pub fn unsaved() -> Result<Self> {
        let catalogue = placeholders::catalogue()?;
        Ok(Self {
            stash: placeholders::first_stash(&catalogue)?,
            catalogue,
            money: FIRST_MONEY,
            made: BTreeSet::new(),
            was_helped: false,
            presets: Vec::new(),
            charisma: Stat::Charisma.first(),
            unknown: BTreeSet::new(),
            path: None,
            home: None,
        })
    }

    /// Only a pistol with a magazine in it, for tests that count what is there.
    #[cfg(test)]
    pub fn with_a_pistol() -> Result<Self> {
        let mut locker = Self::unsaved()?;
        // What is in the pockets before what they are on.
        for wanted in [
            "placeholder:g9_magazine",
            "placeholder:small_vest",
            "placeholder:tin",
        ] {
            let is_it =
                |p: &Packed| p.item.kind == wanted && !matches!(p.place, Place::Fitted { .. });
            let id = locker
                .stash
                .things()
                .find(|(_, p)| is_it(p))
                .map(|(id, _)| id);
            let id = id.with_context(|| format!("nobody starts with {wanted}"))?;
            let gone = locker.stash.throw_away(id, &locker.catalogue);
            gone.map_err(|why| anyhow!("{wanted} cannot be thrown away: {why:?}"))?;
        }
        Ok(locker)
    }

    /// Something of everything and all the charisma there is, and it is kept nowhere.
    pub fn with_everything() -> Result<Self> {
        let mut locker = Self::unsaved()?;
        locker.stash = placeholders::everything(&locker.catalogue)?;
        locker.charisma = Stats::MOST;
        Ok(locker)
    }

    /// Somebody with a gun, a helmet, a vest and a backpack on.
    #[cfg(test)]
    pub fn dressed() -> Self {
        let mut locker = Self::with_everything().unwrap();
        for (kind, slot) in [
            ("smg9", Slot::FirstWeapon),
            ("helmet", Slot::Helmet),
            ("vest", Slot::Vest),
            ("backpack", Slot::Backpack),
        ] {
            let (catalogue, on) = (&locker.catalogue, Place::Worn(slot));
            let item = catalogue.new_item(&format!("placeholder:{kind}"));
            locker.stash.add(item, on, catalogue).unwrap();
        }
        locker
    }

    /// The same with another file.
    pub fn at(path: PathBuf) -> Result<Self> {
        let mut locker = Self::unsaved()?;
        ensure!(
            !is_newer(&path),
            file::Advice(
                "What you own was saved by a newer version of the game. Please update this one"
            )
        );
        if let Some(folder) = path.parent().filter(|_| path.ends_with(FILE))
            && !path.try_exists().unwrap_or(true)
        {
            // What an older game has saved, if there is any. It stays as it is. Whoever began anew
            // because it cannot be read now would never see it again.
            file::text(&folder.join(OLD_FILE)).context(file::Unreadable("stash"))?;
            locker = Self::kept(folder).unwrap_or(locker);
            locker.path = Some(path);
            return Ok(locker);
        }
        let read = file::read(&path, |saved| understand(saved, &locker.catalogue));
        let read = read.context(file::Unreadable("stash"))?;
        if let Some(read) = read {
            (locker.stash, locker.money, locker.made) = (read.stash, read.money, read.made);
            (locker.was_helped, locker.presets) = (read.was_helped, read.presets);
        }
        locker.path = Some(path);
        Ok(locker)
    }

    /// What is on a thing: the names of the places, and the kinds there.
    pub fn fitted(&self, id: Id) -> BTreeMap<&str, &str> {
        let host = self
            .stash
            .get(id)
            .and_then(|p| self.catalogue.kind(&p.item));
        let mounts = host.map_or(&[][..], |kind| &kind.mounts);
        let fitted = self.stash.fitted(id).filter_map(|(at, _, packed)| {
            let mount = mounts.get(usize::from(at))?;
            Some((mount.name.as_str(), packed.item.kind.as_str()))
        });
        fitted.collect()
    }

    /// Which slots the parts on a gun's rails are in, by the names of their places.
    fn slots(&self, gun: Id) -> BTreeMap<String, u8> {
        let host = self.stash.get(gun);
        let host = host.and_then(|host| self.catalogue.kind(&host.item));
        let mounts = host.map_or(&[][..], |kind| &kind.mounts);
        let on = self.stash.fitted(gun).filter_map(|(at, id, part)| {
            let mount = mounts.get(usize::from(at))?;
            let slot = part.item.slot?;
            let is_seated = self.stash.is_seated(id, &self.catalogue);
            is_seated.then(|| (mount.name.clone(), slot))
        });
        on.collect()
    }

    /// A gun as the core pack knows it, if that is what it is, or something else that has
    /// been modelled.
    pub fn gun(&self, id: Id) -> Option<Gun> {
        let kind = &self.stash.get(id)?.item.kind;
        let folder = placeholders::looks(kind).model?;
        // Plates are inside, and nobody sees them.
        let is_gun = placeholders::is_gun(kind);
        let parts = self.fitted(id).into_iter().filter(|_| is_gun);
        let fitted = parts
            .filter(|(place, _)| *place != placeholders::MAGAZINE)
            .filter_map(|(place, kind)| Some((place.to_owned(), placeholders::looks(kind).model?)));
        Some(Gun {
            folder,
            fitted: fitted.collect(),
            slots: self.slots(id),
            flipped: self.stash.get(id)?.item.is_flipped(),
        })
    }

    /// What a gun does not have and cannot be fired without, such as "has no barrel or grip".
    pub fn lacks(&self, id: Id) -> Option<String> {
        let all: Vec<&str> = self.stash.lacks(id, &self.catalogue).collect();
        let (last, others) = all.split_last()?;
        Some(match others {
            [] => format!("has no {last}"),
            _ => format!("has no {} or {last}", others.join(", ")),
        })
    }

    /// The one that is worn there.
    pub fn worn(&self, slot: Slot) -> Option<Id> {
        let mut things = self.stash.things();
        things
            .find(|(_, packed)| packed.place == Place::Worn(slot))
            .map(|(id, _)| id)
    }

    /// What it is called. Of a magazine that says what is in it.
    pub fn called(item: &Item) -> String {
        let name = placeholders::looks(&item.kind).name;
        let Some(Loads::Magazine(..)) = placeholders::loads(&item.kind) else {
            return name.into();
        };
        let magazine = name.split(", ").next().unwrap_or(name);
        match (item.count, item.layers.is_empty()) {
            (0, _) => format!("{magazine}, empty"),
            (_, false) => format!("{magazine}, mixed"),
            _ => name.into(),
        }
    }

    /// What it is called, with how many rounds there are.
    pub fn named(&self, item: &Item) -> String {
        let name = placeholders::looks(&item.kind).name;
        if self.catalogue.has_tube(item) {
            return format!("{name} ({})", item.count);
        }
        match (self.catalogue.most(item), placeholders::loads(&item.kind)) {
            (Some(_), Some(Loads::Magazine(..))) if item.count == 0 => Self::called(item),
            (Some(most), Some(Loads::Magazine(..))) => {
                format!("{}: {} of {most}", Self::called(item), item.count)
            }
            (Some(_), _) => format!("{name}: {}", item.count),
            (None, _) => name.into(),
        }
    }

    /// The magazine that is in a gun, as the rules know it.
    pub fn magazine_in(&self, gun: Id) -> Result<Option<Magazine>> {
        match self.stash.magazine_in(gun, &self.catalogue) {
            Some((_, item)) => magazine(item),
            None => Ok(None),
        }
    }

    /// What is in the tube of a gun, as the rules know it, if it has one.
    pub fn tube_in(&self, gun: Id, weapon: &Weapon) -> Result<Option<Magazine>> {
        let item = self.stash.get(gun).map(|packed| &packed.item);
        // One without room beside its barrel takes single rounds as well: it has a tube for none.
        let takes_shells = matches!(weapon.loading, Loading::Shells { .. });
        let is_fed = |item: &&Item| takes_shells || self.catalogue.has_tube(item);
        let Some(item) = item.filter(is_fed) else {
            return Ok(None);
        };
        Ok(Some(weapon.magazine.filled(numbers(&item.layers)?)))
    }

    /// The round that is ready to fire in a gun.
    pub fn chamber_of(&self, gun: Id) -> Result<Option<u8>> {
        let item = self.stash.get(gun).map(|packed| &packed.item);
        let round = item.and_then(|item| item.chamber.as_deref());
        round.map(placeholders::round).transpose()
    }

    /// What is in a gun as it lies there.
    pub fn loaded(&self, gun: Id, weapon: &Weapon) -> Result<Loaded> {
        let inside = self.tube_in(gun, weapon)?.or(self.magazine_in(gun)?);
        let loaded = Loaded::left(weapon, inside, self.chamber_of(gun)?);
        let dials = self.stash.get(gun).map(|packed| packed.item.dials);
        Ok(loaded.set_to(dials.unwrap_or_default(), weapon))
    }

    /// How much a thing can still take, and could when it was new, with the plates in it. None
    /// if there is nothing of that kind to it.
    pub fn left(&self, id: Id) -> Option<(u16, u16)> {
        let own = self.stash.get(id).map(|packed| &packed.item);
        let on = self.stash.fitted(id).map(|(_, _, on)| &on.item);
        let all = own.into_iter().chain(on);
        let all = all.filter_map(|item| Some((item.count, self.catalogue.lasts(item)?)));
        all.reduce(|(left, new), (more, most)| (left + more, new + most))
    }

    /// What is worn that protects, and where it does.
    fn protects(&self) -> impl Iterator<Item = (Id, pack::Armour, Option<&str>)> {
        let worn = [
            (Slot::Helmet, None),
            (Slot::Vest, None),
            (Slot::Mask, Some(MASK)),
        ];
        let own = worn.map(|(slot, place)| Some((self.worn(slot)?, place)));
        own.into_iter()
            .flatten()
            .flat_map(move |(id, place)| {
                let host = self.stash.get(id);
                let mounts = host.and_then(|packed| self.catalogue.kind(&packed.item));
                let mounts = mounts.map_or(&[][..], |kind| &kind.mounts);
                let on = self.stash.fitted(id).filter_map(|(at, on, _)| {
                    let mount = mounts.get(usize::from(at))?;
                    Some((on, Some(mount.name.as_str())))
                });
                std::iter::once((id, place)).chain(on)
            })
            .filter_map(|(id, place)| {
                let armour = placeholders::armour(&self.stash.get(id)?.item.kind)?;
                Some((id, armour, place))
            })
    }

    fn protection(&self) -> Protection {
        let mut all = Protection::default();
        for (id, armour, place) in self.protects() {
            let left = self.stash.get(id).map_or(0, |packed| packed.item.count);
            all.add(armour, place, left);
        }
        all
    }

    /// The armour that is worn now, and what each protects.
    pub fn guards(&self) -> Vec<(Id, Guard)> {
        let guards = self.protects().filter_map(|(id, armour, place)| {
            let side = SIDES.iter().position(|side| Some(*side) == place);
            let region = || armour.limb.map(|region| Guard::Region(region.rules()));
            Some((id, side.map(Guard::Plate).or_else(region)?))
        });
        guards.collect()
    }

    /// These have been hit since, wherever they are now: this is what is left of them.
    pub fn wear_down(&mut self, guards: &[(Id, Guard)], health: &Health) {
        for (id, guard) in guards {
            let left = match *guard {
                Guard::Region(region) => health.armour[region as usize],
                Guard::Plate(side) => health.plates[side],
            };
            self.stash.set_left(*id, left.holds);
        }
    }

    /// What guns can be loaded with from the backpack and the pockets.
    pub fn stock(&self) -> Result<Stock> {
        let mut stock = Stock::default();
        for (id, Packed { item, place }) in self.stash.things() {
            if !place.is_at_hand() {
                continue;
            }
            match placeholders::loads(&item.kind) {
                Some(Loads::Magazine(..)) => {
                    let magazine = magazine(item)?.into_iter();
                    let magazine = magazine.map(|magazine| Magazine {
                        id: Some(id),
                        ..magazine
                    });
                    stock.magazines.extend(magazine);
                }
                Some(Loads::Rounds(round)) => {
                    let kind = usize::from(pack::number("ammo", round)?);
                    let shells = stock.shells.get_mut(kind);
                    let shells =
                        shells.with_context(|| format!("too many kinds before {round}"))?;
                    *shells = shells.saturating_add(item.count);
                }
                None => {}
            }
        }
        Ok(stock)
    }

    /// How many grenades of each kind are within reach.
    pub fn grenades(&self) -> [u8; GRENADES] {
        let near = self.stash.things().filter(|(_, p)| p.place.is_at_hand());
        placeholders::count_grenades(near.map(|(_, packed)| packed.item.kind.as_str()))
    }

    /// Whether there still is what they hold, if they are about to throw a grenade. It is one of those
    /// within reach until it leaves the hand, so none of them may go anywhere else before.
    pub fn has_in_hand(&self, held: Option<u8>) -> bool {
        held.is_none_or(|kind| self.grenades()[usize::from(kind) % GRENADES] > 0)
    }

    /// What comes along into a raid: the weapons and the armour that are worn. What they are
    /// loaded with is the [`Self::stock`].
    pub fn kit(&self) -> Kit {
        Kit {
            weapons: [Slot::FirstWeapon, Slot::SecondWeapon].map(|slot| self.gun(self.worn(slot)?)),
            armour: self.protection(),
            gloves: self
                .worn(Slot::Gloves)
                .and_then(|id| placeholders::looks(&self.stash.get(id)?.item.kind).model),
            goggles: self.outfit(Looks::default()).goggles,
            ..Kit::default()
        }
    }

    /// What somebody with these looks has on, and in the hands.
    pub fn outfit(&self, looks: Looks) -> Outfit {
        self.outfit_with(looks, |slot| self.worn(slot))
    }

    /// The same if these things were `worn`.
    fn outfit_with(&self, looks: Looks, worn: impl Fn(Slot) -> Option<Id>) -> Outfit {
        let folder = |id| placeholders::looks(&self.stash.get(id)?.item.kind).model;
        let gear = [Slot::Vest, Slot::Backpack];
        let gun = [Slot::FirstWeapon, Slot::SecondWeapon];
        Outfit {
            looks,
            helmet: worn(Slot::Helmet).and_then(folder),
            goggles: worn(Slot::Helmet).and_then(|helmet| {
                let mut on = self.stash.fitted(helmet);
                on.find_map(|(_, id, _)| folder(id).filter(|on| placeholders::night(on).is_some()))
            }),
            mask: worn(Slot::Mask).and_then(folder),
            gear: gear
                .into_iter()
                .filter_map(&worn)
                .flat_map(|id| {
                    // The sleeves and the skirt of a vest are seen too, and its plates are in it.
                    let on = self.stash.fitted(id).filter(|(_, _, on)| {
                        placeholders::armour(&on.item.kind).is_some_and(|on| on.limb.is_some())
                    });
                    std::iter::once(id).chain(on.map(|(_, id, _)| id))
                })
                .filter_map(folder)
                .collect(),
            gloves: worn(Slot::Gloves).and_then(folder),
            gun: gun.into_iter().find_map(|slot| self.gun(worn(slot)?)),
        }
    }

    /// What others see of them in a raid.
    pub fn appearance(&self, looks: Looks) -> Appearance {
        self.appearance_with(looks, |slot| self.worn(slot))
    }

    /// The same if these things were `worn`.
    pub fn appearance_with(&self, looks: Looks, worn: impl Fn(Slot) -> Option<Id>) -> Appearance {
        let guns = [Slot::FirstWeapon, Slot::SecondWeapon];
        let guns = guns.map(|slot| self.gun(worn(slot)?));
        Appearance::new(self.outfit_with(looks, worn), guns)
    }

    /// What goes along into a raid: what is worn, in the backpack and in pockets. The tiles that are
    /// the stash at home are `room` there, for whatever is found.
    pub fn taken_along(&self, room: Size) -> Result<Self> {
        let mut stash = Stash::new(room);
        add(&mut stash, &self.stash, Place::goes_along, &self.catalogue)?;
        Ok(Self {
            stash,
            catalogue: self.catalogue.clone(),
            money: 0,
            made: BTreeSet::new(),
            was_helped: false,
            presets: Vec::new(),
            charisma: Stat::Charisma.first(),
            unknown: BTreeSet::new(),
            path: None,
            home: self.path.clone(),
        })
    }

    /// A copy to try things with, that is kept nowhere: whatever is done with it, nothing is ever
    /// written, and nothing of it comes home.
    pub fn to_try(&self) -> Self {
        Self {
            path: None,
            home: None,
            ..self.clone()
        }
    }

    /// What is left of what was taken along by whoever does not come back: the secured container
    /// and what is in it.
    pub fn lost(&self) -> Self {
        let kept = self.stash.clone().take_kept();
        let room = self.stash.room(Grid::Stash, &self.catalogue);
        Self {
            stash: Stash::restored(room, kept, self.stash.next()),
            unknown: BTreeSet::new(),
            ..self.clone()
        }
    }

    /// What the player has with them weighs so much, in grams.
    pub fn grams(&self) -> u32 {
        self.stash.grams(&self.catalogue)
    }

    /// How many of each kind the player has with them.
    pub fn carried(&self) -> BTreeMap<String, usize> {
        let mut count = BTreeMap::new();
        for (_, packed) in self.stash.carried() {
            *count.entry(packed.item.kind.clone()).or_default() += 1;
        }
        count
    }

    /// Save this at home at once. The menu puts it into the stash as well, but the game may be
    /// closed before there is a menu.
    pub fn send_home(&self) -> Result<()> {
        match &self.home {
            Some(path) => Self::at(path.clone())?.bring_home(self),
            None => Ok(()),
        }
    }

    /// Come home with this in place of what was taken along.
    pub fn bring_home(&mut self, pack: &Self) -> Result<()> {
        let mut stash = Stash::new(self.stash.room(Grid::Stash, &self.catalogue));
        let stays = |place: Place| !place.goes_along();
        add(&mut stash, &self.stash, stays, &self.catalogue)?;
        add(&mut stash, &pack.stash, Place::goes_along, &self.catalogue)?;
        self.stash = stash;
        self.save();
        Ok(())
    }

    /// Have exactly this from now on, as somebody else has kept it meanwhile.
    pub fn take_over(&mut self, stash: Stash, money: u32, made: BTreeSet<String>) {
        (self.stash, self.money, self.made) = (stash, money, made);
        self.save();
    }

    /// A small file beside the one that this is kept in, if it is kept.
    pub fn beside(&self, name: &str) -> Option<PathBuf> {
        Some(self.path.as_ref()?.with_file_name(name))
    }

    /// Give the free kit to whoever has no gun that fires and cannot pay for one, so that there is
    /// always a next raid. Returns whether it was given now.
    pub fn help_out(&mut self) -> Result<bool> {
        let is_whole = |id| self.stash.lacks(id, &self.catalogue).next().is_none();
        let mut things = self.stash.things();
        let has_gun = things.any(|(id, p)| placeholders::is_gun(&p.item.kind) && is_whole(id));
        drop(things);
        let price = trade::cheapest_gun(self);
        let can_buy = price.is_some_and(|price| self.money >= price);
        if self.was_helped || has_gun || can_buy {
            return Ok(false);
        }
        placeholders::hand_out(&mut self.stash, &self.catalogue)?;
        self.was_helped = true;
        self.save();
        Ok(true)
    }

    /// A raid begins, and after it one may be helped again.
    pub fn set_out(&mut self) {
        if std::mem::take(&mut self.was_helped) {
            self.save();
        }
    }

    /// Buy a new thing for `asks` percent of its value, with what it comes with on it.
    /// Returns what it cost.
    pub fn buy(&mut self, kind: &str, asks: u16) -> Result<u32, Denied> {
        let with = placeholders::comes_with(kind).map_err(|_| Denied::Unknown)?;
        let parts: Vec<_> = with
            .iter()
            .map(|(name, part)| (name.as_str(), *part))
            .collect();
        let (money, catalogue) = (&mut self.money, &self.catalogue);
        let price = self.stash.buy(money, kind, &parts, asks, catalogue)?;
        self.save();
        Ok(price)
    }

    /// Sell these things that lie in the stash for `pays` percent of their value. Returns what was
    /// paid for all of them.
    pub fn sell(&mut self, ids: &[Id], pays: u16) -> Result<u32, Denied> {
        let (mut stash, mut money) = (self.stash.clone(), self.money);
        let mut sum = 0u32;
        for &id in ids {
            let price = stash.sell(&mut money, id, pays, &self.catalogue)?;
            sum = sum.saturating_add(price);
        }
        (self.stash, self.money) = (stash, money);
        self.save();
        Ok(sum)
    }

    /// Whether somebody with this crafting level can make something now, or why not.
    pub fn can_make(&self, recipe: &Recipe, level: u8) -> Result<(), Unmade> {
        self.stash.can_make(recipe, &self.made, level)
    }

    /// Make something out of what is at home. What it takes and what it gives are saved at once.
    pub fn make(&mut self, recipe: &Recipe, level: u8) -> Result<(), Unmade> {
        let (made, catalogue) = (&mut self.made, &self.catalogue);
        self.stash.make(recipe, made, level, catalogue)?;
        self.save();
        Ok(())
    }

    /// How many rows of tiles there are at home.
    pub fn rows(&self) -> u8 {
        self.stash.room(Grid::Stash, &self.catalogue).high
    }

    /// A thing as it is saved, with what is on it and in it. None for what is saved with another.
    fn written(&self, id: Id, packed: &Packed) -> Option<Thing> {
        let kind = self.catalogue.kind(&packed.item)?;
        let has_tube = self.catalogue.has_tube(&packed.item);
        let own = Some(&packed.item);
        let (count, rounds) = match self.stash.magazine_place(id, &self.catalogue) {
            Some(_) => {
                let magazine = self.stash.magazine_in(id, &self.catalogue);
                let magazine = magazine.map(|(_, item)| item);
                (Some(magazine.map_or(0, |item| item.count)), magazine)
            }
            None if kind.rounds.is_some() || kind.lasts.is_some() || has_tube => {
                (Some(packed.item.count), own)
            }
            None => (None, own),
        };
        let rounds = rounds.map(|item| item.layers.clone());
        let rounds = rounds.filter(|layers| has_tube || !layers.is_empty());
        let left = self.stash.fitted(id).filter_map(|(at, _, on)| {
            let is_used = self.catalogue.lasts(&on.item)? > on.item.count;
            let mount = kind.mounts.get(usize::from(at)).filter(|_| is_used)?;
            Some((mount.name.clone(), on.item.count))
        });
        let slots = self.stash.fitted(id).filter_map(|(at, _, on)| {
            let mount = kind.mounts.get(usize::from(at))?;
            Some((mount.name.clone(), on.item.slot?))
        });
        let fitted = self.fitted(id).into_iter();
        let fitted = fitted.map(|(place, kind)| (place.into(), kind.into()));
        Some(Thing {
            kind: packed.item.kind.clone(),
            place: SavedPlace::of(packed.place)?,
            fitted: (!kind.mounts.is_empty()).then(|| fitted.collect()),
            count,
            rounds,
            chamber: packed.item.chamber.clone(),
            left: left.collect(),
            slots: slots.collect(),
            holds: self.held_apart(id),
            dials: packed.item.dials,
        })
    }

    /// What is in a bag that is not worn. What is in one that is has a grid of its own.
    fn held_apart(&self, bag: Id) -> Vec<Thing> {
        let is_in = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Inside(bag));
        let held = self.stash.things().filter(|(_, p)| is_in(p.place));
        held.filter_map(|(id, packed)| self.written(id, packed))
            .collect()
    }

    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        let is_apart = |place| {
            !matches!(
                place,
                Place::Tiles {
                    grid: Grid::Inside(_),
                    ..
                }
            )
        };
        let things = self.stash.things().filter(|(_, p)| is_apart(p.place));
        let things = things.filter_map(|(id, packed)| self.written(id, packed));
        let things = things.collect();
        let saved = Saved {
            version: VERSION,
            money: self.money,
            made: self.made.clone(),
            rows: self.rows(),
            was_helped: self.was_helped,
            presets: self.presets.clone(),
            things,
        };
        if let Err(error) = file::write(path, &saved) {
            file::failed(&error);
        }
    }
}

/// A magazine as the rules know it, if that is what it is.
pub fn magazine(item: &Item) -> Result<Option<Magazine>> {
    let Some(Loads::Magazine(id, round)) = placeholders::loads(&item.kind) else {
        return Ok(None);
    };
    let magazine = Magazine {
        rounds: item.count.min(u8::MAX.into()) as u8,
        ..pack::Magazine::load(id)?.rules(round)?
    };
    Ok(Some(match item.layers.is_empty() {
        true => magazine,
        false => magazine.filled(numbers(&item.layers)?),
    }))
}

/// Rounds from the bottom up as the rules know them.
fn numbers(layers: &[(String, u16)]) -> Result<Vec<u8>> {
    let mut all = Vec::new();
    for (kind, many) in layers {
        all.extend(std::iter::repeat_n(
            placeholders::round(kind)?,
            usize::from(*many),
        ));
    }
    Ok(all)
}

/// What is in a gun with everything that is on it: these in its tube, if it has one, and this ready to
/// fire. A tube of which nothing is known is full.
pub(crate) fn fill_gun(
    stash: &mut Stash,
    gun: Id,
    rounds: Option<Layers>,
    chamber: Option<String>,
    catalogue: &Catalogue,
) {
    let Some(mut item) = stash.get(gun).map(|packed| packed.item.clone()) else {
        return;
    };
    if let Some(holds) = stash.tube(gun, catalogue) {
        let usual = catalogue.kind(&item).and_then(|kind| kind.fed_by.first());
        let full = || {
            usual
                .map(|usual| (usual.clone(), holds))
                .into_iter()
                .collect()
        };
        load(&mut item, rounds.unwrap_or_else(full), catalogue);
    }
    if let Some(loaded) = catalogue.chambered(&item, chamber) {
        item = loaded;
    }
    stash.set_loaded(gun, item);
}

/// Put rounds into a gun or a magazine that was read, as far as they go in there.
fn load(item: &mut Item, rounds: Layers, catalogue: &Catalogue) {
    let rounds = rounds.into_iter();
    let rounds = rounds.map(|(kind, many)| (present_name(kind), many));
    if let Some(loaded) = catalogue.filled(item, rounds.collect()) {
        *item = loaded;
    }
}

fn add(
    stash: &mut Stash,
    from: &Stash,
    there: impl Fn(Place) -> bool,
    catalogue: &Catalogue,
) -> Result<BTreeMap<Id, Id>> {
    let added = stash.add_from(from, there, catalogue);
    added.map_err(|why| anyhow!("things could not be moved: {why:?}"))
}

/// What is in a file.
struct Read {
    stash: Stash,
    money: u32,
    made: BTreeSet<String>,
    was_helped: bool,
    presets: Vec<Preset>,
}

/// Everything goes through the rules again, so a doctored file cannot pack more than fits.
fn understand(saved: Saved, catalogue: &Catalogue) -> Result<Read> {
    let Saved {
        version,
        mut money,
        made,
        rows,
        was_helped,
        presets,
        mut things,
    } = saved;
    // Worn things first: without the backpack there is no room in it.
    things.sort_by_key(|thing| !matches!(thing.place, SavedPlace::Worn { .. }));
    let mut stash = Stash::new(STASH_SIZE);
    stash.grow(rows.min(MOST_ROWS));
    // The pack may give more for it now.
    stash.grow(recipes::rows(&made));
    let (mut bare, mut inside) = (Vec::new(), Vec::new());
    let mut left_to_read: VecDeque<_> = things.into_iter().map(|thing| (None, thing)).collect();
    while let Some((bag, thing)) = left_to_read.pop_front() {
        let Thing {
            kind,
            place,
            fitted,
            count,
            rounds,
            chamber,
            left,
            slots,
            holds,
            dials,
        } = thing;
        let kind = present_name(kind);
        let place = place
            .place(bag)
            .ok_or_else(|| anyhow!("{kind} is worn nowhere"))?;
        let mut item = catalogue.new_item(&kind);
        // No more than fit, whatever the file says.
        item.count = count.map_or(item.count, |count| count.min(item.count));
        item.dials = dials;
        let is_magazine = catalogue.most(&item).is_some();
        if let Some(rounds) = rounds.clone().filter(|_| is_magazine) {
            load(&mut item, rounds, catalogue);
        }
        let id = stash
            .add(item, place, catalogue)
            .map_err(|why| anyhow!("{kind} cannot be at {place:?}: {why:?}"))?;
        left_to_read.extend(holds.into_iter().map(|held| (Some(id), held)));
        inside.push((id, rounds.clone(), chamber));
        let fitted = match fitted {
            Some(mut fitted) => {
                let usual = placeholders::usual_magazine(&kind).filter(|_| count.is_none());
                if let Some(usual) = usual {
                    let place = placeholders::MAGAZINE.to_owned();
                    fitted.entry(place).or_insert_with(|| usual.into());
                }
                if version < in_parts_since(&kind) {
                    let own = placeholders::comes_with(&kind)?.into_iter();
                    for (place, part) in own.filter(|(_, part)| placeholders::is_own_part(part)) {
                        fitted.entry(place).or_insert_with(|| part.into());
                    }
                }
                if version < scopes::IN_TWO_PARTS {
                    scopes::put_on_a_mount(&mut fitted);
                }
                fitted
            }
            None => {
                let new = placeholders::comes_with(&kind)?.into_iter();
                new.map(|(name, kind)| (name, kind.into())).collect()
            }
        };
        let mut parts = Vec::new();
        for (name, on) in fitted {
            let mut item = catalogue.new_item(&present_name(on));
            ensure!(catalogue.kind(&item).is_some(), "there is no {}", item.kind);
            if name == placeholders::MAGAZINE {
                item.count = count.map_or(item.count, |count| count.min(item.count));
                if let Some(rounds) = rounds.clone() {
                    load(&mut item, rounds, catalogue);
                }
            }
            if let Some(left) = left.get(&name) {
                item.count = item.count.min(*left);
            }
            parts.push((name, item));
        }
        bare.push((id, parts, slots));
    }
    // Once everything lies there, so that nothing gets longer where something else was.
    let gives = if version < fitting::LIKE_REAL_ONES {
        Gives::All
    } else if version < RAILED {
        Gives::Rails
    } else {
        Gives::Nothing
    };
    let mut off = Vec::new();
    for (id, parts, slots) in bare {
        off.extend(fitting::take_over(&mut stash, id, parts, gives, catalogue)?);
        // A slot that is not there any more is no reason to lose anything.
        let is_on = |name: &str| {
            let kind = stash.get(id).and_then(|gun| catalogue.kind(&gun.item));
            let at = kind.and_then(|kind| kind.mounts.iter().position(|mount| mount.name == name));
            stash
                .fitted(id)
                .any(|(there, ..)| Some(usize::from(there)) == at)
        };
        let slots = slots.iter().map(|(name, slot)| (name.as_str(), *slot));
        let slots: Vec<_> = slots.filter(|(name, _)| is_on(name)).collect();
        let _ = stash.seat_at(id, slots, catalogue);
    }
    // Now that it is known how many go into each tube.
    for (id, rounds, chamber) in inside {
        fill_gun(&mut stash, id, rounds, chamber.map(present_name), catalogue);
    }
    money = money.saturating_add(fitting::lay_down(&mut stash, off, catalogue));
    if version < scopes::IN_TWO_PARTS {
        money = money.saturating_add(scopes::add_mounts(&mut stash, catalogue));
    }
    Ok(Read {
        stash,
        money,
        made,
        was_helped,
        presets: presets::read(presets),
    })
}

#[cfg(test)]
pub(super) mod tests {
    use std::fs;

    use backup_sim::player::Mixed;

    use super::*;
    use crate::storage::file::tests::Kept;

    /// Without the numbers of things, which are given anew each time.
    fn places(locker: &Locker) -> Vec<(String, String)> {
        let place = |place| match place {
            Place::Fitted { to, at } => {
                format!("on {} at {at}", locker.stash.get(to).unwrap().item.kind)
            }
            place => format!("{place:?}"),
        };
        let things = locker.stash.things();
        let mut all: Vec<_> = things
            .map(|(_, p)| (p.item.kind.clone(), place(p.place)))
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
        let locker = Locker::at(path.clone()).unwrap();
        assert!(!path.with_extension("json.broken").exists());
        let expected = Kit {
            weapons: [
                Some(Gun::new("weapons/smg9").with("sight", "items/smg9_irons")),
                Some(Gun::new("weapons/g9")),
            ],
            ..Kit::default()
        };
        let stock = locker.stock().unwrap();
        // From before what is in them was kept, and so they are full.
        let rounds = stock.magazines.iter().map(|magazine| magazine.rounds);
        assert!(rounds.eq([30, 15, 15]));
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
        assert_eq!(places(&Locker::at(path.clone()).unwrap()), all);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn everybody_starts_with_a_pistol_a_second_magazine_and_a_vest() {
        let locker = Locker::unsaved().unwrap();
        assert_eq!(
            locker.stash.things().count(),
            8,
            "the pistol with its parts and magazine, and three more"
        );
        let kit = Kit {
            weapons: [Some(Gun::new("weapons/g9")), None],
            ..Kit::default()
        };
        assert_eq!(locker.kit(), kit);
    }

    #[test]
    fn places_survive_a_restart() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::with_everything().unwrap();
        locker.path = Some(path.clone());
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
        assert_eq!(places(&Locker::at(path.clone()).unwrap()), places(&locker));

        let doctored = r#"{"things": [
            {"kind": "placeholder:helmet", "in": "stash", "x": 0, "y": 0, "turned": false},
            {"kind": "placeholder:helmet", "in": "stash", "x": 1, "y": 1, "turned": false}]}"#;
        fs::write(&path, doctored).unwrap();
        assert_eq!(
            places(&Locker::at(path.clone()).unwrap()),
            places(&Locker::unsaved().unwrap())
        );
        assert!(path.with_extension("json.broken").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_found_comes_home_and_what_is_left_there_does_not() {
        let mut locker = Locker::with_everything().unwrap();
        let find = |locker: &Locker, kind: &str| {
            let mut things = locker.stash.things();
            let kind = format!("placeholder:{kind}");
            things.find(|(_, p)| p.item.kind == kind).map(|(id, _)| id)
        };
        let catalogue = locker.catalogue.clone();
        let tiles = |grid, x, y| Place::Tiles {
            grid,
            x,
            y,
            turned: false,
        };
        for (kind, place) in [
            ("smg9", Place::Worn(Slot::FirstWeapon)),
            ("backpack", Place::Worn(Slot::Backpack)),
            ("medkit", tiles(Grid::Backpack, 0, 0)),
        ] {
            let id = find(&locker, kind).unwrap();
            locker.stash.put(id, place, &catalogue).unwrap();
        }
        let before = locker.stash.things().count();
        let mut pack = locker.taken_along(Size::new(5, 4)).unwrap();
        let count = pack.stash.things().count();
        assert_eq!(count, 10, "the gun with its parts and magazine too");
        assert_eq!(pack.kit(), locker.kit());

        let vest = catalogue.new_item("placeholder:vest");
        let vest = pack.stash.add(vest, tiles(Grid::Stash, 0, 0), &catalogue);
        let on = Place::Worn(Slot::Vest);
        pack.stash.put(vest.unwrap(), on, &catalogue).unwrap();
        let medkit = find(&pack, "medkit").unwrap();
        let there = tiles(Grid::Stash, 0, 0);
        pack.stash.put(medkit, there, &catalogue).unwrap();
        locker.bring_home(&pack).unwrap();
        let after = locker.stash.things().count();
        assert_eq!(after, before, "one more and one less");
        assert!(find(&locker, "medkit").is_none());
        assert_eq!(
            locker.kit().armour.armour[backup_sim::health::Limb::Torso as usize].holds,
            120
        );
        assert_eq!(locker.kit().weapons, pack.kit().weapons);
    }

    #[test]
    fn whoever_dies_loses_what_they_had_with_them_and_keeps_the_rest() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::at(path.clone()).unwrap();
        locker.money = 300;
        assert!(locker.buy("placeholder:bandage", 100).is_ok());
        let money = locker.money;
        let mut pack = locker.taken_along(STASH_SIZE).unwrap();
        // What was found is lost too.
        let found = pack.catalogue.new_item("placeholder:medkit");
        let place = Place::Worn(Slot::Backpack);
        let bag = pack.catalogue.new_item("placeholder:sling_bag");
        pack.stash.add(bag, place, &pack.catalogue).unwrap();
        let id = pack.stash.add(found, tiles_at(0, 0), &pack.catalogue);
        pack.stash.stow(id.unwrap(), &pack.catalogue).unwrap();
        // But not what is secured.
        let secured = pack.catalogue.new_item("placeholder:wiring");
        let added = (pack.stash).add_anywhere(&secured, Grid::Container, &pack.catalogue);
        added.unwrap();

        pack.lost().send_home().unwrap();
        locker.bring_home(&pack.lost()).unwrap();
        for home in [&locker, &Locker::at(path).unwrap()] {
            let mut kinds: Vec<_> = home
                .stash
                .things()
                .map(|(_, p)| p.item.kind.clone())
                .collect();
            // Where they lie says nothing about which came first.
            kinds.sort_unstable();
            let kept = [
                "placeholder:bandage",
                "placeholder:tin",
                "placeholder:wiring",
            ];
            assert_eq!(kinds, kept);
            assert_eq!(home.money, money);
        }
        fs::remove_dir_all(folder).unwrap();
    }

    fn tiles_at(x: u8, y: u8) -> Place {
        Place::Tiles {
            grid: Grid::Stash,
            x,
            y,
            turned: false,
        }
    }

    #[test]
    fn whoever_has_nothing_left_gets_a_pistol_and_two_magazines() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::at(path.clone()).unwrap();
        let beginner = places(&locker);
        let along = |locker: &Locker| {
            let kit = locker.kit();
            let gun = kit.weapons.iter().flatten().count();
            (
                gun,
                locker
                    .taken_along(STASH_SIZE)
                    .unwrap()
                    .stock()
                    .unwrap()
                    .magazines
                    .len(),
            )
        };
        assert_eq!(along(&locker), (1, 1), "loaded, and one more in a pocket");
        assert!(!locker.help_out().unwrap(), "there is a gun");

        // Rich enough to buy one, or not.
        let price = trade::cheapest_gun(&locker).unwrap();
        locker.stash = Stash::new(STASH_SIZE);
        locker.money = price;
        assert!(!locker.help_out().unwrap());
        locker.money = price - 1;
        assert!(locker.help_out().unwrap());
        assert_eq!(places(&locker), beginner);

        // Not twice for the same raid, also not after starting the game again.
        locker.stash = Stash::new(STASH_SIZE);
        locker.save();
        let mut again = Locker::at(path).unwrap();
        assert!(!again.help_out().unwrap());
        again.set_out();
        assert!(again.help_out().unwrap());

        // One's own vest stays, and a gun that is taken apart does not count.
        let mut poor = Locker::unsaved().unwrap();
        poor.money = 0;
        let gun = poor.worn(Slot::FirstWeapon).unwrap();
        let slide = poor.stash.fitted(gun).map(|(_, on, _)| on).next().unwrap();
        poor.stash.throw_away(slide, &poor.catalogue).unwrap();
        assert!(poor.lacks(gun).is_some());
        assert!(poor.help_out().unwrap());
        let vests = poor.stash.things();
        let vests = vests.filter(|(_, p)| p.item.kind == "placeholder:small_vest");
        assert_eq!(vests.count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn money_is_saved_with_the_things_and_old_saves_get_some() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, r#"{"things": []}"#).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        assert_eq!(locker.money, FIRST_MONEY);
        assert_eq!(Locker::unsaved().unwrap().money, 500);

        // To the last credit, and back.
        locker.money = 498;
        assert_eq!(locker.buy("placeholder:g9", 100), Ok(498));
        let again = Locker::at(path.clone()).unwrap();
        let count = again.stash.things().count();
        assert_eq!((again.money, count), (0, 5), "whole and loaded");
        let refused = locker.buy("placeholder:bandage", 100);
        assert_eq!(refused, Err(Denied::NotEnough));
        let (id, _) = locker.stash.things().next().unwrap();
        assert_eq!(locker.sell(&[id], 40), Ok(199));
        let again = Locker::at(path.clone()).unwrap();
        assert_eq!((again.money, again.stash.things().count()), (199, 0));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_bought_is_as_it_comes() {
        let mut locker = Locker::unsaved().unwrap();
        locker.money = u32::MAX;
        for (kind, _) in placeholders::tagged().unwrap() {
            locker.stash = Stash::new(placeholders::STASH_SIZE);
            locker.buy(kind, 100).unwrap();
            let (id, packed) = locker.stash.things().next().unwrap();
            assert_eq!(packed.item, locker.catalogue.new_item(kind));
            let on = locker
                .stash
                .fitted(id)
                .map(|(_, _, p)| p.item.kind.as_str());
            let comes_with = placeholders::comes_with(kind).unwrap();
            assert!(on.eq(comes_with.values().copied()), "{kind}");
        }
    }

    /// A folder of its own for a test, and the stash file in it.
    pub fn new_file() -> (PathBuf, PathBuf) {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("stash.json");
        (folder, path)
    }

    /// Lay out what a recipe needs.
    fn lay_out(locker: &mut Locker, recipe: &Recipe) {
        for (kind, count) in &recipe.needs {
            for _ in 0..*count {
                let item = locker.catalogue.new_item(kind);
                let (stash, all) = (&mut locker.stash, &locker.catalogue);
                stash.add_anywhere(&item, Grid::Stash, all).unwrap();
            }
        }
    }

    #[test]
    fn a_larger_stash_is_saved_with_what_it_took() {
        let (folder, path) = new_file();
        let mut locker = Locker::unsaved().unwrap();
        locker.path = Some(path.clone());
        let bandage = locker.catalogue.new_item("placeholder:bandage");
        let corner = |y| Place::Tiles {
            grid: Grid::Stash,
            x: 9,
            y,
            turned: false,
        };
        let first = corner(12);
        let all = locker.catalogue.clone();
        locker.stash.add(bandage.clone(), first, &all).unwrap();
        for entry in recipes::all() {
            let recipe = &entry.recipe;
            let missing = locker.make(recipe, 10);
            assert_eq!(missing, Err(Unmade::Missing), "{}", entry.name);
            let before = places(&locker);
            lay_out(&mut locker, recipe);
            assert_eq!(locker.make(recipe, recipe.level - 1), Err(Unmade::TooHard));
            assert_eq!(locker.make(recipe, recipe.level), Ok(()));
            // Whoever is thrown out now finds it all as it is.
            let again = Locker::at(path.clone()).unwrap();
            assert_eq!(places(&again), before, "only what it took is gone");
            assert_eq!(places(&again), places(&locker));
            assert_eq!((again.rows(), &again.made), (locker.rows(), &locker.made));
            locker = again;
        }
        assert_eq!((locker.rows(), locker.made.len()), (31, 7));

        // Down there things are kept too, also by whoever comes home from a raid.
        let last = corner(30);
        locker.stash.add(bandage.clone(), last, &all).unwrap();
        assert!(locker.stash.add(bandage, corner(31), &all).is_err());
        let pack = locker.taken_along(Size::new(5, 4)).unwrap();
        assert!(pack.made.is_empty());
        locker.bring_home(&pack).unwrap();
        let again = Locker::at(path).unwrap();
        for place in [first, last] {
            let mut things = again.stash.things();
            assert!(things.any(|(_, packed)| packed.place == place), "{place:?}");
        }
        assert_eq!((again.rows(), again.made.len()), (31, 7));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_bought_goes_on_the_new_tiles_too() {
        let mut locker = Locker::unsaved().unwrap();
        locker.money = 1_000_000;
        let medkit = "placeholder:medkit";
        let fill = |locker: &mut Locker| {
            while locker.buy(medkit, 100).is_ok() {}
            let mut last = None;
            for (id, packed) in locker.stash.things() {
                if let Place::Tiles {
                    grid: Grid::Stash,
                    y,
                    ..
                } = packed.place
                {
                    last = last.max(Some((y, id)));
                }
            }
            last.unwrap()
        };
        // A medkit is two tiles high, so one row can be left.
        assert!(fill(&mut locker).0 < 13);
        for entry in recipes::all() {
            locker
                .stash
                .grow(recipes::rows(&[entry.recipe.id.clone()].into()));
            let (y, id) = fill(&mut locker);
            assert!(y + 3 >= locker.rows(), "{y} of {}", locker.rows());
            assert!(locker.sell(&[id], 50).is_ok());
        }
    }

    #[test]
    fn the_range_stays_open_once_it_is_built() {
        let (folder, path) = new_file();
        let mut locker = Locker::unsaved().unwrap();
        locker.path = Some(path.clone());
        locker.save();
        let mut locker = Locker::at(path.clone()).unwrap();
        assert!(!recipes::has_range(&locker.made), "closed in an old save");
        let range = recipes::all().iter();
        let mut range = range.filter(|one| recipes::has_range(&[one.recipe.id.clone()].into()));
        let recipe = &range.next().unwrap().recipe;
        assert!(range.next().is_none());
        let before = places(&locker);
        // For two of them, so that a second one would not fail for want of materials.
        lay_out(&mut locker, recipe);
        lay_out(&mut locker, recipe);
        let with_both = locker.stash.things().count();
        assert_eq!(locker.make(recipe, recipe.level), Ok(()));
        let mut again = Locker::at(path).unwrap();
        assert!(recipes::has_range(&again.made));
        let left = places(&again);
        assert!(left.len() > before.len() && left.len() < with_both);
        assert_eq!(again.make(recipe, 10), Err(Unmade::Done));
        assert_eq!(places(&again), left, "it is not taken twice");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_copy_to_try_things_with_is_never_written() {
        let (folder, path) = new_file();
        let mut locker = Locker::unsaved().unwrap();
        locker.path = Some(path.clone());
        locker.save();
        let before = fs::read(&path).unwrap();
        let mut copy = Locker::at(path.clone()).unwrap().to_try();
        let ids: Vec<Id> = copy.stash.things().map(|(id, _)| id).collect();
        for id in ids {
            let _ = copy.stash.use_up(id, &copy.catalogue);
        }
        copy.money = 0;
        copy.save();
        copy.set_out();
        copy.help_out().unwrap();
        copy.send_home().unwrap();
        copy.bring_home(&copy.clone()).unwrap();
        assert_eq!(copy.beside("away.json"), None);
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    /// Before the file has its name there is only the old one: with all that was needed, and
    /// without what is made of it.
    #[test]
    fn a_crash_while_something_is_made_takes_nothing() {
        let (folder, path) = new_file();
        let mut locker = Locker::unsaved().unwrap();
        locker.path = Some(path.clone());
        let recipe = &recipes::all()[0].recipe;
        lay_out(&mut locker, recipe);
        locker.save();
        let before = places(&locker);
        // What is written halfway, and then the end of it.
        fs::write(path.with_extension("json.new"), "{\"made\": [\"core:ex").unwrap();
        let again = Locker::at(path.clone()).unwrap();
        assert_eq!((places(&again), again.rows()), (before.clone(), 13));
        // The same if the disk is full: a folder in its place cannot be written to.
        fs::remove_file(path.with_extension("json.new")).unwrap();
        fs::create_dir(path.with_extension("json.new")).unwrap();
        locker.make(recipe, 10).unwrap();
        let again = Locker::at(path.clone()).unwrap();
        assert_eq!((places(&again), again.rows()), (before, 13));
        assert!(again.made.is_empty());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn nobody_begins_anew_while_the_stash_of_an_older_game_cannot_be_read() {
        let kept = Kept::new(OLD_FILE, r#"{"money": 77, "things": []}"#);
        let folder = kept.path().parent().unwrap().to_owned();
        let held = kept.make_unreadable();
        assert!(Locker::of(&folder).unwrap_err().is::<file::Unreadable>());
        assert!(!folder.join(FILE).exists());
        drop(held);
        assert_eq!(Locker::of(&folder).unwrap().money, 77);
        assert!(kept.is_untouched());
    }

    #[test]
    fn old_saves_have_the_first_size_and_no_save_is_too_large_or_too_small() {
        let (folder, path) = new_file();
        let at = |y: u8, more: &str| {
            let thing = r#"{"kind": "placeholder:bandage", "in": "stash", "x": 9, "turned": false"#;
            fs::write(
                &path,
                format!(r#"{{"version": 2, "money": 5, {more} "things": [{thing}, "y": {y}}}]}}"#),
            )
            .unwrap();
            let _ = fs::remove_file(path.with_extension("json.broken"));
            let locker = Locker::at(path.clone()).unwrap();
            let is_whole = !path.with_extension("json.broken").exists();
            (is_whole, locker.rows(), locker.money)
        };
        assert_eq!(at(12, ""), (true, 13, 5));
        assert_eq!(at(13, ""), (false, 13, 500), "there was no such place");
        // What was made is worth as much as the pack says now, and never less than it was.
        let shelf = r#""made": ["core:extra_shelf"],"#;
        assert_eq!(at(15, shelf), (true, 16, 5));
        assert_eq!(at(17, &format!(r#"{shelf} "rows": 18,"#)), (true, 18, 5));
        let gone = r#""made": ["core:what_a_pack_had_once"], "rows": 20,"#;
        assert_eq!(at(19, gone), (true, 20, 5));
        assert_eq!(at(12, r#""rows": 1,"#), (true, 13, 5));
        assert_eq!(at(12, r#""rows": 255,"#), (true, MOST_ROWS, 5));
        fs::remove_dir_all(folder).unwrap();
    }

    /// Parts have numbers in the order that they came, and what is on a gun may only suit it with
    /// the barrel that was bought last.
    #[test]
    fn a_gun_goes_along_and_comes_home_whatever_order_its_parts_came_in() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let short = ["stanag_magazine_300_blk_subsonic", "dna_300_barrel"];
        for (gun, [magazine, barrel]) in [
            ("canis", short),
            ("hyna", short),
            ("mk7", ["mk7_magazine_7_62", "mk7_7_62_barrel"]),
            ("huntx", ["huntx_magazine_6_8_spicy", "huntx_6_8_pipe"]),
        ] {
            let mut locker = Locker::unsaved().unwrap();
            locker.path = Some(folder.join("stash.json"));
            locker.stash = Stash::new(placeholders::STASH_SIZE);
            let catalogue = locker.catalogue.clone();
            let mut add = |kind: &str| {
                let item = catalogue.new_item(&format!("placeholder:{kind}"));
                let added = locker.stash.add_anywhere(&item, Grid::Stash, &catalogue);
                added.unwrap()
            };
            let magazine = add(magazine);
            let parts = ["sandbag_can", "jaymack_brake_30", gun, barrel];
            let [can, brake, id, barrel] = parts.map(add);
            for on in [barrel, brake, can, magazine] {
                locker.stash.fit(on, id, &catalogue).unwrap();
            }
            let worn = Place::Worn(Slot::FirstWeapon);
            locker.stash.put(id, worn, &catalogue).unwrap();

            let before = places(&locker);
            let pack = locker.taken_along(Size::new(5, 4)).unwrap();
            assert_eq!(places(&pack), before, "along");
            locker.bring_home(&pack).unwrap();
            assert_eq!(places(&locker), before, "home");
            let again = Locker::at(folder.join("stash.json")).unwrap();
            assert_eq!(places(&again), before, "saved");
        }
        fs::remove_dir_all(folder).unwrap();
    }

    /// The window may be closed while one still reads that one has escaped.
    #[test]
    fn what_came_out_is_safe_before_the_menu_is_back() {
        let folder = std::env::temp_dir().join(format!("backup-home-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::at(path.clone()).unwrap();
        locker.money = 77;
        locker.save();
        let mut pack = locker.taken_along(Size::new(5, 4)).unwrap();
        let bag = pack.catalogue.new_item("placeholder:backpack");
        let back = Place::Worn(Slot::Backpack);
        pack.stash.add(bag, back, &pack.catalogue).unwrap();
        pack.send_home().unwrap();

        let has = |locker: &Locker| (locker.worn(Slot::Backpack).is_some(), locker.money);
        assert_eq!(has(&Locker::at(path.clone()).unwrap()), (true, 77));
        // The menu does the same again, and nothing is there twice.
        locker.bring_home(&pack).unwrap();
        let count = |locker: &Locker| locker.stash.things().count();
        assert_eq!(count(&Locker::at(path).unwrap()), count(&locker));
        fs::remove_dir_all(folder).unwrap();
    }

    /// With so much money in it, and a backpack that was found to bring home.
    fn away_from(money: u32) -> (Kept, Locker, Locker) {
        let kept = Kept::new(
            "stash.json",
            &format!(r#"{{"money": {money}, "things": []}}"#),
        );
        let locker = Locker::at(kept.path()).unwrap();
        let mut pack = locker.taken_along(Size::new(5, 4)).unwrap();
        let bag = pack.catalogue.new_item("placeholder:backpack");
        let back = Place::Worn(Slot::Backpack);
        pack.stash.add(bag, back, &pack.catalogue).unwrap();
        (kept, locker, pack)
    }

    #[test]
    fn a_stash_that_cannot_be_read_is_not_a_new_one() {
        let (kept, ..) = away_from(77);
        let held = kept.make_unreadable();
        let error = Locker::at(kept.path()).unwrap_err();
        assert!(error.is::<file::Unreadable>());
        assert!(error.to_string().starts_with("Your stash cannot be read. "));
        drop(held);
        assert!(kept.is_untouched());
        assert_eq!(Locker::at(kept.path()).unwrap().money, 77);
    }

    #[cfg(windows)]
    #[test]
    fn a_broken_stash_that_cannot_be_put_aside_is_not_replaced() {
        // Such as one that a newer version has written.
        let text = r#"{"money": 77, "things": [{"kind": "of_later", "in": "elsewhere"}]}"#;
        let kept = Kept::new("stash.json", text);
        let held = kept.hold(1);
        let error = Locker::at(kept.path()).unwrap_err();
        assert!(error.is::<file::Unreadable>());
        drop(held);
        assert!(kept.is_untouched());
        assert_eq!(Locker::at(kept.path()).unwrap().money, FIRST_MONEY);
        assert!(kept.is_set_aside());
    }

    #[test]
    fn what_came_out_is_not_lost_if_the_stash_cannot_be_read_then() {
        let (kept, mut locker, pack) = away_from(77);
        let held = kept.make_unreadable();
        assert!(pack.send_home().is_err());
        drop(held);
        assert!(kept.is_untouched());
        // The menu has all of it, and saves it.
        locker.bring_home(&pack).unwrap();
        let again = Locker::at(kept.path()).unwrap();
        assert!(again.worn(Slot::Backpack).is_some());
        assert_eq!(again.money, 77);
    }

    #[test]
    fn money_stays_at_home() {
        let mut locker = Locker::unsaved().unwrap();
        locker.money = 77;
        let pack = locker.taken_along(Size::new(5, 4)).unwrap();
        locker.bring_home(&pack).unwrap();
        assert_eq!((locker.money, pack.money), (77, 0));
    }

    #[test]
    fn what_is_left_in_a_magazine_is_saved() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::with_everything().unwrap();
        locker.path = Some(path.clone());
        let kind = "placeholder:g9_magazine_subsonic";
        let find = |locker: &Locker| {
            let (id, packed) = locker
                .stash
                .things()
                .find(|(_, p)| p.item.kind == kind)
                .unwrap();
            (id, locker.named(&packed.item))
        };
        let (id, name) = find(&locker);
        assert_eq!(name, "G9 magazine, subsonic: 15 of 15");
        for (left, name) in [
            (7, "G9 magazine, subsonic: 7 of 15"),
            (0, "G9 magazine, empty"),
        ] {
            locker.stash.set_rounds(id, kind, left);
            locker.save();
            let again = Locker::at(path.clone()).unwrap();
            assert_eq!(find(&again).1, name);
        }
        // A doctored file does not get more into it.
        let saved = fs::read_to_string(&path).unwrap();
        fs::write(&path, saved.replace("\"count\": 15", "\"count\": 900")).unwrap();
        let again = Locker::at(path.clone()).unwrap();
        let most = |p: &Packed| {
            let rounds = again.catalogue.most(&p.item);
            let shells = again.catalogue.kind(&p.item).map_or(0, |kind| kind.shells);
            let most = rounds.or(again.catalogue.lasts(&p.item));
            most.unwrap_or(shells)
        };
        assert!(again.stash.things().all(|(_, p)| p.item.count <= most(p)));
        fs::remove_dir_all(folder).unwrap();
    }

    /// A stash as 0.6 wrote it. The magazines are what they were, and a gun with a tube is full, as it
    /// always was at the beginning of a raid.
    #[test]
    fn what_was_loaded_before_rounds_were_mixed_is_as_it_was() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let old = r#"{"version": 1, "money": 5, "things": [
            {"kind": "placeholder:g9", "in": "worn", "slot": 0, "count": 11,
             "fitted": {"magazine": "placeholder:g9_magazine"}},
            {"kind": "placeholder:bernard", "in": "worn", "slot": 1, "fitted": {}},
            {"kind": "placeholder:g9_magazine_subsonic", "in": "stash", "x": 0, "y": 0,
             "turned": false, "count": 7},
            {"kind": "placeholder:9mm", "in": "stash", "x": 3, "y": 0, "turned": false,
             "count": 20}]}"#;
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, old).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        let of = |locker: &Locker, kind: &str| {
            let mut things = locker.stash.things();
            let found = things.find(|(_, p)| p.item.kind == kind);
            found.map(|(id, packed)| (id, packed.item.clone())).unwrap()
        };
        let (magazine, item) = of(&locker, "placeholder:g9_magazine_subsonic");
        assert_eq!((item.count, item.layers.len()), (7, 0));
        let gun = locker.worn(Slot::FirstWeapon).unwrap();
        let inside = locker.magazine_in(gun).unwrap().unwrap();
        assert_eq!((inside.rounds, inside.mixed), (11, Mixed::NONE));
        let (shotgun, item) = of(&locker, "placeholder:bernard");
        let holds = locker.stash.tube(shotgun, &locker.catalogue);
        assert_eq!(Some(item.count), holds);
        assert_eq!(item.chamber, None);

        // From now on it is what somebody left in it, in its order.
        let catalogue = locker.catalogue.clone();
        let (balls, _) = of(&locker, "placeholder:9mm");
        let stash = &mut locker.stash;
        assert_eq!(stash.fill(balls, magazine, 2, &catalogue), Ok(2));
        let slugs = catalogue.new_item("placeholder:slug");
        let slugs = stash.add_anywhere(&slugs, Grid::Stash, &catalogue).unwrap();
        stash.empty(shotgun, u16::MAX, &catalogue).unwrap();
        assert_eq!(stash.fill(slugs, shotgun, 1, &catalogue), Ok(1));
        stash.chamber(slugs, shotgun, &catalogue).unwrap();
        locker.save();
        let again = Locker::at(path).unwrap();
        for kind in ["placeholder:g9_magazine_subsonic", "placeholder:bernard"] {
            assert_eq!(of(&again, kind).1, of(&locker, kind).1);
        }
        let (_, item) = of(&again, "placeholder:g9_magazine_subsonic");
        let layers = [("placeholder:9mm_subsonic", 7), ("placeholder:9mm", 2)];
        assert_eq!(
            item.layers,
            layers.map(|(kind, many)| (kind.to_owned(), many))
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn how_a_gun_was_set_is_saved() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        fs::create_dir_all(&folder).unwrap();
        let old = r#"{"things": [{"kind": "placeholder:smg9", "in": "worn", "slot": 0}]}"#;
        fs::write(&path, old).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        let dials = |locker: &Locker| {
            let gun = locker.worn(Slot::FirstWeapon).unwrap();
            locker.stash.get(gun).unwrap().item.dials
        };
        assert_eq!(dials(&locker), [0; 3]);
        let gun = locker.worn(Slot::FirstWeapon).unwrap();
        locker.stash.set_dials(gun, [1, 2, 0]);
        locker.save();
        assert_eq!(dials(&Locker::at(path).unwrap()), [1, 2, 0]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_mask_is_worn_without_a_helmet_and_takes_what_comes_from_the_front() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let mut locker = Locker::at(folder.join("stash.json")).unwrap();
        for kind in ["steel_mask", "drawn_face"] {
            // A place takes one thing, so the last one makes room.
            if let Some(last) = locker.worn(Slot::Mask) {
                locker.stash.throw_away(last, &locker.catalogue).unwrap();
            }
            let mask = locker.catalogue.new_item(&format!("placeholder:{kind}"));
            let on = Place::Worn(Slot::Mask);
            let mask = locker.stash.add(mask, on, &locker.catalogue).unwrap();
            let model = format!("items/{kind}");
            let seen = locker.outfit(Looks::default());
            assert_eq!((seen.mask, seen.helmet), (Some(&model[..]), None));
            let kit = locker.kit().armour;
            let holds = kit.plates.map(|plate| plate.holds);
            // The other one is only for its looks.
            let new = locker.left(mask).map_or(0, |(_, new)| new);
            assert_eq!((holds, new > 0), ([0, 0, new], kind == "steel_mask"));
            let mut health = Health::new(Health::PERSON, kit.armour).with_plates(kit.plates);
            let head = backup_sim::health::Limb::Head;
            health.hurt(head, backup_sim::health::Side::Front, 20, 10);
            locker.wear_down(&locker.guards(), &health);
            assert_eq!(
                locker.left(mask).is_some_and(|(left, new)| left < new),
                new > 0
            );
        }
        locker.save();
        let again = Locker::at(folder.join("stash.json")).unwrap();
        assert_eq!(
            again.outfit(Looks::default()).mask,
            Some("items/drawn_face")
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_plates_can_still_take_is_saved_and_old_carriers_get_some() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        fs::create_dir_all(&folder).unwrap();
        // As it was written before there were plates.
        let old = r#"{"things": [{"kind": "placeholder:plate_carrier", "in": "worn", "slot": 3}]}"#;
        fs::write(&path, old).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        let vest = locker.worn(Slot::Vest).unwrap();
        assert_eq!(locker.left(vest), Some((400, 400)));

        let kit = locker.kit().armour;
        let mut health = Health::new(Health::PERSON, kit.armour).with_plates(kit.plates);
        let torso = backup_sim::health::Limb::Torso;
        health.hurt(torso, backup_sim::health::Side::Back, 60, 20);
        locker.wear_down(&locker.guards(), &health);
        assert_eq!(locker.left(vest), Some((340, 400)), "6 points");
        let pockets = Place::Tiles {
            grid: Grid::Vest,
            x: 1,
            y: 1,
            turned: false,
        };
        let bandage = locker.catalogue.new_item("placeholder:bandage");
        locker
            .stash
            .add(bandage, pockets, &locker.catalogue)
            .unwrap();
        locker.save();
        let again = Locker::at(path).unwrap();
        assert_eq!(again.kit(), locker.kit());
        assert_eq!(
            again.kit().armour.plates.map(|plate| plate.holds),
            [200, 140, 0]
        );
        let mut things = again.stash.things();
        assert!(things.any(|(_, packed)| packed.place == pockets));
        drop(things);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_gun_keeps_its_magazine_and_old_saves_get_one_once() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        // As it was saved while guns had no magazine of their own.
        let old = r#"{"money": 5, "things": [
            {"kind": "placeholder:smg9", "in": "worn", "slot": 0, "fitted": {}},
            {"kind": "placeholder:add", "in": "worn", "slot": 1, "fitted": {}}]}"#;
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, old).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        let inside = |locker: &Locker, slot| {
            let gun = locker.worn(slot).unwrap();
            let magazine = locker.magazine_in(gun).unwrap();
            magazine.map(|magazine| (magazine.rounds, magazine.id))
        };
        let (first, second) = (Slot::FirstWeapon, Slot::SecondWeapon);
        assert_eq!(inside(&locker, first), Some((30, None)));
        assert_eq!(inside(&locker, second), None, "it has a tube");
        // Its own parts could not be taken off then, but the irons could.
        let mut own = Gun::new("weapons/smg9");
        own.fitted.remove("sight");
        assert_eq!(locker.kit().weapons[0], Some(own));
        assert_eq!(locker.lacks(locker.worn(first).unwrap()), None);
        // With other rounds, some gone, and then without any magazine.
        let gun = locker.worn(first).unwrap();
        let catalogue = locker.catalogue.clone();
        let subsonic = Item {
            kind: "placeholder:smg9_magazine_subsonic".into(),
            count: 11,
            ..Item::default()
        };
        for magazine in [Some(subsonic), None] {
            let stash = &mut locker.stash;
            stash.set_magazine(gun, magazine.clone(), &catalogue);
            locker.save();
            let again = Locker::at(path.clone()).unwrap();
            let gun = again.worn(first).unwrap();
            let kept = again.stash.magazine_in(gun, &catalogue);
            assert_eq!(kept.map(|(_, item)| item), magazine.as_ref());
        }
        fs::remove_dir_all(folder).unwrap();
    }

    /// They were still in one piece when other guns were not any more.
    /// From before the XRC had magazines of its own: it keeps the one that it was loaded with.
    #[test]
    fn a_gun_keeps_the_mk7_magazine_of_an_old_save() {
        let (folder, path) = new_file();
        let old = r#"{"version": 4, "money": 100, "rows": 13, "things": [
            {"kind": "placeholder:xrc", "in": "worn", "slot": 0, "count": 43, "fitted": {
                "barrel": "placeholder:xrc_stub",
                "magazine": "placeholder:mk7_drum_magazine_8_6_blk_copper"}},
            {"kind": "placeholder:mk7_magazine", "in": "stash", "x": 0, "y": 0,
                "turned": false, "count": 7},
            {"kind": "placeholder:mk7_25_round_magazine", "in": "stash", "x": 2, "y": 0,
                "turned": false, "count": 0}]}"#;
        fs::write(&path, old).unwrap();
        let locker = Locker::at(path.clone()).unwrap();
        let counts = |locker: &Locker| {
            let things = locker.stash.things();
            let magazines = things.filter(|(_, p)| p.item.kind.contains("magazine"));
            let counts = magazines.map(|(_, p)| (p.item.kind.clone(), p.item.count));
            let mut counts: Vec<_> = counts.collect();
            counts.sort();
            counts
        };
        let mk7 = |kind: &str, count| (format!("placeholder:mk7_{kind}"), count);
        let there = [
            mk7("25_round_magazine", 0),
            mk7("drum_magazine_8_6_blk_copper", 43),
            mk7("magazine", 7),
        ];
        assert_eq!(counts(&locker), there);
        locker.save();
        assert_eq!(counts(&Locker::at(path).unwrap()), there);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn old_shotguns_get_their_parts_once() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let old = r#"{"version": 1, "money": 5, "things": [
            {"kind": "placeholder:bernard", "in": "worn", "slot": 0,
             "fitted": {"side": "placeholder:shell_holder"}},
            {"kind": "placeholder:add", "in": "worn", "slot": 1, "fitted": {}},
            {"kind": "placeholder:saba", "in": "stash", "x": 0, "y": 0, "turned": false,
             "count": 0, "fitted": {}}]}"#;
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, old).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        let [bernard, add] =
            [Slot::FirstWeapon, Slot::SecondWeapon].map(|slot| locker.worn(slot).unwrap());
        let with = |gun: &'static str| Gun::new(gun);
        let holder = with("weapons/bernard").with("side", "items/shell_holder");
        assert_eq!(locker.gun(bernard), Some(holder));
        assert_eq!(locker.gun(add), Some(with("weapons/add")));
        assert_eq!((locker.lacks(bernard), locker.lacks(add)), (None, None));
        let mut things = locker.stash.things();
        let saba = things.find(|(_, p)| p.item.kind == "placeholder:saba");
        let saba = saba.unwrap().0;
        drop(things);
        assert!(locker.lacks(saba).is_some(), "it was taken apart before");
        // From now on, what is taken off stays off.
        let catalogue = locker.catalogue.clone();
        let mut parts = locker.stash.fitted(bernard);
        let pump = parts.find(|(.., p)| p.item.kind == "placeholder:bernard_pump");
        let pump = pump.unwrap().1;
        drop(parts);
        locker.stash.throw_away(pump, &catalogue).unwrap();
        locker.save();
        let again = Locker::at(path).unwrap();
        let bernard = again.worn(Slot::FirstWeapon).unwrap();
        assert_eq!(again.lacks(bernard).as_deref(), Some("has no pump"));
        assert_eq!(places(&again), places(&locker));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_gun_of_another_calibre_is_saved_with_whatever_is_in_it() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::unsaved().unwrap();
        (locker.path, locker.money) = (Some(path.clone()), u32::MAX);
        let catalogue = locker.catalogue.clone();
        let find = |locker: &Locker, kind: &str| {
            let mut things = locker.stash.things();
            let kind = format!("placeholder:{kind}");
            things.find(|(_, p)| p.item.kind == kind).unwrap().0
        };
        for kind in ["canis", "dna_300_barrel"] {
            locker.buy(&format!("placeholder:{kind}"), 100).unwrap();
        }
        let (gun, barrel) = (find(&locker, "canis"), find(&locker, "dna_300_barrel"));
        locker.stash.set_magazine(gun, None, &catalogue);
        // Its brake is for the other calibre.
        let brake = find(&locker, "jaymack_brake");
        locker.stash.throw_away(brake, &catalogue).unwrap();
        locker.stash.fit(barrel, gun, &catalogue).unwrap();
        let of = |kind: &str, count| Item {
            kind: format!("placeholder:{kind}"),
            count,
            ..Item::default()
        };
        // With rounds for it, with none left of those for the other barrel, and with nothing.
        let full = of("stanag_magazine_300_blk_subsonic", 21);
        for magazine in [Some(full), Some(of("stanag_magazine", 0)), None] {
            let stash = &mut locker.stash;
            stash.set_magazine(gun, magazine.clone(), &catalogue);
            locker.save();
            let again = Locker::at(path.clone()).unwrap();
            assert_eq!(places(&again), places(&locker));
            let kept = again.stash.magazine_in(find(&again, "canis"), &catalogue);
            assert_eq!(kept.map(|(_, item)| item), magazine.as_ref());
        }
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_fitted_is_saved_with_its_gun_and_stays_off_once_taken_off() {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        let mut locker = Locker::with_everything().unwrap();
        locker.path = Some(path.clone());
        let find = |locker: &Locker, kind: &str| {
            let mut things = locker.stash.things();
            let kind = format!("placeholder:{kind}");
            things.find(|(_, p)| p.item.kind == kind).unwrap().0
        };
        let catalogue = locker.catalogue.clone();
        let ids = ["smg9", "red_dot", "bernard", "shell_holder"].map(|kind| find(&locker, kind));
        let [smg9, red_dot, bernard, holder] = ids;
        locker.stash.fit(red_dot, smg9, &catalogue).unwrap();
        locker.stash.fit(holder, bernard, &catalogue).unwrap();
        locker.save();
        let again = Locker::at(path.clone()).unwrap();
        assert_eq!(places(&again).len(), places(&locker).len(), "none twice");
        let on = |locker: &Locker, kind| {
            let mut fitted = locker.fitted(find(locker, kind));
            fitted.retain(|_, kind| !placeholders::is_own_part(kind));
            format!("{fitted:?}")
        };
        let expected =
            r#"{"magazine": "placeholder:smg9_magazine", "sight": "placeholder:red_dot"}"#;
        assert_eq!(on(&again, "smg9"), expected);
        assert_eq!(
            on(&again, "bernard"),
            r#"{"side": "placeholder:shell_holder"}"#
        );
        let irons = again.stash.get(find(&again, "smg9_irons")).unwrap().place;
        assert!(matches!(irons, Place::Tiles { .. }), "they were taken off");

        // A gun without a sight does not get its irons back, nor one without a grip that.
        let mut locker = again;
        let red_dot = find(&locker, "red_dot");
        let free = Place::Tiles {
            grid: Grid::Stash,
            x: 9,
            y: 12,
            turned: false,
        };
        locker.stash.put(red_dot, free, &catalogue).unwrap();
        let grip = find(&locker, "smg9_grip");
        locker.stash.throw_away(grip, &catalogue).unwrap();
        locker.save();
        let again = Locker::at(path.clone()).unwrap();
        let expected = r#"{"magazine": "placeholder:smg9_magazine"}"#;
        assert_eq!(on(&again, "smg9"), expected);
        let lacks = again.lacks(find(&again, "smg9"));
        assert_eq!(lacks.as_deref(), Some("has no grip"));
        assert_eq!(places(&again).len(), places(&locker).len());
        fs::remove_dir_all(folder).unwrap();
    }
}
