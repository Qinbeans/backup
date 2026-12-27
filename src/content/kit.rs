//! What somebody takes into a raid, by its names in the core pack.

use std::collections::BTreeMap;

use anyhow::Result;
use backup_sim::player::{Loadout, Magazines, Weapon};

use super::pack;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    pub weapons: [Option<Gun>; 2],
    /// By their ids. All are full.
    pub magazines: Vec<&'static str>,
    /// The ids of what lies on one tile each.
    pub shells: Vec<&'static str>,
    /// The folders of the armour that is worn.
    pub armour: Vec<&'static str>,
}

/// A gun and what is on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gun {
    /// In the core pack.
    pub folder: &'static str,
    /// The folder of what is fitted at each named place.
    pub fitted: BTreeMap<String, &'static str>,
}

impl Gun {
    pub fn plain(folder: &'static str) -> Self {
        Self {
            folder,
            fitted: BTreeMap::new(),
        }
    }

    pub fn with(mut self, place: &str, item: &'static str) -> Self {
        self.fitted.insert(place.into(), item);
        self
    }
}

impl Kit {
    /// What the rules have to know about it.
    pub fn rules(&self) -> Result<Loadout> {
        let load = |gun: &Gun| pack::Weapon::load(gun.folder);
        let [first, second] = &self.weapons;
        let guns = [first, second].map(|gun| gun.as_ref().map(load).transpose());
        let [first, second] = guns;
        let guns = [first?, second?];
        // Each kind of ammunition has the number of the first weapon that takes it.
        let kind = |id: &str| {
            let takes = |gun: &pack::Weapon| gun.takes().iter().any(|taken| taken == id);
            let mut guns = (0u8..).zip(&guns);
            guns.find_map(|(i, gun)| gun.as_ref().is_some_and(takes).then_some(i))
        };

        let mut weapons: [Option<Weapon>; 2] = [None; 2];
        for (i, gun) in guns.iter().enumerate() {
            let (Some(gun), Some(carried)) = (gun, &self.weapons[i]) else {
                continue;
            };
            let items = carried.fitted.values().map(|item| pack::Item::load(item));
            let number = gun.takes().first().and_then(|id| kind(id));
            let rules = gun.rules(&items.collect::<Result<Vec<_>>>()?, number.unwrap_or(0))?;
            weapons[i] = Some(rules);
        }
        let mut magazines = Vec::new();
        for id in &self.magazines {
            let magazine = pack::Magazine::load(id)?;
            // Others are only weight.
            magazines.extend(kind(id).map(|kind| magazine.rules(kind)));
        }
        let mut shells = [0u16; 2];
        for id in &self.shells {
            let ammo = pack::Ammo::load(id)?;
            if let Some(kind) = kind(id) {
                let count = &mut shells[usize::from(kind)];
                *count = count.saturating_add(ammo.stack);
            }
        }
        let armour = self.armour.iter().map(|folder| pack::Item::load(folder));
        let armour = armour.collect::<Result<Vec<_>>>()?;
        Ok(Loadout {
            weapons,
            magazines: Magazines::new(magazines),
            shells,
            armour: pack::armour(&armour),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_get_what_was_packed() {
        let kit = Kit {
            weapons: [
                Some(Gun::plain("weapons/smg9")),
                Some(Gun::plain("weapons/g9")),
            ],
            magazines: vec!["core:g9_magazine", "core:smg9_magazine", "core:g9_magazine"],
            shells: vec!["core:00_buck"],
            armour: vec!["items/helmet"],
        };
        let rules = kit.rules().unwrap();
        let [smg9, g9] = rules.weapons.map(|weapon| weapon.unwrap().magazine);
        assert_ne!(smg9.kind, g9.kind, "they do not fit each other");
        assert!(rules.magazines.iter().eq([g9, smg9, g9]));
        assert_eq!(rules.shells, [0, 0], "nothing takes them");
        let holds = rules.armour.map(|armour| armour.holds);
        assert_eq!(holds, [40, 0, 0, 0], "on the head");
        let wrong = Kit {
            magazines: vec!["core:missing"],
            ..Kit::default()
        };
        assert!(wrong.rules().is_err());
    }

    #[test]
    fn shotguns_share_their_shells() {
        let holder = Gun::plain("weapons/add").with("side", "items/shell_holder");
        let kit = Kit {
            weapons: [Some(Gun::plain("weapons/bernard")), Some(holder)],
            shells: vec!["core:00_buck"; 2],
            ..Kit::default()
        };
        let rules = kit.rules().unwrap();
        let kinds = rules.weapons.map(|weapon| weapon.unwrap().magazine.kind);
        assert_eq!((kinds, rules.shells), ([0, 0], [40, 0]));
    }
}
