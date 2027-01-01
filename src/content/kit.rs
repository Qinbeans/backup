//! What somebody takes into a raid, by its names in the core pack.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use anyhow::{Context, Result};
use backup_sim::player::{KINDS, Loadout, Magazines, Weapon};

use super::looks::Looks;
use super::models::Shape;
use super::pack::{self, Changes, Protection};
use super::placeholders;
use crate::render::voxel::VOXEL;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    pub weapons: [Option<Gun>; 2],
    /// By their ids, and that of the round in each. All are full.
    pub magazines: Vec<(&'static str, &'static str)>,
    /// The ids of what lies on one tile each.
    pub shells: Vec<&'static str>,
    pub armour: Protection,
    /// That of what is worn on the hands.
    pub gloves: Option<&'static str>,
    /// That of what is on the helmet, before the eyes.
    pub goggles: Option<&'static str>,
    /// What they look like, which the rules do not have to know.
    pub looks: Looks,
}

/// A gun and what is on it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Gun {
    /// In the core pack.
    pub folder: &'static str,
    /// The folder of what is fitted at each named place.
    pub fitted: BTreeMap<String, &'static str>,
    /// In which slot of its rail something is, by its place. Without that it is where the place is.
    pub slots: BTreeMap<String, u8>,
    /// Its stock is set the other way than it comes: folded, or open if it comes folded.
    pub flipped: bool,
}

impl Gun {
    /// Whether it is not a gun at all, but something that is only swung.
    pub fn is_swung(&self) -> Result<bool> {
        Ok(pack::Weapon::load(self.folder)?.swing.is_some())
    }

    /// With nothing on it, not even what it comes with.
    pub fn bare(folder: &'static str) -> Self {
        Self {
            folder,
            fitted: BTreeMap::new(),
            slots: BTreeMap::new(),
            flipped: false,
        }
    }

    /// As it comes.
    #[cfg(test)]
    pub fn new(folder: &'static str) -> Self {
        super::placeholders::new_gun(folder).unwrap()
    }

    pub fn with(mut self, place: &str, item: &'static str) -> Self {
        self.fitted.insert(place.into(), item);
        self
    }

    /// With what is at this place in this slot of its rail.
    pub fn in_slot(mut self, place: &str, slot: u8) -> Self {
        self.slots.insert(place.into(), slot);
        self
    }

    /// With its stock as it comes.
    pub fn at_rest(&self) -> Self {
        Self {
            flipped: false,
            ..self.clone()
        }
    }

    /// What the rules have to know about it. They know themselves how its stock is set.
    pub fn rules(&self) -> Result<Weapon> {
        if self.flipped {
            return self.at_rest().rules();
        }
        let weapon = pack::Weapon::load(self.folder)?;
        let grams = self.grams().min(u16::MAX.into()) as u16;
        if weapon.swing.is_some() {
            // It goes over the shoulder in front of a wall, and does not have to be kept out of it.
            return Ok(Weapon {
                grams,
                ..weapon.rules(&pack::Fitted::new())?
            });
        }
        let [grip, barrel] = [-weapon.handling.held[2], self.barrel()?].map(|m| m * 1000.0);
        Ok(Weapon {
            grip: grip as u16,
            barrel: barrel as u16,
            grams,
            ..weapon.rules(&self.items()?)?
        })
    }

    /// The launcher that hangs under it, with everything that it comes with.
    pub fn launcher(&self) -> Result<Option<Self>> {
        for item in self.fitted.values() {
            if let Some(id) = pack::Item::load(item)?.launcher {
                return placeholders::gun(&id, &BTreeMap::new());
            }
        }
        Ok(None)
    }

    /// What the rules have to know about that one.
    pub fn under(&self) -> Result<Option<Weapon>> {
        self.launcher()?.map(|own| own.rules()).transpose()
    }

    /// What it weighs with everything on it, and without a magazine.
    fn grams(&self) -> u32 {
        let fitted = self.fitted.values().copied();
        [self.folder]
            .into_iter()
            .chain(fitted)
            .map(placeholders::grams)
            .sum()
    }

    /// From its grip to its muzzle, in metres, with everything that is on it.
    fn barrel(&self) -> Result<f32> {
        // It takes all of its models to know that, and it is asked for again and again.
        static KNOWN: Mutex<BTreeMap<Gun, f32>> = Mutex::new(BTreeMap::new());
        let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        // Where things sit on its rails does not matter, and there are far too many ways to keep them all.
        let gun = Gun {
            slots: BTreeMap::new(),
            ..self.clone()
        };
        if let Some(long) = known().get(&gun) {
            return Ok(*long);
        }
        let shape = Shape::of_gun(&gun)?;
        let need = |name: &str| {
            let point = shape.point(name);
            point.with_context(|| format!("{} has no point {name}", self.folder))
        };
        let long = (need("grip")?[2] - need("muzzle")?[2]) * VOXEL;
        known().insert(gun, long);
        Ok(long)
    }

