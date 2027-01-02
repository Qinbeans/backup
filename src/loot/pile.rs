//! Things that belong to nobody: on a body, in a car, or on the floor. What is on a body and in a
//! container goes by chance, and is the same for the same raid.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::health::Health;
use backup_sim::stash::{Catalogue, Grid, Id, Item, Layers, Place, Slot, Stash, Worn, put_on};
use serde::{Deserialize, Serialize};

use crate::content::pack::{Carried, Container, Npc, SIDES};
use crate::content::placeholders;
use crate::storage::keeping::ROOM;

/// How full a gun is at least that nobody had in their hands, in percent.
const LEFT_IN: u64 = 30;

/// Whose things are in front of a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Where {
    /// By its number among the enemies, and how many had that before it.
    Body(u8, u16),
    /// Another player who is dead, by their number.
    Friend(u8),
    /// What was put down at a place, by its number.
    Floor(u16),
    /// By its number in the level.
    Container(u16),
}

#[derive(Debug)]
pub struct Pile {
    pub things: Stash,
    /// What of it the others were told.
    pub told: Stash,
    pub unknown: BTreeSet<Id>,
    /// The one in a bag that is found next, once everybody there was told of it.
    pub coming: Option<Id>,
    /// What can be seen on its model, and the part that shows it.
    pub seen: Vec<(Id, String)>,
    /// What a dead player had on.
    pub worn: Vec<(Slot, Id)>,
    /// What is written over it.
    pub title: String,
}

/// What there can be, and where: out of `all` that it can have, this `loot` is there. `of` is
/// whose body it is.
struct Has<'a> {
    loot: Vec<&'a Carried>,
    all: Vec<&'a Carried>,
    of: Option<(&'a Npc, &'a Health)>,
    /// The rounds that are left in its gun.
    left: u8,
    /// The rounds of its launcher that it has fired.
    launched: u8,
    chance: u64,
}

/// One step of looking through a pile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Lying(Id),
    /// In a bag.
    Held(Id),
    /// Everything that is in this bag.
    All(Id),
}

impl Pile {
    /// Things there have numbers from `next` on.
    pub fn empty(title: &str, next: Id) -> Self {
        Self {
            things: Stash::numbered(ROOM, next),
            told: Stash::new(ROOM),
            unknown: BTreeSet::new(),
            coming: None,
            seen: Vec::new(),
            worn: Vec::new(),
            title: title.into(),
        }
    }

    /// There is nothing new about it.
    pub fn told(self) -> Self {
        let told = self.things.clone();
        Self { told, ..self }
    }

    /// A body that has not been searched yet. Broken armour is not worth finding.
    pub fn body(
        npc: &Npc,
        (health, [left, grenades, launched]): (&Health, [u8; 3]),
        chance: u64,
        next: Id,
        catalogue: &Catalogue,
    ) -> Result<Self> {
        // Those that it has thrown are gone.
        let own = npc.things().filter(|thing| npc.is_thrown(thing));
        let thrown = npc.grenades().saturating_sub(grenades);
        let thrown: Vec<_> = own.take(thrown.into()).collect();
        let is_left = |thing: &&Carried| !thrown.iter().any(|one| std::ptr::eq(*one, *thing));
        let has = Has {
            loot: npc.loot(chance).filter(is_left).collect(),
            all: npc.things().filter(is_left).collect(),
            of: Some((npc, health)),
            left,
            launched,
            chance,
        };
        let mut pile = Self::empty("On the body", next);
        pile.fill(&has, catalogue)?;
        Ok(pile)
    }

    /// A container that nobody has opened yet.
    pub fn container(
        one: &Container,
        chance: u64,
        next: Id,
        catalogue: &Catalogue,
    ) -> Result<Self> {
        let has = Has {
            loot: one.loot(chance).collect(),
            all: one.things.iter().collect(),
            of: None,
            left: 0,
            launched: 0,
            chance,
        };
        let mut pile = Self::empty(&one.says, next);
        pile.fill(&has, catalogue)?;
        Ok(pile)
    }

