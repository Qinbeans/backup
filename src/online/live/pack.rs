//! What somebody has with them in a raid that the server runs. Both sides make it from the same
//! things, so that everything has the same number on both.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use backup_sim::character::Stats;
use backup_sim::health::{Health, Medicine};
use backup_sim::player::{Hands, Loadout};
use backup_sim::stash::{Id, Place};

use crate::content::appearance::Appearance;
use crate::content::kit::Gun;
use crate::content::looks::Looks;
use crate::content::placeholders;
use crate::online::book::{self, Place as Raid};
use crate::online::live::Mate;
use crate::online::things::{Thing, stash, things};
use crate::storage::keeping::{self, Kinds, ROOM, weapons};
use crate::storage::stash::{Guard, Locker};

/// What another player looks like when it begins, whatever their game says of it.
pub fn appearance(mate: &Mate) -> Result<Appearance> {
    let name = |number: usize| mate.looks.get(number).map_or("", String::as_str);
    let looks = Looks::named([name(0), name(1), name(2), name(3)]);
    let pack = packed(&mate.worn)?;
    Ok(Appearance::new(pack.outfit(looks), pack.kit().weapons))
}

/// These things, as they are taken along.
pub fn packed(taken: &[Thing]) -> Result<Locker> {
    let mut all = Locker::unsaved()?;
    all.stash = stash(taken, &BTreeSet::new(), &all.catalogue)?;
    all.taken_along(ROOM)
}

/// What the server knows of the things of somebody who is in a raid.
pub struct Pack {
    locker: Locker,
    kinds: Kinds,
    weapons: [Option<(Id, Gun)>; 2],
    flips: [bool; 2],
    guards: Vec<(Id, Guard)>,
    /// How many of each kind they came with.
    brought: BTreeMap<String, usize>,
}

impl Pack {
    pub fn new(taken: &[Thing]) -> Result<Self> {
        let locker = packed(taken)?;
        let weapons = weapons(&locker);
        Ok(Self {
            kinds: Kinds::load()?,
            flips: [0, 1].map(|i: usize| weapons[i].as_ref().is_some_and(|(_, gun)| gun.flipped)),
            weapons,
            guards: locker.guards(),
            brought: locker.carried(),
            locker,
        })
    }

    /// With what they go into a raid.
    pub fn loadout(&self, raid: Raid, stats: Stats) -> Result<Loadout> {
        Ok(book::begin(0, raid, &self.locker, stats)?.loadout)
    }

    /// Something of this kind that helps somebody who is hurt, if they have one that they carry.
    pub fn medicine(&self, kind: &str) -> Option<(Id, Medicine)> {
        let medicine = placeholders::medicine(kind)?.rules();
        let mut there = self.locker.stash.things();
        let (id, _) = there.find(|(_, packed)| {
            packed.item.kind == kind && matches!(packed.place, Place::Tiles { .. })
        })?;
        Some((id, medicine))
    }

    /// There is none of it any more.
    pub fn used_up(&mut self, id: Id) {
        // It was there a moment ago.
        let _ = self.locker.stash.use_up(id, &self.locker.catalogue);
    }

    /// What they come home with, and how many of those things they did not have before.
    pub fn home(mut self, hands: &Hands, health: &Health) -> Result<(Vec<Thing>, usize)> {
        self.locker.wear_down(&self.guards, health);
        let guns = (&mut self.weapons, &mut self.flips);
        keeping::count(&mut self.locker, &self.kinds, guns, hands);
        keeping::take_in(&mut self.locker, &self.kinds, hands);
        for (weapon, worn) in (0u8..).zip(&self.weapons) {
            if let (Some((gun, _)), Some(loaded)) = (worn, hands.loaded(weapon)) {
                keeping::make_safe(&mut self.locker, &self.kinds, *gun, &loaded);
            }
        }
        let new = self.locker.carried().into_iter().map(|(kind, now)| {
            let before = self.brought.get(&kind).copied().unwrap_or(0);
            now.saturating_sub(before)
        });
        let new = new.sum();
        let home = things(&self.locker, Place::goes_along);
        // Whatever comes home has to be something that can be there.
        packed(&home).context("nobody can carry this")?;
        Ok((home, new))
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::character::Character;
    use backup_sim::player::Player;

    use super::*;
    use crate::content::maps;

    #[test]
    fn whoever_does_nothing_comes_home_with_the_same() {
        let locker = Locker::dressed();
        let taken = things(&locker, Place::goes_along);
        let raid = Raid {
            map: "factory",
            seed: 1,
            chance: 2,
        };
        let pack = Pack::new(&taken).unwrap();
        let stats = Character::default().stats();
        let loadout = pack.loadout(raid, stats).unwrap();
        let level = maps::open().unwrap()[0].build(1).unwrap();
        let player = Player::new(&level, &loadout);
        assert!(pack.medicine("placeholder:helmet").is_none());
        let (mut home, new) = pack.home(&player.hands, &player.health).unwrap();
        let mut taken = taken;
        home.sort();
        taken.sort();
        assert_eq!((home, new), (taken, 0));
    }
}