    /// The files of what is on it. A stock that is set the other way changes what it does then.
    pub fn items(&self) -> Result<pack::Fitted> {
        let items = self.fitted.iter().map(|(place, item)| {
            let mut item = pack::Item::load(item)?;
            if let Some(folds) = item.folds.filter(|_| self.flipped) {
                item.changes = Changes::together([item.changes, folds.changes]);
            }
            Ok((place.clone(), item))
        });
        items.collect()
    }
}

impl Kit {
    /// What the rules have to know about it.
    pub fn rules(&self) -> Result<Loadout> {
        let [first, second] = &self.weapons;
        let weapon = |gun: &Option<Gun>| gun.as_ref().map(Gun::rules).transpose();
        let under = |gun: &Option<Gun>| gun.as_ref().map_or(Ok(None), Gun::under);
        let magazine = |(id, round): &(&str, &str)| pack::Magazine::load(id)?.rules(round);
        let magazines = self.magazines.iter().map(magazine);
        let magazines = magazines.collect::<Result<Vec<_>>>()?;
        let mut shells = [0u16; KINDS];
        for id in &self.shells {
            let kind = pack::number("ammo", id)?;
            let count = shells.get_mut(usize::from(kind));
            let count = count.with_context(|| format!("there are too many kinds before {id}"))?;
            *count = count.saturating_add(pack::Ammo::load(id)?.stack);
        }
        let Protection { armour, plates } = self.armour;
        Ok(Loadout {
            weapons: [weapon(first)?, weapon(second)?],
            under: [under(first)?, under(second)?],
            magazines: Magazines::new(magazines),
            shells,
            armour,
            plates,
            ..Loadout::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_get_what_was_packed() {
        let helmet = pack::Item::load("items/helmet").unwrap().armour.unwrap();
        let plate = pack::Item::load("items/level_iv_plate").unwrap();
        let mut armour = Protection::default();
        armour.add(helmet, None, 40);
        armour.add(plate.armour.unwrap(), Some("back"), 300);
        let kit = Kit {
            gloves: None,
            goggles: None,
            looks: Default::default(),
            weapons: [Some(Gun::new("weapons/smg9")), Some(Gun::new("weapons/g9"))],
            magazines: vec![
                ("core:g9_magazine", "core:9mm"),
                ("core:smg9_magazine", "core:9mm_subsonic"),
                ("core:g9_magazine", "core:9mm"),
            ],
            shells: vec!["core:00_buck"],
            armour,
        };
        let rules = kit.rules().unwrap();
        let [smg9, g9] = rules.weapons.map(|weapon| weapon.unwrap().magazine);
        assert_ne!(smg9.kind, g9.kind, "they do not fit each other");
        let kinds = rules.magazines.iter().map(|magazine| magazine.kind);
        assert!(kinds.eq([g9.kind, smg9.kind, g9.kind]));
        let shells: u16 = rules.shells.iter().sum();
        assert_eq!(shells, 20, "a gun for them may still be found");
        let holds = rules.armour.map(|armour| armour.holds);
        assert_eq!(holds, [40, 0, 0, 0], "on the head");
        assert_eq!(
            rules.plates.map(|plate| (plate.holds, plate.rating)),
            [(0, 0), (300, 50), (0, 0)]
        );
        assert_ne!(rules.magazines.iter().nth(1).unwrap().round, g9.round);
        let wrong = Kit {
            magazines: vec![("core:missing", "core:9mm")],
            ..Kit::default()
        };
        assert!(wrong.rules().is_err());
    }

    #[test]
    fn a_gun_needs_some_of_its_parts() {
        let rules = |without: &str| {
            let mut gun = Gun::new("weapons/smg9");
            gun.fitted.remove(without);
            gun.rules().unwrap()
        };
        let whole = rules("nothing");
        assert!(whole.is_whole);
        assert!(!rules("barrel").is_whole && !rules("trigger").is_whole);
        // It fires without a stock, but not well.
        let short = rules("stock");
        assert!(short.is_whole);
        assert!(short.recoil.up > whole.recoil.up && short.aim_steps < whole.aim_steps);
        assert!(!Gun::bare("weapons/g9").rules().unwrap().is_whole);
        assert!(Gun::new("weapons/add").rules().unwrap().is_whole);
    }

    #[test]
    fn a_saba_magazine_is_full_of_the_shells_there_are() {
        let kit = Kit {
            weapons: [Some(Gun::new("weapons/saba")), None],
            magazines: vec![("core:saba_magazine", "core:00_buck")],
            ..Kit::default()
        };
        let rules = kit.rules().unwrap();
        let saba = rules.weapons[0].unwrap();
        assert_eq!(
            Some(saba.magazine.round),
            pack::number("ammo", "core:00_buck").ok()
        );
        assert!(rules.magazines.iter().eq([saba.magazine]));
    }

    #[test]
    fn shotguns_share_their_shells() {
        let holder = Gun::new("weapons/add").with("side", "items/shell_holder");
        let kit = Kit {
            weapons: [Some(Gun::new("weapons/bernard")), Some(holder)],
            shells: vec!["core:00_buck"; 2],
            ..Kit::default()
        };
        let rules = kit.rules().unwrap();
        let [first, second] = rules.weapons.map(|weapon| weapon.unwrap().magazine.kind);
        assert_eq!(first, second);
        assert_eq!(rules.shells[usize::from(first)], 40);
    }
}