    fn fill(&mut self, has: &Has, catalogue: &Catalogue) -> Result<()> {
        let Has {
            loot,
            all,
            of,
            left,
            launched,
            chance,
        } = has;
        let mut launched = u16::from(*launched);
        let (of, chance) = (*of, *chance);
        let percent = LEFT_IN + chance % (101 - LEFT_IN);
        // Of the gun in its hands it is known, and any other is as full as chance has it.
        let in_gun = |thing: &Carried, holds: u16| match of {
            Some((npc, _)) if npc.holds(thing) => holds.min((*left).into()),
            _ => (u64::from(holds) * percent / 100) as u16,
        };
        let covers = of.map_or_else(|| Ok(Vec::new()), |(npc, _)| npc.covers())?;
        let loot = loot
            .iter()
            .map(|thing| Ok((placeholders::kind(&thing.item)?, *thing)));
        let mut loot = loot.collect::<Result<Vec<_>>>()?;
        // The largest first, or small things would take the room of a long gun.
        loot.sort_by_key(|(kind, _)| {
            let size = catalogue.size(&catalogue.new_item(kind));
            Reverse(size.map(|size| u16::from(size.wide) * u16::from(size.high)))
        });
        for (kind, thing) in loot {
            let part = thing.part.as_deref();
            let worn_by = of.filter(|(npc, _)| npc.wears(thing));
            let covered = covers.iter().find(|(_, own)| Some(own.as_str()) == part);
            let covered = covered.zip(of);
            let covered =
                covered.map(|((region, _), (_, health))| health.armour[*region as usize].holds);
            if covered == Some(0) {
                continue;
            }
            let mut item = catalogue.new_item(kind);
            if catalogue.lasts(&item).is_some() {
                item.count = covered.unwrap_or(thing.left(item.count));
            } else if catalogue.most(&item).is_some() {
                let chance = chance ^ u64::from(self.things.things().count() as u32) << 16;
                item.count = thing.count(item.count, chance);
                if of.is_some_and(|(npc, _)| npc.is_launched(thing)) {
                    let gone = launched.min(item.count);
                    launched -= gone;
                    item.count -= gone;
                    if item.count == 0 {
                        continue;
                    }
                }
                // Spare ones are loaded like the one in the gun.
                let same =
                    |other: &&&Carried| other.item == thing.item && !other.pattern.is_empty();
                let own = Some(thing).filter(|own| !own.pattern.is_empty());
                let own = own.or(all.iter().find(same).copied());
                item = mixed(item, own.map_or(&[], |own| &own.pattern), catalogue)?;
            }
            let id = match of {
                // A body has as many rows as it takes, and a container holds what it holds.
                Some(_) => self.things.add_below(&item, catalogue),
                None => (self.things)
                    .add_anywhere(&item, Grid::Stash, catalogue)
                    .ok(),
            };
            let Some(id) = id else { continue };
            let mut parts = placeholders::comes_with(kind)?;
            parts.remove(placeholders::MAGAZINE);
            for (place, on) in &thing.fitted {
                parts.insert(place.clone(), placeholders::kind(on)?);
            }
            let mut worn_on = Vec::new();
            for (place, on) in &parts {
                let mut on = catalogue.new_item(on);
                if catalogue.lasts(&on).is_some() {
                    let side = SIDES.iter().position(|side| side == place);
                    let limb = placeholders::armour(&on.kind).and_then(|armour| armour.limb);
                    let worn = worn_by.and_then(|(_, health)| match limb {
                        Some(limb) => Some(health.armour[limb.rules() as usize].holds),
                        None => Some(health.plates[side?].holds),
                    });
                    on.count = worn.unwrap_or(thing.left(on.count));
                    if on.count == 0 {
                        continue;
                    }
                }
                worn_on.push((place.as_str(), on));
            }
            placeholders::fit_all(&mut self.things, id, worn_on, catalogue)?;
            // What suits it with these parts on it.
            let fed_by = self.things.fed_by(id, catalogue);
            if placeholders::usual_magazine(kind).is_some() {
                // Of the same kind as the others that they had, if they had any.
                let mut own = all.iter().filter_map(|thing| {
                    let kind = placeholders::kind(&thing.item).ok()?;
                    fed_by.contains(&kind).then_some((kind, &thing.pattern[..]))
                });
                let first = fed_by.first().map(|first| (*first, &[][..]));
                let (kind, pattern) = own.next().or(first).context("nothing feeds it")?;
                let full = catalogue.new_item(kind);
                let magazine = Item {
                    count: in_gun(thing, full.count),
                    ..full
                };
                let magazine = mixed(magazine, pattern, catalogue)?;
                self.things.set_magazine(id, Some(magazine), catalogue);
            } else if placeholders::weapons().any(|gun| gun == kind) {
                // A launcher with one barrel has no room beside it, and lies there as it is.
                if let Some(holds) = self.things.tube(id, catalogue) {
                    let usual = *fed_by.first().context("nothing feeds it")?;
                    let gun = catalogue.filled(&item, vec![(usual.into(), in_gun(thing, holds))]);
                    let gun = mixed(gun.context("it has no tube")?, &thing.pattern, catalogue)?;
                    self.things.set_loaded(id, gun);
                }
            }
            self.things.make_ready(id, catalogue);
            self.unknown.insert(id);
            self.seen.extend(part.map(|part| (id, part.to_owned())));
        }
        if of.is_some() {
            self.pack_up(catalogue);
        }
        self.things.close_all(catalogue);
        Ok(())
    }

