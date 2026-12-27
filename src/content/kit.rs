//! What somebody takes into a raid, by its names in the core pack.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use backup_sim::player::{KINDS, Loadout, Magazines, Weapon};

use super::pack;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    pub weapons: [Option<Gun>; 2],
    /// By their ids, and that of the round in each. All are full.
    pub magazines: Vec<(&'static str, &'static str)>,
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

    /// What the rules have to know about it.
    pub fn rules(&self) -> Result<Weapon> {
        let items = self.fitted.values().map(|item| pack::Item::load(item));
        pack::Weapon::load(self.folder)?.rules(&items.collect::<Result<Vec<_>>>()?)
    }
}

impl Kit {
    /// What the rules have to know about it.
    pub fn rules(&self) -> Result<Loadout> {
        let [first, second] = &self.weapons;
        let weapon = |gun: &Option<Gun>| gun.as_ref().map(Gun::rules).transpose();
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
        let armour = self.armour.iter().map(|folder| pack::Item::load(folder));
        let armour = armour.collect::<Result<Vec<_>>>()?;
        Ok(Loadout {
            weapons: [weapon(first)?, weapon(second)?],
            magazines: Magazines::new(magazines),
            shells,
            armour: pack::armour(&armour),
            ..Loadout::default()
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
            magazines: vec![
                ("core:g9_magazine", "core:9mm"),
                ("core:smg9_magazine", "core:9mm_subsonic"),
                ("core:g9_magazine", "core:9mm"),
            ],
            shells: vec!["core:00_buck"],
            armour: vec!["items/helmet"],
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
        assert_ne!(rules.magazines.iter().nth(1).unwrap().round, g9.round);
        let wrong = Kit {
            magazines: vec![("core:missing", "core:9mm")],
            ..Kit::default()
        };
        assert!(wrong.rules().is_err());
    }

    #[test]
    fn a_saba_magazine_is_full_of_the_shells_there_are() {
        let kit = Kit {
            weapons: [Some(Gun::plain("weapons/saba")), None],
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
        let holder = Gun::plain("weapons/add").with("side", "items/shell_holder");
        let kit = Kit {
            weapons: [Some(Gun::plain("weapons/bernard")), Some(holder)],
            shells: vec!["core:00_buck"; 2],
            ..Kit::default()
        };
        let rules = kit.rules().unwrap();
        let [first, second] = rules.weapons.map(|weapon| weapon.unwrap().magazine.kind);
        assert_eq!(first, second);
        assert_eq!(rules.shells[usize::from(first)], 40);
    }
}
