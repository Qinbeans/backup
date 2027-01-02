//! What somebody owns, as it is sent.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, anyhow, ensure};
use backup_sim::character::{Character, Record, Stat, Stats};
use backup_sim::stash::{Catalogue, Grid, Id, Item, Layers, Place, Slot, Stash};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::content::placeholders::{self, Loads};
use crate::content::recipes;
use crate::storage::fitting::{self, Gives};
use crate::storage::stash::{Locker, fill_gun, present_name};

/// The most things that anybody has at once. There are not even as many tiles, with all those in bags.
const MOST: usize = 2048;

/// One thing with everything that is on it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub kind: String,
    /// How many rounds it is or holds, or how much it can still take if it is armour.
    #[serde(default)]
    pub count: u16,
    /// The kinds of those rounds from the bottom up, if there are several, and always for a gun with a
    /// tube. One without it is from before that was kept, and is full.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rounds: Option<Layers>,
    /// The kind of round that is ready to fire in a gun.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chamber: Option<String>,
    /// How the selector and the sight of a gun are set.
    #[serde(default, skip_serializing_if = "is_untouched")]
    pub dials: [u8; 3],
    pub at: At,
    /// By the names of the places on it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub on: BTreeMap<String, Part>,
    /// What is in it, if it is a bag or a vest that is not worn, each [`At::Bag`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<Thing>,
}

/// All of them, and what is in them.
pub fn all(things: &[Thing]) -> impl Iterator<Item = &Thing> {
    in_order(things).into_iter().map(|(_, thing)| thing)
}

/// The same with the number in this list of the bag that each is in, which comes before it. Worn
/// things are first: without a backpack or pockets there is no room in them.
fn in_order(things: &[Thing]) -> Vec<(Option<usize>, &Thing)> {
    let (worn, others): (Vec<_>, Vec<_>) =
        (things.iter()).partition(|thing| matches!(thing.at, At::Worn { .. }));
    let mut all: Vec<_> = (worn.into_iter().chain(others))
        .map(|thing| (None, thing))
        .collect();
    let mut bag = 0;
    while let Some((_, thing)) = all.get(bag) {
        let held = thing.holds.iter().map(|held| (Some(bag), held));
        all.extend(held.collect::<Vec<_>>());
        bag += 1;
    }
    all
}

fn is_untouched(dials: &[u8; 3]) -> bool {
    *dials == [0; 3]
}

/// Something that is on another thing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub kind: String,
    #[serde(default)]
    pub count: u16,
    /// If it is a magazine with several kinds of rounds: those from the bottom up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rounds: Option<Layers>,
    /// The slot of the rail that it is clamped into, if it is on one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<u8>,
}

/// Where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum At {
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
    /// By its number in `Slot::ALL`.
    Worn {
        slot: u8,
    },
    /// In the bag that has it.
    Bag {
        x: u8,
        y: u8,
        turned: bool,
    },
}

impl At {
    /// None for what is on another thing.
    pub fn of(place: Place) -> Option<Self> {
        Some(match place {
            Place::Tiles { grid, x, y, turned } => match grid {
                Grid::Stash => Self::Stash { x, y, turned },
                Grid::Backpack => Self::Backpack { x, y, turned },
                Grid::Vest => Self::Vest { x, y, turned },
                Grid::Container => Self::Container { x, y, turned },
                Grid::Inside(_) => Self::Bag { x, y, turned },
            },
            Place::Worn(slot) => Self::Worn {
                slot: Slot::ALL.iter().position(|s| *s == slot)? as u8,
            },
            Place::Fitted { .. } => return None,
        })
    }

    /// None in a bag: which one it is, only that says.
    pub fn place(self) -> Option<Place> {
        self.place_in(None)
    }

    fn place_in(self, bag: Option<Id>) -> Option<Place> {
        let tiles = |grid, x, y, turned| Some(Place::Tiles { grid, x, y, turned });
        match self {
            Self::Stash { x, y, turned } => tiles(Grid::Stash, x, y, turned),
            Self::Backpack { x, y, turned } => tiles(Grid::Backpack, x, y, turned),
            Self::Vest { x, y, turned } => tiles(Grid::Vest, x, y, turned),
            Self::Container { x, y, turned } => tiles(Grid::Container, x, y, turned),
            Self::Bag { x, y, turned } => tiles(Grid::Inside(bag?), x, y, turned),
            Self::Worn { slot } => Slot::ALL.get(usize::from(slot)).copied().map(Place::Worn),
        }
    }