    /// What is found next: first what lies there, then what is in the bags, one after the other. A
    /// bag was looked through when nothing more is found in it, and that takes as long again.
    pub fn next_found(&self) -> Option<Found> {
        let mut unknown = self.unknown.iter().copied();
        let lies = unknown.find(|id| self.things.closed_around(*id).is_none());
        if let Some(id) = lies {
            return Some(Found::Lying(id));
        }
        let bag = self.things.closed().next()?;
        let mut unknown = self.unknown.iter().copied();
        let held = unknown.find(|id| self.things.closed_around(*id) == Some(bag));
        Some(held.map_or(Found::All(bag), Found::Held))
    }

    /// Whoever has a bag on their back had with them what is in it: all that is not seen on them, as
    /// far as there is room.
    fn pack_up(&mut self, catalogue: &Catalogue) {
        let is_seen = |id: Id| self.seen.iter().any(|(seen, _)| *seen == id);
        let is_bag = |item: &Item| {
            let kind = catalogue.kind(item);
            kind.is_some_and(|kind| kind.worn == Some(Worn::Backpack) && kind.holds.is_some())
        };
        let bag = (self.things.things())
            .find(|(id, packed)| is_seen(*id) && is_bag(&packed.item))
            .map(|(id, _)| id);
        let Some(bag) = bag else { return };
        let loose = self.things.things().filter(|(id, p)| {
            let lies = matches!(p.place, Place::Tiles { .. });
            lies && !is_seen(*id)
        });
        let loose: Vec<Id> = loose.map(|(id, _)| id).collect();
        for id in loose {
            // What has no room in it lies beside it.
            let _ = (self.things).lay_down(id, Grid::Inside(bag), catalogue);
        }
    }
}

/// A magazine with these loose rounds in it, from the bottom up and over again, or as it is without
/// any.
fn mixed(item: Item, pattern: &[String], catalogue: &Catalogue) -> Result<Item> {
    let mut layers = Layers::new();
    for round in pattern.iter().cycle().take(item.count.into()) {
        put_on(&mut layers, placeholders::kind(round)?, 1);
    }
    if layers.is_empty() {
        return Ok(item);
    }
    let mixed = catalogue.filled(&item, layers);
    mixed.with_context(|| format!("{}: its pattern does not go in", item.kind))
}

