//! What somebody takes into a raid, by its names in the core pack.

use anyhow::Result;
use backup_sim::player::{Loadout, Magazines, Weapon};

use super::{handling, pack};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    /// By their folders.
    pub weapons: [Option<&'static str>; 2],
    /// By their ids. All are full.
    pub magazines: Vec<&'static str>,
}

impl Kit {
    /// What the rules have to know about it.
    pub fn rules(&self) -> Result<Loadout> {
        let weapon = |folder: &str| -> Result<Weapon> {
            Ok(match pack::Weapon::load(folder)? {
                Some(weapon) => weapon.rules()?,
                // It can only be held until it has a file of its own.
                None => Weapon {
                    aim_steps: handling::of(folder)?.aim_steps(),
                    action: None,
                },
            })
        };
        let [first, second] = self.weapons.map(|folder| folder.map(weapon).transpose());
        let magazines = self.magazines.iter().map(|id| {
            let magazine = pack::Magazine::load(id)?;
            Ok(magazine.rules())
        });
        Ok(Loadout {
            weapons: [first?, second?],
            magazines: Magazines::new(magazines.collect::<Result<Vec<_>>>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rules_get_what_was_packed() {
        let kit = Kit {
            weapons: [Some("weapons/smg9"), Some("weapons/g9")],
            magazines: vec!["core:g9_magazine"; 2],
        };
        let Loadout { weapons, magazines } = kit.rules().unwrap();
        assert!(weapons[0].unwrap().action.is_none());
        let fits = weapons[1].unwrap().action.unwrap().magazine;
        assert!(magazines.iter().eq([fits; 2]));
        let wrong = Kit {
            magazines: vec!["core:missing"],
            ..Kit::default()
        };
        assert!(wrong.rules().is_err());
    }
}
