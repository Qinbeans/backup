//! The player's body.

mod hands;
mod leaning;
mod movement;
mod treating;

use crate::health::Health;
use crate::level::Level;
use crate::level::collision::Body;
use crate::utils::vec3::Vec3;

pub(crate) use hands::Shot;
pub use hands::{
    Doing, Fullness, Hands, KINDS, Loaded, Loading, Loadout, Magazine, Magazines, Mode, Recoil,
    SETTLES, Stage, Weapon,
};
pub use leaning::Leaning;
pub use movement::WALK_SPEED;
pub use treating::Treating;

pub const BODY: Body = Body {
    half_width: 0.3,
    height: 1.8,
};

/// Height of the eyes above the feet.
pub const EYE_HEIGHT: f32 = 1.65;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Between the feet, in metres.
    pub position: Vec3,
    /// In metres a second.
    pub velocity: Vec3,
    /// How far they have walked in all, which is what steps are counted from.
    pub walked: f32,
    /// Whether they are pushing against something.
    pub(crate) touching: bool,
    pub leaning: Leaning,
    pub hands: Hands,
    pub health: Health,
    /// What they are doing about that.
    pub treating: Option<Treating>,
}

impl Player {
    pub fn new(level: &Level, loadout: &Loadout) -> Self {
        Self {
            position: level.spawn,
            velocity: Vec3::ZERO,
            walked: 0.0,
            touching: false,
            leaning: Leaning::default(),
            hands: Hands::new(loadout),
            health: Health::new(Health::PERSON, loadout.armour),
            treating: None,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.upright() + self.leaning.moved
    }

    /// Where the eye is without leaning.
    fn upright(&self) -> Vec3 {
        self.position + Vec3::new(0.0, EYE_HEIGHT, 0.0)
    }
}
