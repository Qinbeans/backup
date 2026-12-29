//! The way out. It is only open for a while.

use crate::STEP_RATE;
use crate::enemies::nearest;
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// It is an oval as large as a person, in metres.
pub const WIDE: f32 = 1.0;
pub const HIGH: f32 = 1.95;
/// How near its middle one has to come to be gone: to the side, through it, and up or down.
const TAKES: (f32, f32, f32) = (0.55, 0.3, 1.0);
/// It never opens on top of somebody.
const AWAY: f32 = 3.0;
/// The longest way to it, in metres, and how many places are tried at random. Where there are
/// several, whoever sets out at once and walks gets to the nearest: so many metres a second.
const WALKS: f32 = 40.0;
const WALKS_A_SECOND: f32 = 2.7;
const TRIES: usize = 80;
/// Steps from the last death until it opens.
pub(super) const OPENS: u16 = (STEP_RATE * 2) as u16;
/// Steps for which it stays open, if nobody says otherwise, and for how many of them one is
/// warned.
pub(super) const STAYS: u32 = STEP_RATE * 60;
pub const WARNS: u32 = STEP_RATE * 10;
/// As many of them can be open at once.
pub const MOST_PORTALS: usize = 5;
/// How high above it the sky has to be open, in metres, where there are several: they are looked
/// for from afar.
const SKY: f32 = 60.0;

/// How many ways out open at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaysOut {
    /// From so many to so many, another number each time.
    pub least: usize,
    pub most: usize,
    /// How far each is from the others at least, in metres, if there is room for that.
    pub apart: f32,
    /// Steps for which they stay open.
    pub stays: u32,
}

impl Default for WaysOut {
    fn default() -> Self {
        Self {
            least: 1,
            most: 1,
            apart: 0.0,
            stays: STAYS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portal {
    /// On the floor below its middle.
    pub position: Vec3,
    /// Where one comes out of it. Either side is as good.
    pub facing: Turn,
    /// Steps since it opened, and until it closes.
    pub since: u32,
    pub left: u32,
    /// Somebody has gone through. It stays open for the others.
    pub is_taken: bool,
}

impl Portal {
    /// Anywhere with room for all of it, and the first not too long a way from every player, or from
    /// the first of them if they are too far from each other. More than one are far from each other,
    /// wherever that is.
    pub(super) fn open(
        level: &Level,
        paths: &mut Paths,
        players: &[Vec3],
        ways_out: WaysOut,
        seed: u64,
    ) -> [Option<Self>; MOST_PORTALS] {
        let WaysOut {
            least,
            most,
            apart,
            stays,
        } = ways_out;
        let more = Rng::new(seed ^ 0x4d41_4e59).below((most - least + 1) as u32);
        let count = least + more as usize;
        let mut open = [None; MOST_PORTALS];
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
        let away = |at: Vec3| nearest(players, at) > AWAY && !level.is_guarded(at);
        let mut any = Rng::new(seed ^ 0x4f_5554);
        let tried: Vec<Vec3> = (0..TRIES * count * count.min(3))
            .filter_map(|_| paths.anywhere(&mut any))
            .collect();
        let good: Vec<_> = tried
            .into_iter()
            .filter(|at| away(*at))
            .filter_map(&mut fits)
            .filter(|(at, _)| count == 1 || is_under_sky(level, *at))
            .collect();
        // Whoever stays in a corner for long does not have to be lucky.
        let found = good
            .first()
            .copied()
            .or_else(|| paths.places().filter(|at| away(*at)).find_map(&mut fits));
        let Some(found) = found else {
            return open;
        };
        // Where they are far apart, everything is.
        let walks = match most {
            1 => WALKS,
            _ => WALKS.max((stays / STEP_RATE) as f32 * WALKS_A_SECOND),
        };
        let mut is_near = |at: Vec3, player: &Vec3| {
            let far = paths.far(level, at, *player);
            far.is_some_and(|far| far <= walks)
        };
        let mut all = good.iter().copied();
        let near = all.find(|(at, _)| players.iter().all(|player| is_near(*at, player)));
        // Alone it would be the same once more.
        let first = players.first().filter(|_| players.len() > 1);
        let near = near.or_else(|| {
            let mut all = good.iter().copied();
            first.and_then(|first| all.find(|(at, _)| is_near(*at, first)))
        });
        let mut next = Some(near.unwrap_or(found));
        for i in 0..count {
            open[i] = next.map(|(position, facing)| Self {
                position,
                facing,
                since: 0,
                left: stays,
                is_taken: false,
            });
            // The first in a row of any that is far enough from those before it, or the furthest.
            let others = || open.iter().flatten();
            let off = |at: Vec3| {
                let all = others().map(|other| (at - other.position).length());
                all.fold(f32::INFINITY, f32::min)
            };
            let free = |(at, _): &&(Vec3, Turn)| off(*at) > AWAY;
            let furthest = || {
                let all = good.iter().filter(free);
                all.max_by(|a, b| off(a.0).total_cmp(&off(b.0)))
            };
            let far = good.iter().find(|(at, _)| off(*at) >= apart.max(AWAY));
            next = far.or_else(furthest).copied();
        }
        open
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

fn is_under_sky(level: &Level, at: Vec3) -> bool {
    level.is_open(
        at + Vec3::new(0.0, HIGH, 0.0),
        at + Vec3::new(0.0, SKY, 0.0),
    )
}

wire!(struct Portal { position, facing, since, left, is_taken });
