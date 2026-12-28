//! Somebody who plays a raid in the factory by themselves, without a window.

use backup::content::cast::Cast;
use backup::content::placeholders;
use backup::online::book::{self, Core, Place};
use backup::storage::stash::{Locker, Stock};
use backup_recording::{Book, Recorded};
use backup_sim::STEP_RATE;
use backup_sim::character::Stats;
use backup_sim::level::{Level, Paths};
use backup_sim::player::{BODY, Loadout};
use backup_sim::protocol::Command;
use backup_sim::raid::Raid;
use backup_sim::stash::{Grid, Item, Packed, Place as At, Slot, Stash};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

pub struct Player {
    pub raid: Recorded,
    pub pack: Locker,
    pub cast: Cast,
    chance: u64,
    paths: Paths,
    level: Level,
    searched: Vec<u8>,
}

/// Somebody with a good gun, armour, and much to fire.
pub fn armed() -> Locker {
    let mut locker = Locker::unsaved().unwrap();
    let catalogue = locker.catalogue.clone();
    let stash = &mut locker.stash;
    let loose = |stash: &Stash, kind: &str| {
        let is_it = |p: &Packed| p.item.kind == kind && !matches!(p.place, At::Fitted { .. });
        stash.things().find(|(_, p)| is_it(p)).unwrap().0
    };
    // Of the free kit only the pistol. What is in the pockets goes before what they are on.
    for kind in ["placeholder:g9_magazine", "placeholder:small_vest"] {
        let id = loose(stash, kind);
        stash.throw_away(id, &catalogue).unwrap();
    }
    let pistol = loose(stash, "placeholder:g9");
    let second = At::Worn(Slot::SecondWeapon);
    stash.put(pistol, second, &catalogue).unwrap();
    for (kind, slot) in [
        ("smg9", Slot::FirstWeapon),
        ("backpack", Slot::Backpack),
        ("combat_helmet", Slot::Helmet),
        ("plate_carrier", Slot::Vest),
    ] {
        let kind = format!("placeholder:{kind}");
        let item = catalogue.new_item(&kind);
        let id = stash.add(item, At::Worn(slot), &catalogue).unwrap();
        for (place, on) in placeholders::comes_with(&kind).unwrap() {
            placeholders::fit(stash, id, &place, on, &catalogue).unwrap();
        }
        // Set in another way than a new one.
        if slot == Slot::FirstWeapon {
            stash.set_dials(id, [1, 0, 1]);
        }
    }
    for (kind, many) in [("smg9_magazine", 4), ("bandage", 3)] {
        let item = catalogue.new_item(&format!("placeholder:{kind}"));
        for _ in 0..many {
            let added = stash.add_anywhere(&item, Grid::Backpack, &catalogue);
            added.unwrap();
        }
    }
    locker
}

impl Player {
    pub fn new(core: &Core, seed: u64, chance: u64, pack: Locker) -> Self {
        let raid = Place {
            map: "factory",
            seed,
            chance,
        };
        let begin = book::begin(core.pack(), raid, &pack, Stats::default()).unwrap();
        let weapons =
            [0, 1].map(|i: usize| begin.guns[i].as_ref().map(|g| core.weapon(g).unwrap()));
        let mut armed = begin.clone();
        armed.loadout = Loadout {
            weapons,
            ..begin.loadout
        };
        let raid: Raid = core.raid(&armed).unwrap();
        let level = raid.level().clone();
        Self {
            raid: Recorded::new(raid, Some(&begin)),
            pack,
            cast: core.cast(&begin).unwrap(),
            chance,
            paths: Paths::new(&level, BODY),
            level,
            searched: Vec::new(),
        }
    }

    pub fn is_over(&self) -> bool {
        self.raid.is_over() || self.raid.snapshot().player.health.is_dead()
    }

