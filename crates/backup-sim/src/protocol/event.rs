use crate::level::{Hit, Surface};
use crate::player::{Fullness, Stage};
use crate::utils::vec3::Vec3;

/// Something that happened during a step, for the game to show, play or log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A foot came down.
    Footstep { surface: Surface },
    /// The player ran into something. Once per collision, not while leaning on it.
    Bumped { speed: f32 },
    Fired {
        weapon: u8,
        from: Vec3,
        hit: Hit,
        /// The game has to turn the view by this. It stays there until the player pulls it
        /// down again.
        kick: Kick,
        /// Whether it was the last round, and the slide stays back.
        last: bool,
    },
    /// The trigger was pulled with nothing to fire.
    DryFired,
    /// A stage of a reload is finished, or a look at the magazine is.
    Handled { stage: Stage },
    /// How full the magazine looked, or none if there is none in the gun.
    Checked { magazine: Option<Fullness> },
    /// There is no magazine left that is not empty.
    NoMagazine,
}

/// How far a shot throws the view, in the steps of a [`Turn`](crate::utils::angle::Turn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kick {
    pub up: i32,
    pub right: i32,
}
