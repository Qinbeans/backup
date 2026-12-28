//! What injuries do to a player: a weak chest heaves, a broken leg limps, and a broken arm
//! shakes. With both of them broken it is much worse.

use super::Player;
use crate::health::{Health, Limb};
use crate::injuries::Sway;
use crate::protocol::{Command, Event};
use crate::utils::angle::Turn;

/// What is left of the speed on one's feet, by how many legs are broken.
const LIMPS: [f32; 3] = [1.0, 0.7, 0.45];
/// What every step does to the rest of the body with both of them broken: 30 are the end of
/// somebody whole, after 45 m.
const HOBBLES: u16 = 3;
/// How much the hands shake, and how long everything they do with a gun takes, by how many arms
/// are broken, in percent.
const SHAKES: [u8; 3] = [0, 45, 220];
const FUMBLES: [u16; 3] = [100, 130, 175];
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

    /// Whether a leg is broken.
    pub fn limps(&self) -> bool {
        self.health.broken(Limb::LEGS) > 0
    }

    /// Whether the step that they have just made was on a broken leg, which nobody does
    /// quietly. Whoever crawls does not need their legs.
    pub fn grunts(&self) -> bool {
        let foot = Limb::LEGS[usize::from(self.strides() % 2 != 0)];
        self.is_on_feet() && self.health.is_broken(foot) || self.hobbles()
    }

    /// Whether every step hurts the rest of the body too.
    pub fn hobbles(&self) -> bool {
        self.is_on_feet() && self.health.broken(Limb::LEGS) == Limb::LEGS.len()
    }

    /// Whether they cannot hold a gun still.
    pub fn shakes(&self) -> bool {
        self.health.broken(Limb::ARMS) > 0
    }

    /// Let one step pass. Knees and the floor help.
    pub(crate) fn suffer(&mut self) {
        let most = self.steadies() as u8;
        let heaves = if self.heaves() { most } else { 0 };
        let shakes = u16::from(SHAKES[self.health.broken(Limb::ARMS)]) * u16::from(most) / 100;
        self.injuries.step(heaves, shakes as u8);
    }

    /// Take in what the step that they have just made does to them.
    pub(super) fn hobble(&mut self, events: &mut Vec<Event>) {
        if self.hobbles() {
            let wound = self.health.hobble(HOBBLES);
            events.push(Event::Hobbled { wound });
        }
    }

    /// How long what they do with a gun takes them, in percent.
    pub(super) fn fumbles(&self) -> u16 {
        FUMBLES[self.health.broken(Limb::ARMS)]
    }

    /// The part of their usual speed that is left. Whoever crawls does not need their legs.
    pub(super) fn limping(&self) -> f32 {
        1.0 - (1.0 - LIMPS[self.health.broken(Limb::LEGS)]) * self.on_feet()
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
