use crate::level::{Hit, Surface};
use crate::player::{Fullness, Mode, Stage};

/// Something that happened during a step, for the game to show, play or log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A foot came down.
    Footstep { surface: Surface },
    /// The player ran into something. Once per collision, not while leaning on it.
    Bumped { speed: f32 },
    Fired {
        weapon: u8,
        /// The game has to turn the view by this. It stays there until the player pulls it
        /// down again.
        kick: Kick,
        /// Whether it was the last round, and a slide stays back.
        last: bool,
    },
    /// A bullet or a pellet ended up here.
    Struck { hit: Hit },
    /// An empty case or shell flew out of the weapon.
    Ejected,
    /// The trigger was pulled with nothing to fire.
    DryFired,
    /// Something that hands do with a weapon is finished.
    Handled { stage: Stage },
    /// How much is loaded, as far as one can see, or none if there is no magazine in it.
    Checked { magazine: Option<Fullness> },
    /// The weapon fires in this way now.
    ModeChanged { mode: Mode },
    /// Nothing was done, and why. Whoever pressed the key has to be told.
    Refused { why: Why },
}

/// Why a weapon does not fire or is not reloaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NoWeapon,
    /// Nothing is left in it.
    Empty,
    /// There is no magazine in it.
    NoMagazine,
    /// There is one, but the slide is still back.
    SlideBack,
    /// It is being loaded, and that is needed first.
    Reloading,
    /// No more fits in.
    Full,
    /// There is no other magazine that is not empty.
    NoSpare,
    NoShells,
}

/// How far a shot throws the view, in the steps of a [`Turn`](crate::utils::angle::Turn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kick {
    pub up: i32,
    pub right: i32,
}
