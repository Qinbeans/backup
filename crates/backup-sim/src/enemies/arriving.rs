//! Where an enemy comes into a raid.

use super::{Enemy, Kind};
use crate::level::{Level, Paths};
use crate::player::EYE_HEIGHT;
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// So many places are tried at random. In a large level there is no time to look at all.
const TRIES: usize = 60;
/// No small level names more places than this.
const MANY: usize = 300;
/// So far from a place where enemies come from somebody large can stand instead, in metres.
const NARROW: f32 = 1.2;

/// How far it is from a place to the nearest of some others.
pub(crate) fn nearest(of: &[Vec3], to: Vec3) -> f32 {
    let away = of.iter().map(|at| (to - *at).length());
    away.fold(f32::INFINITY, f32::min)
}

impl Enemy {
    /// One of the places where enemies come from, or any if the level names none: out of sight
    /// from all of `seen_from`, where the players stand, not too near to any, and not too long a way
    /// from the first of them. The later ones are left out if there is no such place, the last one
    /// first.
    pub fn somewhere(
        kind: Kind,
        level: &Level,
        paths: &mut Paths,
        seen_from: &[Vec3],
        seed: u64,
    ) -> Option<Self> {
        let mut rng = Rng::new(seed ^ 0x57_4f52_4b45);
        let mut places = level.arrivals.places.clone();
        // Somebody large does not get out of every one of them.
        let first_of_them = *seen_from.first()?;
        let away = |at: Vec3| nearest(seen_from, at);
        // Of very many only those are looked at that are near enough.
        if places.len() > MANY {
            let within = level.arrivals.near..level.arrivals.far;
            let some = |at: &&Vec3| within.contains(&(**at - first_of_them).length());
            let some: Vec<Vec3> = places.iter().filter(some).copied().collect();
            if !some.is_empty() {
                places = some;
            }
        }
        let named = places.len();
        places.retain_mut(|at| match paths.stands(*at, NARROW) {
            Some(place) => {
                if kind.body.is_stuck(level, *at) {
                    *at = place;
                }
                true
            }
            None => false,
        });
        if places.len() * 2 < named || named == 0 {
            places.extend((0..TRIES).filter_map(|_| paths.anywhere(&mut rng)));
        }
        if named > 0 {
            // In any order.
            for i in (1..places.len()).rev() {
                places.swap(i, rng.below(i as u32 + 1) as usize);
            }
        }
        // Neither its head nor its knees.
        let is_hidden = |at: Vec3| {
            let eyes = seen_from
                .iter()
                .map(|from| *from + Vec3::new(0.0, EYE_HEIGHT, 0.0));
            let parts = [kind.eyes, kind.eyes / 3.0].map(|up| at + Vec3::new(0.0, up, 0.0));
            eyes.into_iter()
                .all(|eye| parts.iter().all(|part| !level.is_open(eye, *part)))
        };
        let fit = |at: &Vec3| away(*at) >= level.arrivals.near && is_hidden(*at);
        let mut first = None;
        let near = places.iter().copied().filter(fit).find(|at| {
            first = first.or(Some(*at));
            let far = paths.far(level, *at, first_of_them);
            far.is_some_and(|far| far <= level.arrivals.far)
        });
        let furthest = || {
            let all = places.iter().copied();
            all.max_by(|a, b| away(*a).total_cmp(&away(*b)))
        };
        let place = near.or(first).or_else(furthest)?;
        let facing = Turn(rng.below(1 << 16) as u16);
        Some(Self::new(kind, place, facing))
    }
}
