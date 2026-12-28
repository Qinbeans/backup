//! What an enemy sees and hears.

use super::Enemy;
use crate::level::Level;
use crate::player::Player;
use crate::protocol::{Event, Harm, Pace};
use crate::utils::vec3::Vec3;

/// The cosine of how far to the side it sees: 70 degrees.
const WIDE: f32 = 0.34;
/// Nobody gets this close unnoticed, in metres.
const FELT: f32 = 1.2;

/// How much further off somebody is heard who runs, or lands, and who sneaks.
const RUNNING: f32 = 1.7;
const SNEAKING: f32 = 0.35;
/// The same for whoever grunts at every step.
const LIMPING: f32 = 1.5;

impl Enemy {
    pub(super) fn eye(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.kind.eyes, 0.0)
    }

    /// The direction it faces.
    pub fn ahead(&self) -> Vec3 {
        let (sin, cos) = self.facing.sin_cos();
        Vec3::new(sin, 0.0, -cos)
    }

    /// Whether somebody is in front of it, as it is turned now.
    pub(super) fn is_facing(&self, at: Vec3) -> bool {
        let mut away = at - self.position;
        away.y = 0.0;
        away.normalized().dot(self.ahead()) > WIDE
    }

    pub(super) fn sees(&self, level: &Level, player: &Player) -> bool {
        let away = (player.position - self.position).length();
        !player.health.is_dead()
            && away <= self.kind.sees * player.shows() * player.hands.seen()
            && (away < FELT || self.is_facing(player.position))
            && level.is_seen(self.eye(), player.eye())
    }

    /// Whether it hears any of what a player did in this step.
    pub(super) fn hears(&self, player: &Player, events: &[Event]) -> bool {
        let away = (player.position - self.position).length();
        events.iter().any(|event| match event {
            Event::Fired { noise, .. } => away <= f32::from(*noise),
            Event::Footstep { pace, .. } => {
                let further = match pace {
                    Pace::Sneaks => SNEAKING,
                    Pace::Walks => 1.0,
                    Pace::Runs => RUNNING,
                };
                let grunts = if player.limps() { LIMPING } else { 1.0 };
                away <= self.kind.hears * further * grunts
            }
            Event::Landed { .. } => away <= self.kind.hears * RUNNING,
            Event::Bumped { .. } => away <= self.kind.hears,
            Event::Swung => away <= self.kind.hears * SNEAKING,
            Event::Knocked { .. }
            | Event::Wounded {
                how: Harm::Blow, ..
            } => away <= self.kind.hears * RUNNING,
            _ => false,
        })
    }
}