    /// Whether it is never lost, whatever happens to its owner in a raid.
    pub fn is_kept(self) -> bool {
        self.place().is_some_and(Place::is_kept)
    }

    /// Whether it goes into a raid with its owner.
    pub fn goes_along(self) -> bool {
        self.place().is_some_and(Place::goes_along)
    }
}

/// Everything in it that `there` says.
pub fn things(locker: &Locker, there: impl Fn(Place) -> bool) -> Vec<Thing> {
    of_stash(&locker.stash, &locker.catalogue, there)
}

pub fn of_stash(stash: &Stash, catalogue: &Catalogue, there: impl Fn(Place) -> bool) -> Vec<Thing> {
    let is_apart = |place| {
        !matches!(
            place,
            Place::Tiles {
                grid: Grid::Inside(_),
                ..
            }
        )
    };
    some_of(stash, catalogue, &|place| is_apart(place) && there(place))
}

/// The things at such places, and what is in them.
fn some_of(stash: &Stash, catalogue: &Catalogue, there: &dyn Fn(Place) -> bool) -> Vec<Thing> {
    let things = stash.things().filter(|(_, packed)| there(packed.place));
    let things = things.filter_map(|(id, packed)| {
        let is_in = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Inside(id));
        let mounts = &catalogue.kind(&packed.item)?.mounts;
        let on = stash.fitted(id).filter_map(|(at, _, on)| {
            let part = Part {
                kind: on.item.kind.clone(),
                count: on.item.count,
                rounds: Some(on.item.layers.clone()).filter(|layers| !layers.is_empty()),
                slot: on.item.slot,
            };
            Some((mounts.get(usize::from(at))?.name.clone(), part))
        });
        let layers = Some(packed.item.layers.clone());
        let is_told = |layers: &Layers| !layers.is_empty() || catalogue.has_tube(&packed.item);
        Some(Thing {
            kind: packed.item.kind.clone(),
            count: packed.item.count,
            rounds: layers.filter(is_told),
            chamber: packed.item.chamber.clone(),
            dials: packed.item.dials,
            at: At::of(packed.place)?,
            on: on.collect(),
            holds: {
                // The same whatever they were numbered.
                let mut held = some_of(stash, catalogue, &is_in);
                held.sort();
                held
            },
        })
    });
    things.collect()
}

/// How much there is of everything, wherever it is and whatever it is on. Magazines count by
/// their family and rounds one by one, so that loading one with others changes nothing. What
/// armour of a kind can still take counts together, as [`left`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contents(pub BTreeMap<String, u64>);

/// What it is called in [`Contents`] that armour of a kind can still take so much.
pub fn left(kind: &str) -> String {
    format!("{kind} left")
}

impl Contents {
    pub fn of(things: &[Thing]) -> Self {
        let mut all = Self::default();
        for thing in self::all(things) {
            let Thing {
                kind, count, on, ..
            } = thing;
            let rounds = thing.rounds.as_deref().unwrap_or_default();
            match thing.rounds {
                // It is from before that was kept.
                None if placeholders::is_gun(kind) => {
                    let parts = on.values().map(|part| part.kind.as_str());
                    let holds = [kind.as_str()].into_iter().chain(parts);
                    // One that is not known holds nothing.
                    let holds = holds
                        .map(|kind| placeholders::shells(kind).unwrap_or(0))
                        .sum();
                    let usual = placeholders::usual_shell(kind).filter(|_| holds > 0);
                    all.add_with(kind, 0, &[]);
                    usual.into_iter().for_each(|usual| all.add(usual, holds));
                }
                _ => all.add_with(kind, *count, rounds),
            }
            if let Some(round) = &thing.chamber {
                all.add(round, 1);
            }
            for part in on.values() {
                let rounds = part.rounds.as_deref().unwrap_or_default();
                all.add_with(&part.kind, part.count, rounds);
            }
        }
        all
    }

