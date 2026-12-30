//! Rounds from launchers. They fly slowly enough to be seen, and only go off once they have come some
//! metres: whatever they hit before that they only knock against.

use super::blast::Burst;
use super::live::{Explosive, Live, NEVER};
use crate::enemies::Foe;
use crate::player::Round;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// What makes a round one that goes off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bursting {
    pub burst: Burst,
    /// Steps after which it goes off where it hits something.
    pub wakes: u16,
}

/// Steps for which one that did not go off lies there.
const LIES: u16 = 360;
/// What it still does then to whoever it hits, in percent.
const KNOCKS: u16 = 30;

impl Bursting {
    pub(crate) fn numbers(self) -> [u32; 4] {
        let [first, second, third] = self.burst.numbers();
        [first, second, third, u32::from(self.wakes)]
    }
}

impl Live {
    /// A round that leaves a launcher, if it is one that goes off.
    pub(crate) fn launched(round: &Round, by: Foe, rng: Rng) -> Option<Self> {
        let bursting = round.bursts?;
        Some(Self {
            by,
            what: Explosive::Round(round.kind),
            burst: bursting.burst,
            at: Vec3::ZERO,
            velocity: Vec3::ZERO,
            left: NEVER,
            wakes: bursting.wakes,
            direct: [round.damage, round.penetration.into()],
            rests: false,
            flown: 0.0,
            rng,
        })
    }

    /// Whether it hit something too early, and does nothing any more.
    pub fn is_dud(&self) -> bool {
        self.burst == Burst::default()
    }

    /// It has hit something before it could go off.
    pub(super) fn fails(&mut self) {
        if matches!(self.what, Explosive::Round(_)) && !self.is_dud() {
            (self.burst, self.left, self.wakes) = (Burst::default(), LIES, NEVER);
            self.direct[0] = 0;
        }
    }

    /// What it does to whoever it hits by its own weight.
    pub(super) fn hits_with(&self) -> [u16; 2] {
        let [damage, penetration] = self.direct;
        match self.wakes {
            0 => [damage, penetration],
            _ => [damage * KNOCKS / 100, 0],
        }
    }
}

/// How fast it leaves so that it is there where one looks after so many metres, if it goes with this speed.
pub(crate) fn lifted(ahead: Vec3, speed: f32, zero: f32) -> Vec3 {
    let up = 9.81 * zero / (2.0 * speed.max(1.0));
    ahead * speed + Vec3::new(0.0, up, 0.0)
}

wire!(struct Bursting { burst, wakes });
