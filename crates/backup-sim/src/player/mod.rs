//! The player's body.

mod acting;
mod changing;
mod hands;
mod hit_boxes;
mod injured;
mod leaning;
mod movement;
mod numbers;
mod posture;
mod running;
mod treating;

pub(crate) use acting::InTheWay;

use crate::character::Stats;
use crate::explosives::Grenades;
use crate::health::{Health, Limb};
use crate::injuries::Injuries;
use crate::level::Level;
use crate::level::collision::Body;
use crate::utils::vec3::Vec3;
use crate::wire::{rounded, wire};

pub use hands::room;
pub use hands::{
    APART, Again, Begins, Canted, Doing, Fold, Fullness, HEARD, Hands, KINDS, Loaded, Loading,
    Loadout, MOST, Magazine, Magazines, Magnifier, Mixed, Mode, NEAREST, POSITIONS, ROUNDS, Recoil,
    Round, SETTLES, Stage, Swing, TUBE, Weapon,
};
pub(crate) use hands::{Shot, Strike};
pub use leaning::Leaning;
pub use movement::WALK_SPEED;
pub use posture::Posture;
pub use running::Running;
pub use treating::Treating;

pub const BODY: Body = Body {
    half_width: 0.3,
    height: 1.8,
};

/// Height of the eyes above the feet, standing.
pub const EYE_HEIGHT: f32 = 1.65;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Between the feet, in metres.
    pub position: Vec3,
    /// Over the ground, in metres a second.
    pub velocity: Vec3,
    /// How fast they go up, or down if it is less than 0.
    pub(crate) rising: f32,
    /// Whether there is something under their feet.
    pub stands: bool,
    /// How far they have walked in all, which is what steps are counted from.
    pub walked: f32,
    /// Whether they are pushing against something.
    pub(crate) touching: bool,
    /// How high their eyes are above their feet now.
    pub(crate) eyes: f32,
    /// How far they still are above that after a step down, or below it after one up.
    pub(crate) lifted: f32,
    pub leaning: Leaning,
    pub running: Running,
    pub hands: Hands,
    pub health: Health,
    /// What that does to them.
    pub injuries: Injuries,
    /// The grenades that they have, and the one in the hand.
    pub grenades: Grenades,
    /// What they are doing about it.
    pub treating: Option<Treating>,
    /// Whether they want what they have before the eyes to be down. The rules do not know if they
    /// have any.
    pub goggles: bool,
    pub stats: Stats,
    /// What everything they have with them weighs, in grams.
    pub(crate) grams: u32,
}

impl Player {
    pub fn new(level: &Level, loadout: &Loadout) -> Self {
        Self {
            position: level.spawn,
            velocity: Vec3::ZERO,
            rising: 0.0,
            stands: true,
            walked: 0.0,
            touching: false,
            eyes: EYE_HEIGHT,
            lifted: 0.0,
            leaning: Leaning::default(),
            running: Running::new(loadout.stats),
            hands: Hands::new(loadout),
            health: Health::new(Health::PERSON, loadout.armour).with_plates(loadout.plates),
            injuries: Injuries::default(),
            grenades: loadout.grenades,
            treating: None,
            goggles: false,
            stats: loadout.stats,
            grams: loadout.grams,
        }
    }

    /// The same as others get to know them: without what is in their backpack, and places are rounded
    /// so little that nobody sees it.
    pub(crate) fn as_seen(&self) -> Self {
        Self {
            position: self.position.map(rounded),
            velocity: self.velocity.map(rounded),
            rising: rounded(self.rising),
            walked: rounded(self.walked),
            eyes: rounded(self.eyes),
            lifted: rounded(self.lifted),
            leaning: self.leaning.as_seen(),
            hands: self.hands.as_seen(),
            grenades: self.grenades.as_seen(),
            ..*self
        }
    }

    /// Whether one of their arms can no longer be used.
    pub(crate) fn has_broken_arm(&self) -> bool {
        self.health.broken(Limb::ARMS) > 0
    }

    pub fn eye(&self) -> Vec3 {
        self.upright() + self.leaning.moved
    }

    /// Where the eye is without leaning.
    fn upright(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.eyes + self.lifted, 0.0)
    }
}

wire!(struct Player { position, velocity, rising, stands, walked, touching, eyes, lifted, leaning, running, hands, health, injuries, grenades, treating, goggles, stats, grams });
