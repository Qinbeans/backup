//! Where whoever hunts begins: all over the level, far from the player and from each other.

use super::{Role, eye};
use crate::enemies::{Enemy, Kind};
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How far from the player at least, in metres, and from others who hunt.
const AWAY: f32 = 130.0;
const APART: f32 = 95.0;
/// Whoever is further than this may be seen from where the player is, if there is no other place.
const FAR: f32 = 240.0;
/// So many places are drawn.
const DRAWN: usize = 80;
/// Two who belong together are this near each other, in metres.
const TOGETHER: f32 = 4.0;

impl Enemy {
    /// Somebody who hunts, near another one if there is one they belong to, or else where nobody
    /// is. None if there is no such place.
    pub(crate) fn who_hunts(
        kind: Kind,
        level: &Level,
        paths: &Paths,
        player: Vec3,
        others: &[Vec3],
        beside: Option<Vec3>,
        seed: u64,
    ) -> Option<Self> {
        let mut rng = Rng::new(seed ^ 0x48_554e_5453);
        let place = match beside {
            Some(beside) => paths.anywhere_near(beside, TOGETHER, &mut rng),
            None => {
                let is_sniper = kind
                    .stalks
                    .is_some_and(|stalks| stalks.role == Role::Sniper);
                let places = match is_sniper && !level.lookouts.is_empty() {
                    true => &level.lookouts,
                    false => &level.arrivals.places,
                };
                let drawn = (0..DRAWN).filter_map(|_| {
                    let any = rng.below(places.len().max(1) as u32) as usize;
                    paths.stands(*places.get(any)?, 1.2)
                });
                let drawn: Vec<Vec3> = drawn.collect();
                let away = |at: Vec3| (at - player).length();
                let is_free = |at: Vec3, apart: f32| {
                    others.iter().all(|other| (*other - at).length() > apart)
                };
                let is_hidden = |at: Vec3| !level.is_seen(eye(player), eye(at));
                let fits = |at: Vec3, apart: f32, from: f32| {
                    away(at) > AWAY && is_free(at, apart) && (away(at) > from || is_hidden(at))
                };
                // Best where nobody sees them from the beginning, however far that is.
                let mut tries = [
                    (APART, f32::MAX),
                    (APART / 2.0, f32::MAX),
                    (APART / 2.0, FAR),
                    (0.0, FAR),
                ]
                .into_iter();
                tries.find_map(|(apart, from)| {
                    let mut drawn = drawn.iter().copied();
                    drawn.find(|at| fits(*at, apart, from))
                })
            }
        };
        let facing = Turn(rng.below(1 << 16) as u16);
        place.map(|at| Self::new(kind, at, facing))
    }
}
