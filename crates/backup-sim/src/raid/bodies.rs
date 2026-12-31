//! Bodies do not lie there for the whole raid. Once everybody has gone away from one, it is gone after a
//! while: sooner if somebody has gone through its things.

use super::Raid;
use super::waves::is_seen;
use crate::STEP_RATE;
use crate::enemies::{Enemy, nearest};
use crate::protocol::MOST_ENEMIES;
use crate::utils::vec3::Vec3;

/// As near to a player as this, in metres, it stays, as whatever was put down does.
const STAYS_WITHIN: f32 = 15.0;
/// And this near if somebody could see it. Nobody is to see how it vanishes.
const SEEN_WITHIN: f32 = 70.0;
/// Seconds for which everybody has to be further away if somebody has gone through its things, and if
/// nobody has.
const SEARCHED: u16 = 2 * 60;
const UNTOUCHED: u16 = 5 * 60;
/// The same for a boss and those who guard them, whose things are worth coming back for.
const OF_BOSS: u16 = 10 * 60;

/// What is known of those who have died, by their numbers.
#[derive(Clone, Debug)]
pub(super) struct Bodies {
    /// Seconds for which everybody has been away from it.
    left: [u16; MOST_ENEMIES],
    /// Somebody has gone through its things.
    searched: [bool; MOST_ENEMIES],
    /// The step at which whoever lay there had died. Without one, nothing has vanished there.
    vanished: [Option<u64>; MOST_ENEMIES],
}

impl Default for Bodies {
    fn default() -> Self {
        Self {
            left: [0; MOST_ENEMIES],
            searched: [false; MOST_ENEMIES],
            vanished: [None; MOST_ENEMIES],
        }
    }
}

impl Bodies {
    /// Somebody new has this number.
    pub(super) fn forget(&mut self, number: usize) {
        (self.left[number], self.searched[number]) = (0, false);
        self.vanished[number] = None;
    }

    /// Whether there is nothing more to find on this body, as far as the rules know.
    pub(super) fn is_searched(&self, number: usize, one: &Enemy) -> bool {
        self.searched[number] || !one.has_things()
    }

    /// When whoever had this number has died, if their body has vanished.
    pub(super) fn vanished(&self, number: usize) -> Option<u64> {
        self.vanished[number]
    }
}

impl Raid {
    /// A player goes through the things of a dead enemy.
    pub fn searched(&mut self, number: u8) {
        let number = usize::from(number);
        let one = self.state.enemies.get(number).and_then(Option::as_ref);
        if one.is_some_and(Enemy::is_dead) {
            self.bodies.searched[number] = true;
        }
    }

    /// Each body is looked at once a second.
    pub(super) fn let_bodies_vanish(&mut self) {
        // On the range and in a room to try things out in, everything stays.
        if self.waves.is_empty() {
            return;
        }
        let every = STEP_RATE as usize;
        let turn = (self.state.step % every as u64) as usize;
        let mut players: Option<Vec<Vec3>> = None;
        for number in (turn..MOST_ENEMIES).step_by(every) {
            let Some(one) = self.state.enemies[number].filter(Enemy::is_dead) else {
                continue;
            };
            let players = players.get_or_insert_with(|| {
                let living = self.state.players.living();
                living.map(|(_, one)| one.player.position).collect()
            });
            let away = nearest(players, one.position);
            if away <= STAYS_WITHIN {
                self.bodies.left[number] = 0;
                continue;
            }
            let left = self.bodies.left[number].saturating_add(1);
            self.bodies.left[number] = left;
            let lasts = match self.bodies.is_searched(number, &one) {
                true => SEARCHED,
                false if self.boss.has(number) => OF_BOSS,
                false => UNTOUCHED,
            };
            if left >= lasts
                && !(away <= SEEN_WITHIN && is_seen(&self.level, players, &one))
                && !one.is_missed(&self.state.enemies)
            {
                let died = self.state.step.saturating_sub(one.since.into());
                self.bodies.vanished[number] = Some(died);
                self.state.enemies[number] = None;
            }
        }
    }
}
