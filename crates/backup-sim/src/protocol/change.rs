use crate::health::{Armour, Medicine};
use crate::player::{KINDS, Loaded, Magazine, Weapon};

/// What somebody does with their things, beside the commands of each step. The rules do not know
/// where those come from.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// They have these magazines and loose rounds in the backpack from now on, and these magazines
    /// in the weapons that take any.
    Restock {
        magazines: Vec<Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
    },
    /// They have this weapon in one of the two places from now on, or none there.
    Carry {
        place: u8,
        carried: Option<(Weapon, Loaded)>,
    },
    /// They wear this armour, by limb, and these plates in front and behind.
    Wear {
        armour: [Armour; 4],
        plates: [Armour; 2],
    },
    /// What everything they have with them weighs, in grams.
    Burden(u32),
    /// They begin to use this, which is used up from now on. Not if it would not help, or while
    /// they are at it already.
    Treat(Medicine),
}
