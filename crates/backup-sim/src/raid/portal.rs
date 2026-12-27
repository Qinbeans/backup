//! The way out, and what happens to those who do not take it.

use crate::STEP_RATE;
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// It is an oval as large as a person, in metres.
pub const WIDE: f32 = 1.0;
pub const HIGH: f32 = 1.95;
/// How near its middle one has to come to be gone: to the side, and through it.
const TAKES: (f32, f32) = (0.55, 0.3);
/// It never opens on top of somebody.
const AWAY: f32 = 3.0;
/// Steps from the last death until it opens, and from then until the swarm comes.
pub(super) const OPENS: u16 = (STEP_RATE * 2) as u16;
pub(super) const PATIENCE: u32 = STEP_RATE * 45;
/// Steps from one of the swarm to the next.
pub(super) const NEXT_COMES: u32 = STEP_RATE * 3 / 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portal {
    /// On the floor below its middle.
    pub position: Vec3,
    /// Where one comes out of it. Either side is as good.
    pub facing: Turn,
    /// Steps since it opened.
    pub since: u32,
    /// Somebody has gone through.
    pub is_taken: bool,
}

impl Portal {
    /// Anywhere with room for all of it.
    pub(super) fn open(level: &Level, paths: &Paths, player: Vec3, seed: u64) -> Option<Self> {
        let mut rng = Rng::new(seed ^ 0x45_5849_5245);
        let mut fits = Vec::new();
        for at in paths.places().filter(|at| (*at - player).length() > AWAY) {
            for (facing, side) in [
                (Turn::default(), Vec3::new(0.6, 0.0, 0.0)),
                (Turn(1 << 14), Vec3::new(0.0, 0.0, 0.6)),
            ] {
                let clear = |to| paths.is_clear(level, at, at + to);
                // And room to step into it.
                let through = Vec3::new(side.z, 0.0, side.x);
                if clear(side) && clear(side * -1.0) && clear(through) && clear(through * -1.0) {
                    fits.push((at, facing));
                }
            }
        }
        let &(position, facing) = fits.get(rng.below(fits.len().max(1) as u32) as usize)?;
        Some(Self {
            position,
            facing,
            since: 0,
            is_taken: false,
        })
    }

    pub(super) fn takes(&self, at: Vec3) -> bool {
        let to = at - self.position;
        let (sin, cos) = self.facing.sin_cos();
        let (aside, through) = (to.x * cos + to.z * sin, to.x * sin - to.z * cos);
        aside.abs() < TAKES.0 && through.abs() < TAKES.1
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Vec3 { x, y, z } = self.position;
        let floats = [x, y, z].map(f32::to_bits).into_iter();
        let facing = u32::from(self.facing.0);
        floats.chain([facing, self.since, self.is_taken.into()])
    }
}
