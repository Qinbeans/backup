//! A raid with a store, and what its players see of that.

mod alone;
mod doubling;
mod lying;

use std::collections::{BTreeMap, BTreeSet};

use backup_sim::STEP_RATE;
use backup_sim::character::Stats;
use backup_sim::health::Limb;
use backup_sim::level::Container as Car;
use backup_sim::level::rooms::test_room;
use backup_sim::protocol::{Command, Commands};
use backup_sim::raid::{Flood, Raid};
use backup_sim::stash::{Catalogue, Grid, Id, Item, Place, Slot, Stash};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::messages::MOST_ASKED;
use super::*;
use crate::content::cast::Cast;
use crate::content::looks::Looks;
use crate::content::placeholders;
use crate::online::book;
use crate::online::things::Contents;
use crate::storage::keeping::{ROOM, WEAPONS};
use crate::storage::stash::Locker;

/// Away from the wall behind them, for which they would have to lift their guns.
fn ahead() -> Command {
    Command {
        yaw: Turn::from_degrees(180.0),
        ..Command::default()
    }
}

const FLOOR: Vec3 = Vec3::new(4.0, 0.5, 4.0);

/// Where a player is, beside the others.
fn stands(who: u8) -> Vec3 {
    let [x, z] = [who % 2, who / 2].map(|n| f32::from(n) * 0.7);
    FLOOR + Vec3::new(x, 0.0, -z)
}

type Seen = (Where, Stash, BTreeSet<Id>);

/// A raid that is run here, and what its players see of the things in it.
struct World {
    catalogue: Catalogue,
    store: Store,
    raid: Raid,
    /// The number of the last thing that each asked for.
    last: [u32; 4],
    /// As their games show it: what they did is done at once, and put right when it is told.
    seen: [Option<Seen>; 4],
    told: Answers,
}

fn kind(name: &str) -> String {
    format!("placeholder:{name}")
}

/// Somebody with a gun and everything that belongs to it, and these in the backpack.
pub fn pack(gun: &str, more: &[&str]) -> Locker {
    let mut pack = Locker::unsaved().unwrap();
    pack.stash = Stash::new(ROOM);
    let Locker {
        stash, catalogue, ..
    } = &mut pack;
    for (thing, slot) in [
        (gun, WEAPONS[0]),
        ("vest", Slot::Vest),
        ("backpack", Slot::Backpack),
    ] {
        let item = catalogue.new_item(&kind(thing));
        let id = stash.add(item, Place::Worn(slot), catalogue).unwrap();
        placeholders::fit_usual(stash, id, catalogue).unwrap();
    }
    for thing in more {
        let item = catalogue.new_item(&kind(thing));
        stash
            .add_anywhere(&item, Grid::Backpack, catalogue)
            .unwrap();
    }
    pack
}

impl World {
    /// All of them stand together, beside a car.
    fn new(packs: Vec<Locker>) -> Self {
        let mut level = test_room(1);
        level.spawn = FLOOR;
        let beside = FLOOR + Vec3::new(2.0, 0.0, 0.0);
        level
            .containers
            .push(Car::new("car", beside, [1.0, 1.0], Turn(0)));
        let many = packs.len() as u8;
        let packs = (0u8..).zip(packs);
        let packs: Vec<_> = packs
            .map(|(who, pack)| Store::numbered(who, pack))
            .collect();
        let loadout = |pack| book::loadout(pack, Stats::default()).unwrap();
        let mut raid = Raid::new(level, 1, &loadout(&packs[0]));
        for pack in &packs[1..] {
            raid = raid.with_player(&loadout(pack));
        }
        let cast = Cast::new(1, &["raider_a".into()]).unwrap();
        let mut store = Store::new(7, Some(cast), raid.level()).unwrap();
        for (who, pack) in (0u8..).zip(packs) {
            store.enter(who, pack, Looks::default()).unwrap();
            raid.put_player(who, stands(who));
        }
        let mut world = Self {
            catalogue: placeholders::catalogue().unwrap(),
            store,
            raid,
            last: [0; 4],
            seen: [const { None }; 4],
            told: Answers::new(),
        };
        // From then on it is written down which round of each is ready to fire.
        (0..many).for_each(|who| world.ask(who, [Ask::Close]));
        world
    }

    /// With an enemy whom the first player has shot. After a while there is a way out.
    fn with_a_body(mut self) -> Self {
        self.wait(60);
        let cast = Cast::new(1, &["raider_a".into()]).unwrap();
        let kinds = cast.kinds().unwrap();
        let ahead = FLOOR + Vec3::new(0.0, 0.0, 3.0);
        let raid = self.raid.with_enemy_at(kinds[0], ahead, Turn(0));
        let flood = Flood {
            who: vec![kinds[0]],
            every: STEP_RATE * 10,
        };
        let raid = raid.with_flood(flood, STEP_RATE * 60);
        self.raid = Limb::ALL
            .into_iter()
            .fold(raid, |raid, limb| raid.with_hurt_enemies(limb, 1));
        for step in 0..200 {
            let now = self.raid.state();
            let Some(enemy) = now.enemies[0].filter(|enemy| !enemy.is_dead()) else {
                break;
            };
            let to = enemy.middle() - now.players[0].eye();
            let command = Command {
                yaw: Turn::from_degrees(to.x.atan2(-to.z).to_degrees()),
                pitch: Turn::from_degrees(to.y.atan2(to.x.hypot(to.z)).to_degrees()),
                fire: step % 20 == 10,
                ..Command::default()
            };
            self.raid.step(&command);
        }
        assert!(self.raid.state().enemies[0].unwrap().is_dead());
        self.raid.put_enemy(0, FLOOR);
        self.wait(70);
        self
    }

