//! The way out. It is only open for a while.

use crate::STEP_RATE;
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// It is an oval as large as a person, in metres.
pub const WIDE: f32 = 1.0;
pub const HIGH: f32 = 1.95;
/// How near its middle one has to come to be gone: to the side, through it, and up or down.
const TAKES: (f32, f32, f32) = (0.55, 0.3, 1.0);
/// It never opens on top of somebody.
const AWAY: f32 = 3.0;
/// The longest way to it, in metres, and how many places are tried at random.
const WALKS: f32 = 40.0;
const TRIES: usize = 80;
/// Steps from the last death until it opens.
pub(super) const OPENS: u16 = (STEP_RATE * 2) as u16;
/// Steps for which it stays open, if nobody says otherwise, and for how many of them one is
/// warned.
pub(super) const STAYS: u32 = STEP_RATE * 60;
pub const WARNS: u32 = STEP_RATE * 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portal {
    /// On the floor below its middle.
    pub position: Vec3,
    /// Where one comes out of it. Either side is as good.
    pub facing: Turn,
    /// Steps since it opened, and until it closes.
    pub since: u32,
    pub left: u32,
    /// Somebody has gone through.
    pub is_taken: bool,
}

impl Portal {
    /// Anywhere with room for all of it that is not too long a way from the player.
    pub(super) fn open(
        level: &Level,
        paths: &mut Paths,
        player: Vec3,
        stays: u32,
        seed: u64,
    ) -> Option<Self> {
        let mut rng = Rng::new(seed ^ 0x45_5849_5245);
        let mut fits = |at: Vec3| {
            let ways = [
                (Turn::default(), Vec3::new(0.6, 0.0, 0.0)),
                (Turn(1 << 14), Vec3::new(0.0, 0.0, 0.6)),
            ];
            let first = rng.below(2) as usize;
            let mut ways = [ways[first], ways[1 - first]].into_iter();
            let way = ways.find(|(_, side)| {
                // And room to step into it.
                let through = Vec3::new(side.z, 0.0, side.x);
                let around = [*side, *side * -1.0, through, through * -1.0];
                around
                    .into_iter()
                    .all(|to| paths.is_flat(level, at, at + to))
            });
            way.map(|(facing, _)| (at, facing))
        };
        let away = |at: Vec3| (at - player).length() > AWAY;
        let mut any = Rng::new(seed ^ 0x4f_5554);
        let tried: Vec<Vec3> = (0..TRIES)
            .filter_map(|_| paths.anywhere(&mut any))
            .collect();
        let good: Vec<_> = tried
            .into_iter()
            .filter(|at| away(*at))
            .filter_map(&mut fits)
            .collect();
        // Whoever stays in a corner for long does not have to be lucky.
        let found = good
            .first()
            .copied()
            .or_else(|| paths.places().filter(|at| away(*at)).find_map(&mut fits))?;
        let near = good.into_iter().find(|(at, _)| {
            paths
                .far(level, *at, player)
                .is_some_and(|far| far <= WALKS)
        });
        let (position, facing) = near.unwrap_or(found);
        Some(Self {
            position,
            facing,
            since: 0,
            left: stays,
            is_taken: false,
        })
    }

    pub(super) fn takes(&self, at: Vec3) -> bool {
        let to = at - self.position;
        let (sin, cos) = self.facing.sin_cos();
        let (aside, through) = (to.x * cos + to.z * sin, to.x * sin - to.z * cos);
        aside.abs() < TAKES.0 && through.abs() < TAKES.1 && to.y.abs() < TAKES.2
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Vec3 { x, y, z } = self.position;
        let floats = [x, y, z].map(f32::to_bits).into_iter();
        let facing = u32::from(self.facing.0);
        floats.chain([facing, self.since, self.left, self.is_taken.into()])
    }
}
