//! What a blast does to whoever is near it and lives: they are dazed, and for a moment everything sounds
//! far away.

mod concussion;

use backup_sim::explosives::{Burst, Explosive};
use backup_sim::utils::vec3::Vec3;

use crate::content::placeholders;
use crate::render::shaders::Double;
use concussion::Concussion;

/// One hears badly within this many times the reach of the blast.
const DEAFENS: f32 = 2.4;
/// Seconds until one hears as well as before, and what is left of every sound at worst.
const DEAF_FOR: f32 = 4.0;
const DULL: f32 = 0.22;

/// What somebody feels of the blasts around them.
/// How much of the strongest blast it is to be run into, from 0 to 1.
const RAMMED: f32 = 0.75;
/// Whoever is as near as this to somebody who ran into someone was hit, in metres.
pub const RAMS: f32 = 2.2;

#[derive(Clone, Copy, Debug, Default)]
pub struct Blasts {
    dazed: Concussion,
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

impl Blasts {
    /// One has gone off so many metres away. `open` is how much of one it gets to past what is in between,
    /// from 0 to 1.
    pub fn feel(&mut self, burst: &Burst, away: f32, open: f32) {
        self.dazed.feel(burst, away, open);
        let near = 1.0 - away / (f32::from(burst.wide) / 10.0 * DEAFENS);
        let deaf = near.clamp(0.0, 1.0) * (0.5 + 0.5 * open);
        self.deaf = self.deaf.max(deaf);
    }

    /// Somebody large ran into one.
    pub fn ram(&mut self) {
        self.dazed.ram(RAMMED);
        self.deaf = self.deaf.max(RAMMED / 2.0);
    }

    pub fn update(&mut self, delta: f32) {
        self.dazed.update(delta);
        self.deaf = (self.deaf - delta / DEAF_FOR).max(0.0);
    }

    /// How far the view is thrown aside, up, to the right and over, in degrees. `share` is how much of it
    /// one wants, from 0 to 1.
    pub fn shaken(&self, time: f32, share: f32) -> [f32; 3] {
        self.dazed.shaken(time, share)
    }

    /// The second picture that one sees of the world, if there is one.
    pub fn doubled(&self, time: f32, share: f32) -> Option<Double> {
        self.dazed.doubled(time, share)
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
    fn nearer_is_louder_and_one_soon_hears_again() {
        let burst = Burst {
            damage: 110,
            wide: 40,
            splinters: Default::default(),
        };
        let felt = |away, open| {
            let mut blasts = Blasts::default();
            blasts.feel(&burst, away, open);
            blasts
        };
        assert!(felt(2.0, 1.0).hears() < felt(8.0, 1.0).hears());
        assert!(
            felt(6.0, 0.0).hears() > felt(6.0, 1.0).hears(),
            "behind a wall"
        );
        assert_eq!(felt(40.0, 1.0).hears(), 1.0);
        let mut blasts = felt(1.0, 1.0);
        for _ in 0..60 * 5 {
            blasts.update(1.0 / 60.0);
        }
        assert_eq!(blasts.hears(), 1.0);
        assert_eq!(blasts.shaken(1.0, 1.0), [0.0; 3]);
    }
}
