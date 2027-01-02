use crate::explosives::GRENADES;
use crate::health::{Armour, Medicine, PLATES};
use crate::player::{KINDS, Loaded, Magazine, Weapon};

/// What somebody does with their things, beside the commands of each step. The rules do not know
/// where those come from.
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "there are few of them, and never many at once"
)]
pub enum Change {
    /// They have these magazines and loose rounds in the backpack from now on, and these magazines and
    /// tubes in the weapons, with the kinds of rounds that are ready to fire there.
    Restock {
        magazines: Vec<Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
        chambers: [Option<u8>; 2],
    },
    /// They have this weapon in one of the two places from now on, or none there.
    Carry {
        place: u8,
        carried: Option<(Weapon, Loaded)>,
        /// The launcher under it.
        under: Option<Weapon>,
    },
    /// They have so many grenades of each kind with them, by their numbers.
    Grenades([u8; GRENADES]),
    /// They wear this armour, by limb, and these plates in front and behind.
    Wear {
        armour: [Armour; 4],
        plates: [Armour; PLATES],
    },
    /// What everything they have with them weighs, in grams.
    Burden(u32),
    /// They begin to use this, which is used up from now on. Not if it would not help, or while
    /// they are at it already.
    Treat(Medicine),
}