#[cfg(test)]
mod tests {
    use backup_sim::health::Armour;

    use super::*;
    use crate::content::cast::Cast;
    use crate::content::pack::Raid;
    use crate::content::traders::{self, Trader};
    use crate::storage::stash::Locker;

    fn holds(head: u16, torso: u16) -> Health {
        let armour = |holds| Armour { holds, rating: 22 };
        let none = Armour::default();
        Health::new(Health::PERSON, [armour(head), armour(torso), none, none])
    }

    fn body(npc: &Npc, health: &Health, chance: u64) -> Pile {
        let catalogue = placeholders::catalogue().unwrap();
        Pile::body(
            npc,
            (health, [12, npc.grenades(), 0]),
            chance,
            1,
            &catalogue,
        )
        .unwrap()
    }

    fn kinds(pile: &Pile) -> Vec<(String, u16)> {
        let there = pile.things.things();
        let there = there.map(|(_, packed)| (packed.item.kind.clone(), packed.item.count));
        there.collect()
    }

    fn has(pile: &Pile, name: &str) -> Option<Id> {
        let mut things = pile.things.things();
        let kind = format!("placeholder:{name}");
        Some(things.find(|(_, packed)| packed.item.kind == kind)?.0)
    }

    #[test]
    fn there_is_room_on_every_body_for_all_that_it_has() {
        let catalogue = placeholders::catalogue().unwrap();
        let casts = ["factory", "forest", "dam", "moor", "carpathia", "quarry"].map(|id| {
            let raid = Raid::load(id).unwrap();
            Cast::of_raid(&raid, 0, 1).unwrap()
        });
        // Not each of them is in every raid.
        let is_elite = |id: &str| id.starts_with("elite_");
        let elite = Raid::load("moor").unwrap().elite.unwrap().of;
        let elite = elite.iter().map(|one| one.is.trim_start_matches("core:"));
        let elite: Vec<_> = elite.map(|id| Npc::load(id).unwrap()).collect();
        let others = || casts.iter().flat_map(|cast| &cast.npcs);
        let others = || others().filter(|npc| !is_elite(&npc.id));
        let npcs = || others().chain(&elite);
        let ids: BTreeSet<_> = npcs().map(|npc| npc.id.as_str()).collect();
        let all = [
            "bandit_a",
            "bandit_b",
            "bandit_c",
            "bandit_d",
            "bandit_e",
            "breaker_a",
            "dean",
            "elite_raider_giselle",
            "elite_raider_hyna",
            "elite_raider_mk4",
            "elite_raider_mk7",
            "elite_raider_saba",
            "engineer",
            "engineer_guard_giselle",
            "engineer_guard_mk4",
            "engineer_guard_mk7",
            "engineer_guard_saba",
            "breaker_guard_giselle",
            "breaker_guard_hyna",
            "breaker_guard_mk4",
            "breaker_guard_saba",
            "gunner_b",
            "gunner_guard_giselle",
            "gunner_guard_hyna",
            "gunner_guard_mk4",
            "gunner_guard_mk7",
            "rick_guard_k47",
            "rick_guard_k74",
            "rick_guard_shaft",
            "hind",
            "hunter",
            "hunter_quiet",
            "hunter_b",
            "raw_tank",
            "raw_tank_guard_c11",
            "raw_tank_guard_mk4",
            "raw_tank_guard_mk7",
            "raw_tank_guard_saba",
            "raider_a",
            "raider_b",
            "raider_c",
            "raider_d",
            "raider_e",
            "raider_close",
            "raider_quiet",
            "raider_f",
            "raider_owl",
            "raider_owl_b",
            "rick",
            "sniper",
            "solenya_a",
            "solenya_b",
            "solenya_c",
            "solenya_d",
            "stag",
            "ugv_mast",
            "ugv_ram",
            "ugv_saw",
            "welder",
            "worker_a",
            "worker_b",
        ];
        assert_eq!(ids, BTreeSet::from(all));
        for npc in npcs() {
            let (all, health) = (npc.clone().with_everything(), holds(1, 1));
            let there = kinds(&body(&all, &health, 0)).len();
            // Whatever is in its file, there are more rows, and no raid ends for that.
            let things: Vec<_> = all.things().collect();
            let has = Has {
                loot: things.repeat(8),
                all: things,
                of: Some((&all, &health)),
                chance: 0,
                left: 0,
                launched: 0,
            };
            let mut pile = Pile::empty("", 1);
            pile.fill(&has, &catalogue).unwrap();
            assert_eq!(kinds(&pile).len(), 8 * there, "{}", npc.id);
        }
    }