    /// The same for something as it lies in a stash, without what is on it.
    pub fn add_item(&mut self, item: &Item) {
        self.add_with(&item.kind, item.count, &item.layers);
        if let Some(round) = &item.chamber {
            self.add(round, 1);
        }
    }

    /// One more thing with these rounds in it, if they are not all what its kind says.
    fn add_with(&mut self, kind: &str, count: u16, rounds: &[(String, u16)]) {
        let is_gun = placeholders::is_gun(kind);
        self.add(
            kind,
            if is_gun || !rounds.is_empty() {
                0
            } else {
                count
            },
        );
        for (round, many) in rounds {
            self.add(round, *many);
        }
    }

    /// One more thing of a kind, with so many rounds, or so much that it can still take.
    pub fn add(&mut self, kind: &str, count: u16) {
        let mut more = |name: &str, many: u64| {
            if many > 0 {
                *self.0.entry(name.into()).or_default() += many;
            }
        };
        match placeholders::loads(kind) {
            None => {
                more(kind, 1);
                more(&left(kind), count.into());
            }
            Some(Loads::Rounds(round)) => more(round, count.into()),
            Some(Loads::Magazine(family, round)) => {
                more(family, 1);
                more(round, count.into());
            }
        }
    }

    pub fn get(&self, name: &str) -> u64 {
        self.0.get(name).copied().unwrap_or(0)
    }

    /// What there is more of than in another, and less.
    pub fn beyond(&self, other: &Self) -> BTreeMap<String, i64> {
        let names = self.0.keys().chain(other.0.keys());
        let more = |name: &String| self.get(name) as i64 - other.get(name) as i64;
        let all = names.map(|name| (name.clone(), more(name)));
        all.filter(|(_, more)| *more != 0).collect()
    }
}

/// A stash with these in it, as large as what was made at the workbench makes it. Everything
/// goes through the rules, so that no more fits than fits.
pub fn stash(things: &[Thing], made: &BTreeSet<String>, catalogue: &Catalogue) -> Result<Stash> {
    let things = in_order(things);
    ensure!(things.len() <= MOST, "there are too many things");
    ensure!(recipes::can_be(made)?, "nobody can have made {made:?}");
    let mut stash = Stash::new(placeholders::STASH_SIZE);
    stash.grow(recipes::rows(made));
    let mut ids: Vec<Id> = Vec::new();
    for (bag, thing) in things {
        let kind = &thing.kind;
        let place = thing.at.place_in(bag.and_then(|bag| ids.get(bag).copied()));
        let place = place.with_context(|| format!("{kind} is worn nowhere"))?;
        // Folded, it may lie where there is no room for it otherwise.
        let item = Item {
            dials: thing.dials,
            ..item(kind, thing.count, thing.rounds.as_ref(), catalogue)?
        };
        let is_folded = item.is_flipped();
        let id = stash.add(item, place, catalogue);
        let id = id.map_err(|why| anyhow!("{kind} cannot be at {place:?}: {why:?}"))?;
        ids.push(id);
        fit(&mut stash, id, &thing.on, catalogue)?;
        fill_gun(
            &mut stash,
            id,
            thing.rounds.clone(),
            thing.chamber.clone(),
            catalogue,
        );
        let there = stash.get(id).map(|packed| &packed.item.chamber);
        ensure!(there == Some(&thing.chamber), "{kind} does not fire that");
        ensure!(
            !is_folded || stash.can_flip(id, catalogue),
            "{kind} does not fold"
        );
    }
    Ok(stash)
}

/// This thing where there is room for it in the stash beside all others. None if there is none.
pub fn with_room(thing: &Thing, stash: &Stash, catalogue: &Catalogue) -> Result<Option<Thing>> {
    let new = Item {
        dials: thing.dials,
        ..item(&thing.kind, thing.count, thing.rounds.as_ref(), catalogue)?
    };
    let room = stash.room(Grid::Stash, catalogue);
    let tiles = (0..room.high).flat_map(|y| (0..room.wide).map(move |x| (x, y)));
    for (turned, (x, y)) in tiles.flat_map(|at| [(false, at), (true, at)]) {
        let place = Place::Tiles {
            grid: Grid::Stash,
            x,
            y,
            turned,
        };
        let mut stash = stash.clone();
        let Ok(id) = stash.add(new.clone(), place, catalogue) else {
            continue;
        };
        let fits = fit(&mut stash, id, &thing.on, catalogue).is_ok();
        if fits && (!new.is_flipped() || stash.can_flip(id, catalogue)) {
            let at = At::Stash { x, y, turned };
            return Ok(Some(Thing {
                at,
                ..thing.clone()
            }));
        }
    }
    Ok(None)
}

