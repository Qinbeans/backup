//! What a badly hurt body does for as long as it is: a chest with little left heaves, and arms
//! with nothing left shake. It comes and goes smoothly, and is the same for everybody.

use crate::wire::wire;

mod heaving;
mod shaking;

pub use heaving::Heaving;
pub use shaking::Shaking;

/// All of its strength, in percent.
const FULL: u8 = 100;

/// How far off somebody points who means to hold still, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sway {
    pub up: f32,
    pub right: f32,
}

impl Sway {
    pub(crate) fn and(self, other: Self) -> Self {
        Self {
            up: self.up + other.up,
            right: self.right + other.right,
        }
    }

    pub(crate) fn times(self, much: f32) -> Self {
        Self {
            up: self.up * much,
            right: self.right * much,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Injuries {
    pub heaving: Heaving,
    pub shaking: Shaking,
}

impl Injuries {
    /// Let one step pass for somebody who heaves or shakes so strongly, in percent.
    pub(crate) fn step(&mut self, heaves: u8, shakes: u8) {
        self.heaving.step(heaves);
        self.shaking.step(shakes);
    }

    pub(crate) fn numbers(&self) -> [u32; 2] {
        [self.heaving.number(), self.shaking.number()]
    }
}

/// A little nearer to what it should be: by so much in a step.
fn nearer(much: u8, wanted: u8, changes: u8) -> u8 {
    if much < wanted {
        much.saturating_add(changes).min(wanted)
    } else {
        much.saturating_sub(changes).max(wanted)
    }
}

fn share(much: u8) -> f32 {
    f32::from(much) / f32::from(FULL)
}

wire!(struct Injuries { heaving, shaking });