    /// Whatever a boss of a map and those with him wear, hold and carry is on their bodies each time, and there is
    /// room for it.
    #[test]
    fn all_that_a_boss_and_his_guards_have_is_found_on_them() {
        let catalogue = placeholders::catalogue().unwrap();
        for id in ["factory", "forest", "dam", "moor", "carpathia", "quarry"] {
            let raid = Raid::load(id).unwrap();
            let Some(boss) = raid.boss else { continue };
            let with = boss.with.iter().flat_map(|with| &with.of);
            let mut sums = [0; 2];
            for id in std::iter::once(&boss.who).chain(with) {
                let npc = Npc::load(id.trim_start_matches("core:")).unwrap();
                let all: Vec<_> = npc.things().collect();
                for chance in 0..30 {
                    assert_eq!(npc.loot(chance).count(), all.len(), "{id}");
                }
                let npc_has = Has {
                    loot: all.clone(),
                    all: all.clone(),
                    of: Some((&npc, &holds(70, 80))),
                    left: 30,
                    launched: 0,
                    chance: 1,
                };
                let mut pile = Pile::empty("", 1);
                pile.fill(&npc_has, &catalogue).unwrap();
                for thing in &all {
                    let kind = placeholders::kind(&thing.item).unwrap();
                    // A magazine that is filled with one kind of round is a kind of its own.
                    let filled = format!("{kind}_");
                    let is_filled = |it: &str| !thing.pattern.is_empty() && it.starts_with(&filled);
                    let is_it = |(it, _): &(String, u16)| it == kind || is_filled(it);
                    let wanted = all.iter().filter(|other| other.item == thing.item).count();
                    let there = kinds(&pile).into_iter().filter(is_it).count();
                    assert!(
                        there >= wanted,
                        "{id}: {} is {there} times on it",
                        thing.item
                    );
                }
                let value = |(_, packed): (_, &backup_sim::stash::Packed)| {
                    let value = catalogue.value(&packed.item);
                    let takes = |one: &&Trader| one.takes.contains(packed.item.kind.as_str());
                    let pays = traders::all().iter().filter(takes).map(|one| one.pays);
                    let pays = u32::from(pays.max().unwrap());
                    [value, value * pays / 100]
                };
                let one = pile.things.things().map(value);
                let one = one.fold([0; 2], |sum, v| [sum[0] + v[0], sum[1] + v[1]]);
                println!("{id}: worth {}, sold for {}", one[0], one[1]);
                sums = [sums[0] + one[0], sums[1] + one[1]];
            }
            println!("{}: all of them {}, sold for {}", raid.id, sums[0], sums[1]);
        }
    }