/// These things as they are since parts only fit where their real ones do, and what is to be paid for those
/// that there was no room for. Parts become the version for their gun and get what they need, and what goes
/// nowhere on it lies in the stash. What is that way already stays as it is, so it can be done
/// twice.
pub fn like_real_ones(
    things: &[Thing],
    made: &BTreeSet<String>,
    catalogue: &Catalogue,
) -> Result<(Vec<Thing>, u32)> {
    put_together_again(things, made, Gives::All, catalogue)
}

/// These things as they are since parts are in the slots of rails: whoever has something where there are only
/// holes is given the section of rail for it, and nothing else. It can be done twice as well.
pub fn on_rails(
    things: &[Thing],
    made: &BTreeSet<String>,
    catalogue: &Catalogue,
) -> Result<(Vec<Thing>, u32)> {
    put_together_again(things, made, Gives::Rails, catalogue)
}

fn put_together_again(
    things: &[Thing],
    made: &BTreeSet<String>,
    gives: Gives,
    catalogue: &Catalogue,
) -> Result<(Vec<Thing>, u32)> {
    let read = |part: &Part| {
        let kind = present_name(part.kind.clone());
        item(&kind, part.count, part.rounds.as_ref(), catalogue)
    };
    let mut all = stash(&bare(things), made, catalogue)?;
    let ids: Vec<Id> = all.things().map(|(id, _)| id).collect();
    let mut off = Vec::new();
    for (id, (_, thing)) in ids.into_iter().zip(in_order(things)) {
        let on = thing.on.iter();
        let on = on.map(|(name, on)| Ok((name.clone(), read(on)?)));
        let on = on.collect::<Result<Vec<_>>>()?;
        off.extend(fitting::take_over(&mut all, id, on, gives, catalogue)?);
    }
    let owed = fitting::lay_down(&mut all, off, catalogue);
    Ok((of_stash(&all, catalogue, |_| true), owed))
}

/// The same with nothing on them, by the names that they have now.
fn bare(things: &[Thing]) -> Vec<Thing> {
    let bare = things.iter().map(|thing| Thing {
        kind: present_name(thing.kind.clone()),
        on: BTreeMap::new(),
        holds: bare(&thing.holds),
        ..thing.clone()
    });
    bare.collect()
}

fn item(kind: &str, count: u16, rounds: Option<&Layers>, catalogue: &Catalogue) -> Result<Item> {
    let most = catalogue.new_item(kind);
    ensure!(catalogue.kind(&most).is_some(), "there is no {kind}");
    if let Some(rounds) = rounds {
        let filled = catalogue.filled(&most, rounds.clone());
        let filled = filled.filter(|item| item.count == count && item.kind == kind);
        return filled.with_context(|| format!("{kind} is not loaded like that"));
    }
    if catalogue.has_tube(&most) {
        // It is filled once everything is on it.
        return Ok(most);
    }
    ensure!(count <= most.count, "there cannot be {count} of {kind}");
    Ok(Item { count, ..most })
}

fn fit(
    stash: &mut Stash,
    to: Id,
    on: &BTreeMap<String, Part>,
    catalogue: &Catalogue,
) -> Result<()> {
    let slots = on.iter();
    let slots: Vec<_> = slots
        .filter_map(|(name, part)| Some((name.as_str(), part.slot?)))
        .collect();
    let on = on.iter().map(|(name, part)| {
        let item = item(&part.kind, part.count, part.rounds.as_ref(), catalogue)?;
        Ok((name.as_str(), item))
    });
    let on = on.collect::<Result<Vec<_>>>()?;
    placeholders::fit_all(stash, to, on, catalogue)?;
    let all = stash.seat_at(to, slots, catalogue);
    ensure!(all == Ok(true), "two parts cannot be in the same slots");
    Ok(())
}

