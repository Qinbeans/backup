//! Where an enemy comes into a raid.

use super::{Enemy, Kind};
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// So many places are tried at random. In a large level there is no time to look at all.
const TRIES: usize = 60;

impl Enemy {
    /// One of the places where enemies come from, or any if the level names none: out of sight
    /// from `seen_from`, where a player stands, not too near, and not too long a way from
    /// there. The later ones are left out if there is no such place, the last one first.
    pub fn somewhere(
        kind: Kind,
        level: &Level,
        paths: &mut Paths,
        seen_from: Vec3,
        seed: u64,
    ) -> Option<Self> {
        let mut rng = Rng::new(seed ^ 0x57_4f52_4b45);
        let mut places = level.arrivals.places.clone();
        if places.is_empty() {
            places.extend((0..TRIES).filter_map(|_| paths.anywhere(&mut rng)));
        } else {
            // In any order.
            for i in (1..places.len()).rev() {
                places.swap(i, rng.below(i as u32 + 1) as usize);
            }
        }
        let away = |at: Vec3| (at - seen_from).length();
        // Neither its head nor its knees.
        let is_hidden = |at: Vec3| {
            let eye = seen_from + Vec3::new(0.0, kind.eyes, 0.0);
            let mut parts = [kind.eyes, kind.eyes / 3.0].into_iter();
            parts.all(|up| !level.is_open(eye, at + Vec3::new(0.0, up, 0.0)))
        };
        let fit = |at: &Vec3| away(*at) >= level.arrivals.near && is_hidden(*at);
        let good: Vec<Vec3> = places.iter().copied().filter(fit).collect();
        let near = good.iter().copied().find(|at| {
            let far = paths.far(level, *at, seen_from);
            far.is_some_and(|far| far <= level.arrivals.far)
        });
        let furthest = || {
            let all = places.iter().copied();
            all.max_by(|a, b| away(*a).total_cmp(&away(*b)))
        };
        let place = near.or(good.first().copied()).or_else(furthest)?;
        let facing = Turn(rng.below(1 << 16) as u16);
        Some(Self::new(kind, place, facing))
    }
}
