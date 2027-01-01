//! What speaks for or against a slot although there is room in it: whether the hand gets there, and
//! whether goggles have to be lifted for a sight there.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use anyhow::Result;
use backup_sim::stash::{Id, Side};

use crate::content::kit::Gun;
use crate::content::pack::{CANTED, MAGNIFIER};
use crate::render::hands::{LooksAt, front, has_room_for_goggles};
use crate::storage::stash::Locker;

/// Why something cannot be in a slot: at its ghost, and in a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Why {
    pub short: &'static str,
    pub says: String,
}

impl Why {
    pub fn new(short: &'static str, says: impl Into<String>) -> Self {
        let says = says.into();
        Self { short, says }
    }
}

/// A part on a gun in a slot where it would be.
#[derive(Clone, Copy)]
pub struct Wanted<'a> {
    /// Everything that there is, with the part still where it was before.
    pub locker: &'a Locker,
    pub gun: Id,
    pub part: Id,
    pub side: Side,
    pub slot: u8,
}

impl Wanted<'_> {
    /// The gun with the part there, and the place that the part is at.
    fn there(&self) -> Option<(Gun, String)> {
        let on = super::why::clamped(self.locker, self.gun);
        let place = on.into_iter().find(|on| on.id == self.part)?.place;
        let gun = self.locker.gun(self.gun)?.in_slot(&place, self.slot);
        Some((gun, place))
    }
}

/// What was worked out about a part at a place of a gun. All of its models are needed for that, and it is
/// asked for slot after slot.
type Known = Mutex<BTreeMap<(Gun, String), bool>>;

/// This question, asked only once for each gun and place. What cannot be worked out speaks against nothing.
fn known(all: &Known, of: (Gun, String), ask: fn(&Gun, &str) -> Result<bool>) -> bool {
    let all = || all.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = all().get(&of) {
        return *known;
    }
    let is_so = ask(&of.0, &of.1).unwrap_or(true);
    all().insert(of, is_so);
    is_so
}

/// Whether the hand gets to it while the gun is held.
pub fn is_in_arms_reach(wanted: &Wanted) -> Result<(), Why> {
    static KNOWN: Known = Mutex::new(BTreeMap::new());
    let below = Some(wanted).filter(|wanted| wanted.side == Side::Below);
    let is_so = below.and_then(Wanted::there);
    match is_so.is_none_or(|there| known(&KNOWN, there, front::is_reached)) {
        true => Ok(()),
        false => Err(Why::new(
            "Out of reach",
            "Your hand does not get to it there",
        )),
    }
}

/// Whether goggles that are down have to go up when one aims through a sight there.
pub fn lifts_goggles(wanted: &Wanted) -> bool {
    static KNOWN: Known = Mutex::new(BTreeMap::new());
    let on_top = Some(wanted).filter(|wanted| wanted.side == Side::Top);
    let is_clear = |gun: &Gun, place: &str| {
        has_room_for_goggles(
            gun,
            match place {
                CANTED => LooksAt::Canted,
                MAGNIFIER => LooksAt::Magnified,
                _ => LooksAt::First,
            },
        )
    };
    let there = on_top.and_then(Wanted::there);
    there.is_some_and(|there| !known(&KNOWN, there, is_clear))
}