/// Whoever was written down before there was a stat has as much of it as everybody at the start. New
/// ones come last.
fn read_stats<'de, D: Deserializer<'de>>(from: D) -> Result<[u8; Stat::ALL.len()], D::Error> {
    let read = Vec::<u8>::deserialize(from)?;
    let mut stats = Stats::default().all();
    if !(BEFORE_CHARISMA..=stats.len()).contains(&read.len()) {
        return Err(D::Error::invalid_length(
            read.len(),
            &"a number for every stat",
        ));
    }
    stats[..read.len()].copy_from_slice(&read);
    Ok(stats)
}

/// So many stats there were at first.
const BEFORE_CHARISMA: usize = 5;

/// Who somebody is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub experience: u32,
    /// In the order of `Stat::ALL`.
    #[serde(deserialize_with = "read_stats")]
    pub stats: [u8; Stat::ALL.len()],
    pub raids: u32,
    pub escapes: u32,
    pub deaths: u32,
    pub kills: u32,
    pub looted: u32,
    pub metres: f64,
    pub seconds: f64,
}

impl Person {
    pub fn of(character: &Character) -> Self {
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
            stats: Stat::ALL.map(|stat| character.stats().get(stat)),
            raids,
            escapes,
            deaths,
            kills,
            looted,
            metres,
            seconds,
        }
    }

    /// None if nobody can be like that.
    pub fn character(&self) -> Option<Character> {
        let record = Record {
            raids: self.raids,
            escapes: self.escapes,
            deaths: self.deaths,
            kills: self.kills,
            looted: self.looted,
            metres: self.metres,
            seconds: self.seconds,
        };
        let counted = [self.metres, self.seconds];
        let counted = counted.iter().all(|n| n.is_finite() && *n >= 0.0);
        Character::restore(Stats::new(self.stats)?, self.experience, record).filter(|_| counted)
    }
}