    /// Each thing that may be in one is in there once, alone: one that cannot be put there would
    /// end the raid for whoever opens it.
    #[test]
    fn whatever_may_be_in_a_container_can_be_found_in_it() {
        let catalogue = placeholders::catalogue().unwrap();
        let folder = crate::config::paths::core_pack()
            .unwrap()
            .join("containers");
        let files = std::fs::read_dir(folder).unwrap();
        let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
        let ids: Vec<_> = names
            .filter_map(|name| Some(name.strip_suffix(".json")?.to_owned()))
            .collect();
        assert!(ids.len() > 5, "{ids:?}");
        for id in ids {
            let one = Container::load(&id).unwrap();
            for thing in &one.things {
                let has = Has {
                    loot: vec![thing],
                    all: Vec::new(),
                    of: None,
                    left: 30,
                    launched: 0,
                    chance: 1,
                };
                let mut pile = Pile::empty("", 1);
                pile.fill(&has, &catalogue)
                    .unwrap_or_else(|why| panic!("{id}, {}: {why:#}", thing.item));
                assert!(!kinds(&pile).is_empty(), "{id}, {}", thing.item);
            }
        }
    }

    /// However much there is by chance, it is no mistake, and the same for the same raid.
    #[test]
    fn a_container_has_what_there_is_room_for() {
        let catalogue = placeholders::catalogue().unwrap();
        for id in ["car", "van", "lorry"] {
            let one = Container::load(id).unwrap();
            let filled = |chance| {
                let pile = Pile::container(&one, chance, 1, &catalogue).unwrap();
                assert!(pile.seen.is_empty(), "it has no model that shows it");
                kinds(&pile)
            };
            let all: BTreeSet<_> = (0..400).map(filled).collect();
            assert!(all.contains(&Vec::new()) && all.len() > 8, "{id}");
            assert_eq!(filled(5), filled(5));
            // Even with all of it, and then the rest is left out.
            let things: Vec<_> = one.things.iter().chain(&one.things).collect();
            let has = Has {
                loot: things.clone(),
                all: things,
                of: None,
                left: 0,
                launched: 0,
                chance: 1,
            };
            let mut pile = Pile::empty("", 1);
            pile.fill(&has, &catalogue).unwrap();
            assert!(kinds(&pile).len() > 8, "{id}");
        }
    }

    #[test]
    fn somebody_new_with_the_same_number_has_things_of_their_own() {
        let npc = Npc::load("hunter").unwrap();
        let of = |before| kinds(&body(&npc, &holds(0, 0), Npc::chance((152, before), 3)));
        let all: BTreeSet<_> = (0..6).map(of).collect();
        assert!(all.len() > 1, "not all the same");
        assert!(all.iter().all(|there| !there.is_empty()));
        // The first with a number has what it always had.
        assert_eq!(Npc::chance((3, 0), 7), 7 ^ 3 << 32);
    }

    /// It fired the last ones, and the others are there in the same order.
    #[test]
    fn what_a_hunter_did_not_fire_is_in_the_gun() {
        let npc = Npc::load("hunter").unwrap().with_everything();
        let there = body(&npc, &holds(9, 9), 0);
        let catalogue = placeholders::catalogue().unwrap();
        let gun = has(&there, "mk4").unwrap();
        let chamber = there.things.get(gun).unwrap().item.chamber.clone();
        assert_eq!(chamber.as_deref(), Some("placeholder:5_56_tracer"));
        let (_, magazine) = there.things.magazine_in(gun, &catalogue).unwrap();
        assert_eq!(magazine.count, 11, "and one is ready to fire");
        let layers = catalogue.layers(magazine);
        let third = [("placeholder:5_56", 2), ("placeholder:5_56_tracer", 1)];
        let third = third.map(|(kind, many)| (kind.to_owned(), many));
        assert_eq!(layers, vec![third; 4].concat()[..7]);
    }

    #[test]
    fn armour_is_as_it_was_on_them_and_broken_it_is_not_there() {
        let npc = Npc::load("bandit_a").unwrap().with_everything();
        let there = body(&npc, &holds(0, 45), 0);
        assert_eq!(has(&there, "helmet"), None);
        let vest = there.things.get(has(&there, "vest").unwrap()).unwrap();
        assert_eq!(vest.item.count, 45);
        assert!(there.seen.iter().any(|(_, part)| part == "vest"));
    }

