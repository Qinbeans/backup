//! What is seen of handling a weapon beside the weapon itself, worked out from events.

use backup_sim::STEP;
use backup_sim::player::{Fullness, Stage};
use backup_sim::protocol::Event;

/// Steps for which the muzzle flashes.
const FLASHES: u64 = 3;
/// Seconds to raise a gun to be worked on.
const RAISING: f32 = 0.16;
/// Seconds until something that snapped into place is still again.
const NUDGING: f32 = 0.12;
/// Seconds for which words stay.
const SAID_FOR: f32 = 1.6;

#[derive(Clone, Copy, Debug)]
struct Shot {
    number: u32,
    step: u64,
    weapon: u8,
    last: bool,
}

#[derive(Debug, Default)]
pub struct Effects {
    shot: Option<Shot>,
    shots: u32,
    /// How far the gun is held up to be worked on, from 0 to 1.
    working: f32,
    /// Seconds left, and how strong it is.
    nudged: (f32, f32),
    said: Option<(&'static str, f32)>,
}

impl Effects {
    /// Take in what happened at a step.
    pub fn follow(&mut self, event: &Event, step: u64) {
        match *event {
            Event::Fired { weapon, last, .. } => {
                self.shots += 1;
                self.shot = Some(Shot {
                    number: self.shots,
                    step,
                    weapon,
                    last,
                });
            }
            Event::DryFired => self.nudged = (NUDGING, -0.3),
            Event::Handled { stage } => match stage {
                Stage::MagazineIn => self.nudged = (NUDGING, 1.0),
                Stage::SlideForward => self.nudged = (NUDGING, -1.0),
                Stage::MagazineOut | Stage::Check => {}
            },
            Event::Checked { magazine } => self.say(match magazine {
                None => "No magazine",
                Some(Fullness::Empty) => "Empty",
                Some(Fullness::NearlyEmpty) => "Nearly empty",
                Some(Fullness::AboutHalf) => "About half",
                Some(Fullness::NearlyFull) => "Nearly full",
                Some(Fullness::Full) => "Full",
            }),
            Event::NoMagazine => self.say("No spare magazine"),
            Event::Footstep { .. } | Event::Bumped { .. } => {}
        }
    }

    fn say(&mut self, words: &'static str) {
        self.said = Some((words, SAID_FOR));
    }

    /// Let `delta` seconds pass. `busy` is whether something is being done with the gun.
    pub fn update(&mut self, delta: f32, busy: bool) {
        let by = delta / RAISING * if busy { 1.0 } else { -1.0 };
        self.working = (self.working + by).clamp(0.0, 1.0);
        self.nudged.0 = (self.nudged.0 - delta).max(0.0);
        self.said = self.said.map(|(words, left)| (words, left - delta));
        self.said = self.said.filter(|(_, left)| *left > 0.0);
    }

    /// Steps since the last shot from the weapon that is out, and whether that left the
    /// slide back.
    pub fn fired(&self, step: u64, out: u8) -> Option<(u64, bool)> {
        let shot = self.shot.filter(|shot| shot.weapon == out)?;
        Some((step.saturating_sub(shot.step), shot.last))
    }

    /// The number of the shot that flashes at this step.
    pub fn flash(&self, step: u64) -> Option<u32> {
        let shot = self.shot?;
        (step.saturating_sub(shot.step) < FLASHES).then_some(shot.number)
    }

    /// How brightly the flash lights the room, from 1 to 0.
    pub fn light(&self, step: u64) -> f32 {
        let ago = self
            .shot
            .map_or(FLASHES, |shot| step.saturating_sub(shot.step));
        1.0 - ago.min(FLASHES) as f32 / FLASHES as f32
    }

    pub fn working(&self) -> f32 {
        // Slow to start and to stop.
        self.working * self.working * (3.0 - 2.0 * self.working)
    }

    pub fn nudged(&self) -> f32 {
        let (left, much) = self.nudged;
        left / NUDGING * much
    }

    pub fn said(&self) -> Option<&'static str> {
        self.said.map(|(words, _)| words)
    }
}

/// Never shorter than the flash of a shot, or a slow frame would hide it.
const _: () = assert!(FLASHES as f32 * STEP >= 1.0 / 30.0);
