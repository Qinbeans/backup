//! Where the player has gone: footprints, which last for a while.

use crate::STEP_RATE;
use crate::level::{BLOCK_SIZE, Level, Surface};
use crate::player::Player;
use crate::utils::vec3::Vec3;

/// As many are remembered, and one is made so often, in steps.
const MOST: usize = 48;
const EVERY: u64 = STEP_RATE as u64 * 3;
/// How far from the last one, in metres.
const APART: f32 = 3.0;
/// Whoever goes no faster than this, in metres a second, leaves hardly any.
const QUIET: f32 = 2.0;
/// How near one has to be to find one, in metres, and one that can hardly be seen.
const FOUND: [f32; 2] = [11.0, 2.5];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Print {
    pub at: Vec3,
    /// In which step it was made.
    pub made: u32,
    is_faint: bool,
}

/// The prints of the player, one in the place of the oldest each time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    prints: [Option<Print>; MOST],
    next: u8,
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            prints: [None; MOST],
            next: 0,
        }
    }
}

impl Trail {
    /// Leave one now and then.
    pub(crate) fn lay(&mut self, level: &Level, player: &Player, step: u64) {
        let at = player.position;
        if step % EVERY != 0 || !player.stands || player.health.is_dead() {
            return;
        }
        let last = (usize::from(self.next) + MOST - 1) % MOST;
        if self.prints[last].is_some_and(|last| (last.at - at).length() < APART) {
            return;
        }
        // None are left in a stream.
        let under = at - Vec3::new(0.0, BLOCK_SIZE / 2.0, 0.0);
        if level.surface(under) == Surface::Water {
            return;
        }
        self.prints[usize::from(self.next)] = Some(Print {
            at,
            made: step as u32,
            is_faint: player.velocity.length() < QUIET,
        });
        self.next = (self.next + 1) % MOST as u8;
    }

    /// The newest that can be found from a place and was made after `followed`, and where the next
    /// one is that was made after it.
    pub(crate) fn found(&self, from: Vec3, followed: u32) -> Option<(Print, Vec3)> {
        let all = || self.prints.iter().flatten();
        let near = all().filter(|print| {
            let within = FOUND[usize::from(print.is_faint)];
            print.made > followed && (print.at - from).length() < within
        });
        let found = near.max_by_key(|print| print.made)?;
        let later = all().filter(|print| print.made > found.made);
        let next = later.min_by_key(|print| print.made);
        Some((*found, next.unwrap_or(found).at))
    }

    /// Everything about it as numbers, to compare it by. There are none where nobody follows it.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        self.prints.iter().flatten().flat_map(|print| {
            let Print { at, made, is_faint } = print;
            let [x, y, z] = [at.x, at.y, at.z].map(f32::to_bits);
            [x, y, z, *made, (*is_faint).into()]
        })
    }
}
