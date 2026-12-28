//! Fire that is sprayed over a short way: it burns whoever stands in it, again and again, and
//! nothing that stops sight lets it through.

use super::behaviour::Around;
use super::{Enemy, Friends, Whom};
use crate::level::Level;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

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

/// Whoever may stand in it.
pub(super) struct Target {
    /// Between the feet, and the head.
    feet: Vec3,
    head: Vec3,
}

impl From<&Whom> for Target {
    fn from(whom: &Whom) -> Self {
        Self {
            feet: whom.position,
            head: whom.eye,
        }
    }
}

impl From<&Enemy> for Target {
    fn from(enemy: &Enemy) -> Self {
        let feet = enemy.feet();
        Self {
            feet,
            head: feet + Vec3::new(0.0, enemy.kind.eyes, 0.0),
        }
    }
}

impl Enemy {
    /// Where the fire comes from, before the arms that hold it are thought of.
    pub fn nozzle(&self) -> Vec3 {
        self.feet() + Vec3::new(0.0, self.kind.eyes * NOZZLE, 0.0)
    }

    /// Whether its fire gets to somebody.
    pub(super) fn burns(&self, level: &Level, whom: &Target, spray: &Spray) -> bool {
        let from = self.nozzle();
        let to = whom.head - from;
        let mut flat = Vec3::new(to.x, 0.0, to.z);
        let away = flat.length();
        flat = flat.normalized();
        // It is enough if it gets at the head or at the knees.
        let knees = whom.feet + Vec3::new(0.0, 0.4, 0.0);
        away <= spray.reach
            && to.y.abs() <= spray.reach
            && (away < UPON || flat.dot(self.ahead()) >= spray.wide)
            && [whom.head, knees]
                .into_iter()
                .any(|at| (at - from).length() <= spray.reach && level.is_seen(from, at))
    }
    /// Burn the friends who are in it.
    pub(super) fn burns_friends(&self, around: &mut Around, spray: &Spray) {
        let level = around.level;
        let Friends { all, struck, .. } = &mut around.friends;
        for (who, friend) in all.iter().enumerate() {
            let friend = friend.as_ref().filter(|friend| !friend.is_dead());
            let Some(friend) = friend else { continue };
            if self.burns(level, &friend.into(), spray) {
                struck.extend(self.strikes(who, friend));
            }
        }
    }
}

wire!(struct Spray { reach, lasts, every, wide, turns });
