//! What injuries do to a player: a weak chest heaves, broken legs limp, and broken arms shake.

use super::Player;
use crate::health::{Health, Limb};
use crate::injuries::Sway;
use crate::protocol::Command;
use crate::utils::angle::Turn;

/// What is left of the speed with broken legs, on one's feet.
const LIMPS: f32 = 0.55;
/// How much of a gun's shaking the view goes along with at the hip, where only the gun
/// trembles. At the eye it is all of it, or the sights would not be in the middle.
const SEEN_AT_HIP: f32 = 0.2;
/// How much more a gun shakes at the hip than at the eye.
const LOOSER: f32 = 1.6;

impl Player {
    /// Whether there is so little left of their chest that every breath is hard.
    pub fn heaves(&self) -> bool {
        !self.health.is_dead() && self.health.is_weak(Limb::Torso, &Health::PERSON)
    }

    /// Whether every step hurts.
    pub fn limps(&self) -> bool {
        self.health.is_broken(Limb::Legs)
    }

    /// Whether they cannot hold a gun still.
    pub fn shakes(&self) -> bool {
        self.health.is_broken(Limb::Arms)
    }

    /// Let one step pass. Knees and the floor help.
    pub(crate) fn suffer(&mut self) {
        let most = self.steadies() as u8;
        let much = |is_so: bool| if is_so { most } else { 0 };
        let (heaves, shakes) = (much(self.heaves()), much(self.shakes()));
        self.injuries.step(heaves, shakes);
    }

    /// The part of their usual speed that is left. Whoever crawls does not need their legs.
    pub(super) fn limping(&self) -> f32 {
        if self.limps() {
            1.0 - (1.0 - LIMPS) * self.on_feet()
        } else {
            1.0
        }
    }

    /// How far their view is from where they mean to look.
    pub fn sways(&self) -> Sway {
        let shaking = SEEN_AT_HIP + (1.0 - SEEN_AT_HIP) * self.hands.aimed();
        let shaking = self.injuries.shaking.sway().times(shaking);
        self.injuries.heaving.sway().and(shaking)
    }

    /// How far their gun points from the middle of the view, beside that: nothing at the eye.
    pub fn trembles(&self) -> Sway {
        let shaking = (LOOSER - SEEN_AT_HIP) * (1.0 - self.hands.aimed());
        self.injuries.shaking.sway().times(shaking)
    }

    /// The same command, looking to where the gun really points.
    pub(crate) fn points(&self, command: &Command) -> Command {
        let Sway { up, right } = self.sways().and(self.trembles());
        let steps = |degrees| i32::from(Turn::from_degrees(degrees).0 as i16);
        Command {
            yaw: command.yaw.turned(steps(right)),
            pitch: command.pitch.turned(steps(up)),
            ..*command
        }
    }
}