#[cfg(test)]
mod tests {
    /// A stash kept elsewhere from before that: nothing is lost, and the second time nothing changes.
    #[test]
    fn old_things_become_like_real_ones_only_once() {
        let catalogue = placeholders::catalogue().unwrap();
        let old: Vec<Thing> = serde_json::from_str(
            r#"[
            {"kind": "placeholder:novacain", "at": {"stash": {"x": 0, "y": 0, "turned": false}}, "on": {
                "barrel": {"kind": "placeholder:novacain_barrel"}, "trigger": {"kind": "placeholder:mk16_trigger"},
                "muzzle": {"kind": "placeholder:shurfire_hush"},
                "magazine": {"kind": "placeholder:stanag_magazine", "count": 11}}},
            {"kind": "placeholder:g9", "dials": [1, 0, 0], "at": {"worn": {"slot": 0}}, "on": {
                "trigger": {"kind": "placeholder:dtt"}, "sight": {"kind": "placeholder:red_dot"},
                "slide": {"kind": "placeholder:g9_slide"}, "barrel": {"kind": "placeholder:g9_barrel"}}},
            {"kind": "placeholder:mk7_dtt", "at": {"stash": {"x": 0, "y": 5, "turned": false}}}]"#,
        )
        .unwrap();
        let made = BTreeSet::new();
        assert!(stash(&old, &made, &catalogue).is_err());
        let (new, owed) = like_real_ones(&old, &made, &catalogue).unwrap();
        assert_eq!(owed, 0);
        let has = |kind: &str| Contents::of(&new).get(&format!("placeholder:{kind}"));
        for kind in [
            "dtt_g9",
            "red_dot",
            "zebra_slide",
            "dtt_mk7",
            "mk16_trigger",
        ] {
            assert_eq!(has(kind), 1, "{kind}");
        }
        assert_eq!((has("shurfire_hush"), has("shurfire_prong")), (1, 1));
        let gun = |kind: &str| new.iter().find(|thing| thing.kind.ends_with(kind)).unwrap();
        assert_eq!(gun("g9").dials, [1, 0, 0]);
        assert_eq!(gun("novacain").on["magazine"].count, 11);
        assert!(stash(&new, &made, &catalogue).is_ok());
        assert_eq!(like_real_ones(&new, &made, &catalogue).unwrap(), (new, 0));
    }

    use super::*;

    #[test]
    fn everything_comes_back_as_it_was_sent() {
        let mut locker = Locker::with_everything().unwrap();
        let mut all = locker.stash.things();
        let gun = all.find(|(_, packed)| placeholders::is_gun(&packed.item.kind));
        let gun = gun.unwrap().0;
        drop(all);
        locker.stash.set_dials(gun, [1, 2, 0]);
        let sent = things(&locker, |_| true);
        assert!(sent.len() > 20);
        let text = serde_json::to_string(&sent).unwrap();
        let read: Vec<Thing> = serde_json::from_str(&text).unwrap();
        assert_eq!(read, sent);
        let mut again = Locker::unsaved().unwrap();
        again.stash = stash(&read, &again.made, &again.catalogue).unwrap();
        let order = |mut things: Vec<Thing>| {
            things.sort();
            things
        };
        assert_eq!(order(things(&again, |_| true)), order(sent));
    }

    #[test]
    fn rounds_count_wherever_they_are() {
        let thing = |kind: &str, count| Thing {
            kind: format!("placeholder:{kind}"),
            count,
            dials: [0; 3],
            at: At::Worn { slot: 0 },
            on: BTreeMap::new(),
            holds: Vec::new(),
            rounds: None,
            chamber: None,
        };
        let before = [thing("9mm", 30), thing("g9_magazine_subsonic", 0)];
        let after = [thing("9mm", 20), thing("g9_magazine", 10)];
        let [before, after] = [before, after].map(|things| Contents::of(&things));
        assert_eq!(before, after);
        let more = Contents::of(&[thing("9mm", 31), thing("bandage", 0)]).beyond(&after);
        let expected = [
            ("core:9mm", 1),
            ("core:g9_magazine", -1),
            ("placeholder:bandage", 1),
        ];
        let expected = expected.map(|(name, more)| (name.to_owned(), more));
        assert_eq!(more, BTreeMap::from(expected));
    }

    #[test]
    fn armour_is_what_is_left_of_it() {
        let mut locker = Locker::unsaved().unwrap();
        let carrier = "placeholder:plate_carrier";
        let plate = placeholders::comes_with(carrier).unwrap()["front"];
        let slot = Slot::ALL.iter().position(|slot| *slot == Slot::Vest);
        let worn = Thing {
            kind: carrier.into(),
            count: 0,
            dials: [0; 3],
            at: At::Worn {
                slot: slot.unwrap() as u8,
            },
            on: BTreeMap::from([(
                "front".to_owned(),
                Part {
                    kind: plate.into(),
                    count: 7,
                    rounds: None,
                    slot: None,
                },
            )]),
            holds: Vec::new(),
            rounds: None,
            chamber: None,
        };
        let pocket = Thing {
            kind: "placeholder:bandage".into(),
            count: 0,
            dials: [0; 3],
            at: At::Vest {
                x: 0,
                y: 0,
                turned: false,
            },
            on: BTreeMap::new(),
            holds: Vec::new(),
            rounds: None,
            chamber: None,
        };
        let sent = [pocket, worn];
        locker.stash = stash(&sent, &locker.made, &locker.catalogue).unwrap();
        let mut again = things(&locker, |_| true);
        again.sort_by_key(|thing| thing.on.len());
        assert_eq!(again, sent);
        let all = Contents::of(&sent);
        let names = [carrier, plate, &left(carrier), &left(plate)];
        assert_eq!(names.map(|name| all.get(name)), [1, 1, 0, 7]);
        // Nothing is better than when it was new.
        let [pocket, mut worn] = sent;
        let front = worn.on.get_mut("front").unwrap();
        front.count = locker.catalogue.new_item(plate).count + 1;
        assert!(stash(&[pocket, worn], &locker.made, &locker.catalogue).is_err());
    }

    #[test]
    fn nothing_is_packed_that_cannot_be() {
        let locker = Locker::with_a_pistol().unwrap();
        let good = things(&locker, |_| true);
        let wrong = |change: &dyn Fn(&mut Thing)| {
            let mut things = good.clone();
            change(&mut things[0]);
            stash(&things, &locker.made, &locker.catalogue).is_err()
        };
        assert!(!wrong(&|_| {}));
        assert!(wrong(&|thing| thing.kind = "placeholder:cannon".into()));
        assert!(wrong(&|thing| thing.at = At::Worn { slot: 99 }));
        assert!(wrong(&|thing| thing.at = At::Worn { slot: 2 }));
        assert!(wrong(&|thing| {
            thing.on.get_mut("magazine").unwrap().count = 200;
        }));
        let twice = [good.clone(), good.clone()].concat();
        assert!(stash(&twice, &locker.made, &locker.catalogue).is_err());
    }

    #[test]
    fn a_larger_stash_has_to_be_made() {
        let mut locker = Locker::unsaved().unwrap();
        let mut low = things(&locker, |_| true)[0].clone();
        low.kind = "placeholder:bandage".into();
        (low.count, low.on) = (0, BTreeMap::new());
        low.at = At::Stash {
            x: 0,
            y: placeholders::STASH_SIZE.high,
            turned: false,
        };
        let packed = |locker: &Locker| stash(&[low.clone()], &locker.made, &locker.catalogue);
        assert!(packed(&locker).is_err());
        let all = recipes::open().unwrap();
        locker.made.insert(all[0].recipe.id.clone());
        assert!(packed(&locker).is_ok());
        // One comes after the other.
        locker.made = [all[1].recipe.id.clone()].into();
        assert!(packed(&locker).is_err());
        locker.made = ["core:palace".to_owned()].into();
        assert!(packed(&locker).is_err());
    }

    #[test]
    fn a_person_stays_the_same() {
        let mut character = Character::default();
        character.earn(350);
        assert!(character.spend(Stat::Agility));
        character.record.metres = 12.5;
        let person = Person::of(&character);
        assert_eq!(person.character(), Some(character));
        let mut strong = person;
        strong.stats = [9; 6];
        assert_eq!(strong.character(), None);
        let endless = Person {
            seconds: f64::NAN,
            ..person
        };
        assert_eq!(endless.character(), None);

        // From before there was charisma: nobody loses a point.
        let new = serde_json::to_string(&person).unwrap();
        let old = new.replace("[3,3,4,3,3,0]", "[3,3,4,3,3]");
        assert_ne!(old, new);
        assert_eq!(serde_json::from_str::<Person>(&old).unwrap(), person);
        for wrong in ["[3,3,4,3]", "[3,3,4,3,3,0,0]"] {
            let wrong = new.replace("[3,3,4,3,3,0]", wrong);
            assert!(serde_json::from_str::<Person>(&wrong).is_err());
        }
    }

    #[test]
    fn parts_stay_in_their_slots_and_never_share_one() {
        let all = placeholders::catalogue().unwrap();
        let mut stash = Stash::new(placeholders::STASH_SIZE);
        let gun = stash
            .add_anywhere(&all.new_item("placeholder:mk7"), Grid::Stash, &all)
            .unwrap();
        for kind in ["eyeotek_holo", "side_eye"] {
            let item = all.new_item(&format!("placeholder:{kind}"));
            let part = stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
            stash.fit(part, gun, &all).unwrap();
        }
        let dot = stash
            .fitted(gun)
            .find(|(.., on)| on.item.kind.ends_with("holo"));
        let (_, holo, _) = dot.unwrap();
        stash.slide(holo, 15, &all).unwrap();
        let things = of_stash(&stash, &all, |_| true);
        let text = serde_json::to_string(&things).unwrap();
        let read: Vec<Thing> = serde_json::from_str(&text).unwrap();
        let again = super::stash(&read, &BTreeSet::new(), &all).unwrap();
        assert_eq!(of_stash(&again, &all, |_| true), things);
        let mut wrong = read;
        for part in wrong.iter_mut().flat_map(|thing| thing.on.values_mut()) {
            part.slot = part.slot.map(|_| 15);
        }
        assert!(super::stash(&wrong, &BTreeSet::new(), &all).is_err());
    }
}
