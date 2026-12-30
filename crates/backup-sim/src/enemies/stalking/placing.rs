//! Where whoever hunts begins: all over the level, far from the players and from each other.

use super::{Role, eye};
use crate::enemies::{Enemy, Kind, nearest};
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How far from every player at least, in metres, and from others who hunt.
const AWAY: f32 = 130.0;
const APART: f32 = 95.0;
/// Whoever is after one player for as long as it takes begins further from all of them than these, the first if
/// there is such a place.
const FAR_OFF: [f32; 3] = [380.0, 280.0, AWAY];
/// Whoever is further than this may be seen from where the player is, if there is no other place.
const FAR: f32 = 240.0;
/// So many places are drawn.
const DRAWN: usize = 80;
/// Animals are this far from the player when they come, in metres.
const GAME_AWAY: f32 = 32.0;
/// Two who belong together are this near each other, in metres.
const TOGETHER: f32 = 4.0;
/// The same for those who stand guard.
const AROUND: f32 = 8.0;

impl Enemy {
    /// Somebody who hunts, near another one if there is one they belong to, or at a place of their own,
    /// or else where nobody is. None if there is no such place.
    pub(crate) fn who_hunts(
        kind: Kind,
        level: &Level,
        paths: &Paths,
        players: &[Vec3],
        others: &[Vec3],
        (beside, own): (Option<Vec3>, Option<Vec3>),
        seed: u64,
    ) -> Option<Self> {
        let mut rng = Rng::new(seed ^ 0x48_554e_5453);
        let is_hidden = |at: Vec3| {
            let mut players = players.iter();
            players.all(|player| !level.is_seen(eye(*player), eye(at)))
        };
        let role = kind.stalks.map(|stalks| stalks.role);
        let is_guard = matches!(role, Some(Role::Guard { .. }));
        let together = if is_guard { AROUND } else { TOGETHER };
        let place = match beside {
            Some(beside) => paths.anywhere_near(beside, together, &mut rng),
            None if own.is_some() => own.and_then(|own| paths.stands(own, 6.0)),
            None if kind.flees.is_some() => {
                let drawn = (0..DRAWN).filter_map(|_| paths.anywhere(&mut rng));
                // Under the sky, and not on a roof or in a house.
                let up = Vec3::new(0.0, 1.0, 0.0);
                let is_outside = |at: &Vec3| !level.first_hit(eye(*at), up).block.is_solid();
                let away = |at: &Vec3| nearest(players, *at);
                let drawn = drawn.filter(is_outside);
                let mut drawn = drawn.filter(|at| away(at) > GAME_AWAY);
                let hidden = |at: &Vec3| is_hidden(*at);
                drawn.find(|at| away(at) > AWAY || hidden(at))
            }
            None if matches!(role, Some(Role::Stalker { .. }))
                && !level.arrivals.places.is_empty() =>
            {
                let places = &level.arrivals.places;
                let drawn = (0..DRAWN).filter_map(|_| {
                    paths.stands(places[rng.below(places.len() as u32) as usize], 1.2)
                });
                let drawn: Vec<Vec3> = drawn.collect();
                let from = |far: f32| {
                    let mut drawn = drawn.iter().copied();
                    drawn.find(|at| nearest(players, *at) > far && is_hidden(*at))
                };
                let all = || drawn.iter().copied();
                let away = |at: &Vec3| nearest(players, *at);
                let furthest = || all().max_by(|a, b| away(a).total_cmp(&away(b)));
                FAR_OFF.into_iter().find_map(from).or_else(furthest)
            }
            None => {
                let is_sniper = role == Some(Role::Sniper);
                let places = match is_sniper && !level.lookouts.is_empty() {
                    true => &level.lookouts,
                    false => &level.arrivals.places,
                };
                let drawn = (0..DRAWN).filter_map(|_| {
                    let any = rng.below(places.len().max(1) as u32) as usize;
                    paths.stands(*places.get(any)?, 1.2)
                });
                let drawn: Vec<Vec3> = drawn.collect();
                let away = |at: Vec3| nearest(players, at);
                let is_free = |at: Vec3, apart: f32| {
                    others.iter().all(|other| (*other - at).length() > apart)
                };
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
