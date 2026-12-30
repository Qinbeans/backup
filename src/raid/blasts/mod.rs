//! What a blast does to whoever is near it and lives: the view shakes, and for a moment everything
//! sounds far away. And what warns of one that is about to go off.

pub mod warning;

use backup_sim::explosives::{Burst, Explosive};
use backup_sim::utils::vec3::Vec3;

use crate::content::placeholders;

/// The view shakes as far as this many times the reach of the blast, and one hears badly within this
/// many.
const SHAKES: f32 = 6.0;
const DEAFENS: f32 = 2.4;
/// Seconds that it shakes at most, how far, in degrees, and how often in a second.
const SHAKES_FOR: f32 = 0.55;
const FAR: [f32; 3] = [1.9, 1.3, 1.6];
const OFTEN: [f32; 3] = [71.0, 53.0, 47.0];
/// Seconds until one hears as well as before, and what is left of every sound at worst.
const DEAF_FOR: f32 = 4.0;
const DULL: f32 = 0.22;

/// What somebody feels of the blasts around them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blasts {
    /// Seconds left, and how strongly.
    shakes: (f32, f32),
    /// How much is left of not hearing well, from 0 to 1.
    deaf: f32,
}

/// What this does where it goes off, by its number.
pub fn burst(what: Explosive) -> Option<Burst> {
    match what {
        Explosive::Grenade(kind) => {
            let all = placeholders::grenade_rules().ok()?;
            Some((*all.get(usize::from(kind))?)?.burst)
        }
        Explosive::Round(kind) => placeholders::bursts_of(kind),
    }
}

/// How far around it the blast hurts, in metres.
pub fn wide(what: Explosive) -> f32 {
    burst(what).map_or(3.0, |burst| f32::from(burst.wide) / 10.0)
}

impl Blasts {
    /// One has gone off so many metres away, which hurts as far as `wide`. `is_open` is whether nothing
    /// is in between.
    pub fn feel(&mut self, away: f32, wide: f32, is_open: bool) {
        let behind = if is_open { 1.0 } else { 0.5 };
        let near = |times: f32| (1.0 - away / (wide * times)).clamp(0.0, 1.0) * behind;
        let shakes = near(SHAKES);
        if shakes > self.shakes.0 / SHAKES_FOR * self.shakes.1 {
            self.shakes = (SHAKES_FOR, shakes * shakes);
        }
        self.deaf = self.deaf.max(near(DEAFENS));
    }

    pub fn update(&mut self, delta: f32) {
        self.shakes.0 = (self.shakes.0 - delta).max(0.0);
        self.deaf = (self.deaf - delta / DEAF_FOR).max(0.0);
    }

    /// How far the view is thrown aside, up, to the right and over, in degrees.
    pub fn shaken(&self, time: f32) -> [f32; 3] {
        let (left, much) = self.shakes;
        let part = left / SHAKES_FOR;
        std::array::from_fn(|i| (time * OFTEN[i]).sin() * FAR[i] * part * part * much)
    }

    /// What is left of every sound, from 0 to 1.
    pub fn hears(&self) -> f32 {
        1.0 - (1.0 - DULL) * (self.deaf * 1.6).min(1.0)
    }

    /// How loud the ringing in the ears begins.
    pub fn rings(&self) -> f32 {
        self.deaf
    }
}

/// How far it is from the eye.
pub fn away(eye: Vec3, at: Vec3) -> f32 {
    (at - eye).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearer_is_worse_and_it_is_soon_over() {
        let felt = |away, is_open| {
            let mut blasts = Blasts::default();
            blasts.feel(away, 4.0, is_open);
            (blasts.shakes.1, blasts.hears())
        };
        let (near, far) = (felt(2.0, true), felt(8.0, true));
        assert!(near.0 > far.0 && near.1 < far.1, "{near:?} {far:?}");
        assert!(felt(2.0, false).0 < near.0, "behind a wall");
        assert_eq!(felt(40.0, true), (0.0, 1.0));
        let mut blasts = Blasts::default();
        blasts.feel(1.0, 4.0, true);
        for _ in 0..60 * 5 {
            blasts.update(1.0 / 60.0);
        }
        assert_eq!(blasts.hears(), 1.0);
        assert_eq!(blasts.shaken(1.0), [0.0; 3]);
    }
}