    fn hears(&mut self, answers: Answers) {
        for (who, answer) in &answers {
            let who = usize::from(who.unwrap_or(0));
            match answer {
                Answer::Laid(laid) => {
                    let unknown = laid.unknown.iter().copied().collect();
                    self.seen[who] = Some((laid.at, laid.stash(), unknown));
                }
                Answer::Closed(_) => self.seen[who] = None,
                Answer::Found(id) => {
                    let (.., unknown) = self.seen[who].as_mut().unwrap();
                    assert!(unknown.remove(id));
                }
                _ => {}
            }
        }
        self.told.extend(answers);
        self.check();
    }

    fn ask(&mut self, who: u8, asks: impl IntoIterator<Item = Ask>) {
        let last = &mut self.last[usize::from(who)];
        let asks = asks.into_iter().map(|ask| {
            *last += 1;
            (*last, ask)
        });
        let asks: Vec<_> = asks.collect();
        for (_, ask) in &asks {
            let seen = &mut self.seen[usize::from(who)];
            match (ask, seen) {
                (Ask::Do(deed), Some((_, stash, unknown))) => {
                    let _ = deed.carry_out(unknown, stash, &self.catalogue);
                    stash.keep_unknown(unknown);
                }
                (Ask::Close, seen) => *seen = None,
                _ => {}
            }
        }
        let answers = self.store.hear(who, &asks, &mut self.raid).unwrap();
        self.hears(answers);
    }

    fn wait(&mut self, steps: usize) {
        self.does(ahead(), steps);
    }

    /// The first does this for so many steps, and the others stand there.
    fn does(&mut self, command: Command, steps: usize) {
        let mut commands = [Some(ahead()); 4];
        commands[0] = Some(command);
        for _ in 0..steps {
            self.raid.step_all(&Commands::from(commands));
            let answers = self.store.step(&mut self.raid).unwrap();
            self.hears(answers);
        }
    }

    /// Each has a number of its own and a place of its own.
    fn check(&self) {
        let all = self.store.everything();
        let ids: BTreeSet<Id> = all.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids.len(), all.len());
        for who in 0u8..4 {
            let real = self.store.open(who);
            let seen = self.seen[usize::from(who)].as_ref();
            assert_eq!(real, seen.map(|(at, ..)| *at));
        }
    }

    /// What each of them sees is what there is.
    fn compare(&mut self) {
        for who in 0u8..4 {
            let real = self.store.sees(who);
            let Some((real, unknown)) = real else {
                continue;
            };
            let (_, stash, seen) = self.seen[usize::from(who)].as_ref().unwrap();
            let things = |stash: &Stash| -> BTreeMap<_, _> {
                stash.things().map(|(id, p)| (id, p.clone())).collect()
            };
            assert_eq!((things(stash), seen), (things(&real), &unknown), "{who}");
            assert_eq!(stash.next(), real.next());
        }
    }

    /// Whoever carries a gun or has one in front of them, everything on it can be there.
    fn has_only_real_guns(&mut self) {
        for who in 0u8..4 {
            let pack = self.store.pack(who).map(|pack| pack.stash.clone());
            let seen = self.store.sees(who).map(|(stash, _)| stash);
            for stash in pack.into_iter().chain(seen) {
                for (id, packed) in stash.things() {
                    let sound = stash.is_sound(id, &self.catalogue);
                    assert_eq!(sound, Ok(()), "{}", packed.item.kind);
                }
            }
        }
    }

    /// How much there is of everything, wherever it is.
    fn whole(&self) -> Contents {
        let mut all = Contents::default();
        for (_, item) in self.store.everything() {
            all.add_item(&item);
        }
        all
    }

    /// How many rounds there are, loose, in magazines, in tubes and in chambers.
    fn rounds(&self) -> i64 {
        let all = self.store.everything().into_iter().map(|(_, item)| {
            let is_loaded = placeholders::loads(&item.kind).is_some();
            let count = if is_loaded || self.catalogue.has_tube(&item) {
                item.count
            } else {
                0
            };
            i64::from(count) + i64::from(item.chamber.is_some())
        });
        all.sum()
    }

    /// What this player has of a kind, or sees in front of them.
    fn find(&self, who: u8, name: &str, there: bool) -> Option<Id> {
        let stash = match &self.seen[usize::from(who)] {
            Some((_, stash, _)) => stash.clone(),
            None => self.store.pack(who).unwrap().stash.clone(),
        };
        let mut things = stash.things();
        let found = things.find(|(id, packed)| {
            let (_, under) = stash.outermost(*id).unwrap();
            packed.item.kind == kind(name) && backup_sim::stash::lies_there(under) == there
        });
        found.map(|(id, _)| id)
    }

    fn has(&self, who: u8, name: &str) -> Id {
        self.find(who, name, false)
            .unwrap_or_else(|| panic!("{who} has no {name}"))
    }

    fn sees(&self, who: u8, name: &str) -> Id {
        self.find(who, name, true)
            .unwrap_or_else(|| panic!("{who} sees no {name}"))
    }

    /// The first player is dead from now on.
    fn kill_the_first(&mut self) {
        let raid = std::mem::replace(
            &mut self.raid,
            Raid::new(test_room(1), 1, &Default::default()),
        );
        self.raid = raid.with_hurt(Limb::Head, 0);
    }

    fn weapon(&self, who: u8, place: u8) -> Option<u16> {
        let hands = &self.raid.state().players[who].hands;
        let loaded = hands.loaded(place)?;
        let magazine = loaded.magazine.map_or(0, |magazine| magazine.rounds);
        Some(u16::from(magazine) + u16::from(loaded.chambered))
    }
}

/// Two pistols, and a bandage that the first has.
fn two() -> World {
    World::new(vec![pack("g9", &["bandage"]), pack("g9", &[])])
}
