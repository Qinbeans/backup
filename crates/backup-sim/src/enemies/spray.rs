//! Fire that is sprayed over a short way: it burns whoever stands in it, again and again, and
//! nothing that stops sight lets it through.

use super::Enemy;
use crate::level::Level;
use crate::player::Player;
use crate::utils::vec3::Vec3;

/// What sprays it. Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spray {
    /// How far it gets, in metres.
    pub reach: f32,
    /// How long it goes on, and how often it burns whoever is in it.
    pub lasts: u16,
    pub every: u16,
    /// The cosine of how far to the side it is still fire.
    pub wide: f32,
    /// How far whoever sprays can turn in a step meanwhile.
    pub turns: u16,
}

/// Where it comes out, as a part of the height of the eyes.
const NOZZLE: f32 = 0.65;
/// Whoever is as near as this to it, in metres, cannot be beside it.
const UPON: f32 = 0.8;

impl Enemy {
    /// Where the fire comes from, before the arms that hold it are thought of.
    pub fn nozzle(&self) -> Vec3 {
        self.feet() + Vec3::new(0.0, self.kind.eyes * NOZZLE, 0.0)
    }

    /// Whether its fire gets to a player.
    pub(super) fn burns(&self, level: &Level, player: &Player, spray: &Spray) -> bool {
        let from = self.nozzle();
        let to = player.eye() - from;
        let mut flat = Vec3::new(to.x, 0.0, to.z);
        let away = flat.length();
        flat = flat.normalized();
        // It is enough if it gets at the head or at the knees.
        let knees = player.position + Vec3::new(0.0, 0.4, 0.0);
        away <= spray.reach
            && to.y.abs() <= spray.reach
            && (away < UPON || flat.dot(self.ahead()) >= spray.wide)
            && [player.eye(), knees]
                .into_iter()
                .any(|at| (at - from).length() <= spray.reach && level.is_seen(from, at))
    }
}