    #[test]
    fn raiders_have_guns_with_everything_on_them() {
        for (id, gun) in [
            ("raider_a", "smg9"),
            ("raider_b", "smg9"),
            ("elite_raider_giselle", "giselle"),
            ("elite_raider_hyna", "hyna"),
            ("elite_raider_mk4", "mk4"),
            ("elite_raider_mk7", "mk7"),
            ("elite_raider_saba", "saba"),
        ] {
            let npc = Npc::load(id).unwrap().with_everything();
            let there = body(&npc, &holds(9, 9), 0);
            let gun = has(&there, gun).unwrap();
            let mut model = Locker::unsaved().unwrap();
            model.stash = there.things;
            // Once it lies there each part is in a slot, which is where it was before.
            let mut there = model.gun(gun).unwrap();
            there.slots.clear();
            assert_eq!(there, npc.gun().unwrap().unwrap());
        }
    }

    #[test]
    fn a_breaker_always_leaves_his_hammer_and_it_can_be_carried_like_a_gun() {
        for id in ["breaker_a", "breaker_b"] {
            let npc = Npc::load(id).unwrap();
            for seed in 0..12 {
                let there = body(&npc, &holds(9, 9), seed);
                let hammer = has(&there, "breakers_hammer").unwrap();
                let mut model = Locker::unsaved().unwrap();
                model.stash = there.things;
                let own = model.gun(hammer).unwrap();
                assert!(own.is_swung().unwrap() && npc.gun().unwrap() == Some(own));
            }
            assert!(npc.fires().unwrap().is_none(), "he shoots with nothing");
        }
    }

    /// The launcher is there, and what it fired is not.
    #[test]
    fn whoever_had_a_launcher_leaves_it_with_the_rounds_that_are_left() {
        let fields = serde_json::json!({
            "equipped": {"item": "core:mkgl", "loot": 100},
            "inventory": [{"item": "core:40mm_he", "loot": 100, "count": [4, 4]}, {"item": "core:40mm_he", "loot": 100, "count": [2, 2]}],
            "launches": {"round": "core:40mm_he", "from": 15, "to": 60, "wind_up_ms": 1500, "every_ms": 4000},
            "attack": {"reach": 1.6, "wind_up_ms": 500, "recover_ms": 900, "damage": 20, "penetration": 5},
        });
        let npc = Npc::made_up("raider_b", fields).unwrap();
        let catalogue = placeholders::catalogue().unwrap();
        for (launched, left) in [(0, 6), (1, 5), (5, 1), (6, 0)] {
            let own = (&holds(9, 9), [0, 0, launched]);
            let pile = Pile::body(&npc, own, 1, 1, &catalogue).unwrap();
            assert!(has(&pile, "mkgl").is_some());
            let there = || pile.things.things().map(|(_, packed)| &packed.item);
            let loose = there().filter(|item| item.kind == "placeholder:40mm_he");
            let inside = there().flat_map(|item| catalogue.layers(item));
            let inside = inside.map(|(_, many)| many);
            let all = loose.map(|item| item.count).sum::<u16>() + inside.sum::<u16>();
            assert_eq!(all, left, "after {launched}");
        }
    }

    #[test]
    fn a_raider_now_and_then_has_a_saba_and_there_is_room_for_all_of_it() {
        let npc = Npc::load("raider_a").unwrap();
        let has_one = |seed: &u64| npc.loot(*seed).any(|thing| thing.item == "core:saba");
        let with = (0..1000).filter(has_one).count();
        assert!((20..120).contains(&with), "{with} of 1000");
        let there = body(&npc.with_everything(), &holds(9, 9), 0);
        assert!(has(&there, "saba").is_some() && has(&there, "saba_magazine").is_some());
    }
}
