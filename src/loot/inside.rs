//! What is in guns that nobody holds.

use std::collections::BTreeMap;

use backup_sim::player::{Loaded, Loading, Magazine, Weapon};
use backup_sim::stash::Id;

/// What is loaded in a gun that is not in anybody's hands. The magazine in one is a thing of its
/// own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inside {
    /// Whatever they left in it.
    Left(Loaded),
    /// So many percent, of somebody else, for guns that take no magazine.
    Percent(u8),
}

/// By the numbers of the guns. Others are full, as from home.
pub type Insides = BTreeMap<Id, Inside>;

impl Inside {
    /// `magazine` is the one that is in it now, for guns that take any.
    pub fn loaded(self, weapon: &Weapon, magazine: Option<Magazine>) -> Loaded {
        let takes_any = matches!(weapon.loading, Loading::Magazines { .. });
        match self {
            Self::Left(loaded) if takes_any => loaded.holding(magazine),
            Self::Left(loaded) => loaded,
            Self::Percent(_) if takes_any => Loaded::of(weapon, magazine),
            Self::Percent(percent) => {
                let magazine = weapon.magazine;
                let rounds = u16::from(magazine.holds) * u16::from(percent) / 100;
                Loaded::with(Magazine {
                    rounds: rounds as u8,
                    ..magazine
                })
            }
        }
    }
}