    /// One step of a fight, or on the way to somewhere if nobody is to be seen.
    pub fn step(&mut self, goal: Option<Vec3>) {
        let now = self.raid.snapshot();
        let (eye, at) = (now.player.eye(), now.player.position);
        let seen = now
            .enemies
            .iter()
            .flatten()
            .filter(|enemy| !enemy.is_dead());
        let chests = seen.map(|enemy| enemy.position + Vec3::new(0.0, 1.2, 0.0));
        let chests = chests.filter(|chest| self.level.is_open(eye, *chest));
        let away = |to: &Vec3| (*to - eye).length();
        let nearest = chests.min_by(|a, b| away(a).total_cmp(&away(b)));
        let mut command = Command {
            // Not on safe, and the trigger is pulled anew each time.
            fire: nearest.is_some() && now.step % 8 < 4,
            aiming: nearest.is_some(),
            adjust: now.step % 400 < 4,
            reload: nearest.is_none() && now.step % 120 < 5 && goal.is_none(),
            ..Command::default()
        };
        if let Some(chest) = nearest {
            let to = chest - eye;
            command.yaw = Turn::towards(to.x, to.z).unwrap_or_default();
            let flat = (to.x * to.x + to.z * to.z).sqrt();
            let pitch = Turn::towards(to.y, -flat).unwrap_or_default();
            command.pitch = pitch;
        } else if let Some(goal) = goal {
            let next = self.paths.next(&self.level, at, goal).unwrap_or(goal);
            let to = next - at;
            command.yaw = Turn::towards(to.x, to.z).unwrap_or_default();
            command.forward = 1;
            command.sprint = (goal - at).length() > 3.0;
        }
        self.raid.step(&command);
    }

    /// Fight for at most so many seconds, until there is a way out.
    pub fn fight(&mut self, seconds: u32) {
        for _ in 0..seconds * STEP_RATE {
            if self.is_over() || self.raid.snapshot().portal.is_some() {
                return;
            }
            self.step(None);
        }
    }

    /// Go somewhere. Returns whether they got there.
    pub fn go(&mut self, to: Vec3, near: f32) -> bool {
        for _ in 0..40 * STEP_RATE {
            if self.is_over() {
                return false;
            }
            if (self.raid.snapshot().player.position - to).length() < near {
                return true;
            }
            self.step(Some(to));
        }
        false
    }

    /// Search the nearest body that has not been, and take what there is room for. Returns
    /// what was taken.
    pub fn loot(&mut self) -> Vec<String> {
        let now = self.raid.snapshot();
        let at = now.player.position;
        let bodies = (0u8..).zip(&now.enemies);
        let bodies = bodies.filter_map(|(who, enemy)| Some((who, enemy.as_ref()?.position)));
        let new = bodies.filter(|(who, _)| !self.searched.contains(who));
        let nearest =
            new.min_by(|(_, a), (_, b)| (*a - at).length().total_cmp(&(*b - at).length()));
        let Some((who, place)) = nearest else {
            return Vec::new();
        };
        self.searched.push(who);
        if !self.go(place, 1.5) {
            return Vec::new();
        }
        for _ in 0..70 {
            self.step(None);
        }
        self.raid.search(Some(who));
        let npc = self.cast.npc(who.into()).clone();
        let loot = npc.loot(self.chance ^ u64::from(who) << 32);
        let mut taken = Vec::new();
        for thing in loot {
            // It takes a moment to find each.
            for _ in 0..50 {
                self.raid.step(&Command::default());
            }
            let kind = placeholders::kind(&thing.item).unwrap();
            let Locker {
                stash, catalogue, ..
            } = &mut self.pack;
            let new = catalogue.new_item(kind);
            let count = if new.count > 0 {
                thing.count(new.count, 1)
            } else {
                0
            };
            let item = Item { count, ..new };
            if let Ok(id) = stash.add_anywhere(&item, Grid::Backpack, catalogue) {
                for (place, on) in placeholders::comes_with(kind).unwrap() {
                    placeholders::fit(stash, id, &place, on, catalogue).unwrap();
                }
                taken.push(kind.to_owned());
            }
        }
        self.restock();
        self.raid.close();
        taken
    }

    /// Tell the rules what there is now.
    fn restock(&mut self) {
        let hands = self.raid.snapshot().player.hands;
        let Stock { magazines, shells } = self.pack.stock().unwrap();
        let used = |id| hands.magazines().iter().find(|m| m.id == id);
        let magazines = magazines.into_iter().map(|m| used(m.id).unwrap_or(m));
        let inside = [0, 1].map(|weapon| hands.loaded(weapon)?.magazine);
        self.raid.restock(magazines.collect(), shells, inside);
        self.raid.burden(self.pack.grams());
    }
}
