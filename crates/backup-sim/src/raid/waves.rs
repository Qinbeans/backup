//! Who comes when. One wave follows another, with a way out between them, until the last,
//! which does not end. In a large level a wave is over after so many kills, and whoever is
//! killed or lost is followed by somebody else.

use super::{Raid, portal};
use crate::STEP_RATE;
use crate::enemies::{Enemy, Kind, Role, nearest};
use crate::level::Level;
use crate::player::EYE_HEIGHT;
use crate::protocol::{Event, Events};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// Enemies that belong together.
#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    pub who: Vec<Kind>,
    /// So many are there at once, and then one more after each so many steps.
    pub together: usize,
    pub every: u32,
    /// After so many steps it is over, whoever is still alive.
    pub lasts: u32,
    /// Or it is over after so many kills, however long that takes, and they keep coming.
    pub hunt: Option<Hunt>,
}

/// A wave of which not everybody has to be found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hunt {
    /// How many the players have to kill together. Whoever is not of the wave counts too, but nobody whom
    /// another enemy has killed.
    pub kills: u16,
    /// So many are alive at once at most, with those that are left of the waves before.
    pub most: usize,
}

/// Those that come for whoever is still there after all the waves. They know where to go, and
/// there are always more of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flood {
    /// The kinds that come, in turns.
    pub who: Vec<Kind>,
    /// Steps from one to the next.
    pub every: u32,
}

/// So many of a hundred who come for a player in a wave of kills know where that player is. The others
/// look around somewhere near there, and have to find them.
const TOLD: u32 = 35;
/// That is so far from the player, as a part of how far off they appear at least.
const LOOKS: [f32; 2] = [0.6, 1.6];
const TRIES: u32 = 8;
/// Whoever has found nobody looks on every so many steps, around where a player is by then, and nearer.
const LOOKS_ON: u32 = STEP_RATE * 8;
const NEARER: [f32; 2] = [0.3, 0.9];

/// Whoever knows nothing of any player and is further than this from all, in metres, makes room for
/// somebody nearer.
const LOST: f32 = 90.0;
/// A body makes room for somebody else after so many steps, from so far away, in metres. Out of
/// sight it does so sooner, and nearer. If nobody else is there it only must not be the one that
/// the player searches.
const LIES: u16 = (STEP_RATE * 60) as u16;
const LEFT_ALONE: f32 = 70.0;
const LIES_HIDDEN: u16 = (STEP_RATE * 20) as u16;
const ASIDE: f32 = 8.0;
const BESIDE: f32 = 3.0;

/// How many of the flood there can be at once.
pub const MOST_OF_FLOOD: usize = 8;

impl Wave {
    /// All of them at once, for as long as it takes.
    pub fn at_once(who: Vec<Kind>) -> Self {
        Self {
            together: who.len(),
            who,
            every: STEP_RATE,
            lasts: u32::MAX,
            hunt: None,
        }
    }

    /// How many of them are there after so many steps.
    pub(super) fn come(&self, since: u32) -> usize {
        let more = since / self.every.max(1);
        (self.together + more as usize).min(self.who.len())
    }
}

/// Whether any of the players could see somebody of this kind who stands or lies there.
pub(super) fn is_seen(level: &Level, players: &[Vec3], enemy: &Enemy) -> bool {
    let up = |up| Vec3::new(0.0, up, 0.0);
    let parts = [enemy.kind().eyes, 0.3].map(|high| enemy.position + up(high));
    let mut eyes = players.iter().map(|player| *player + up(EYE_HEIGHT));
    eyes.any(|eye| parts.iter().any(|part| level.is_seen(eye, *part)))
}

impl Raid {
    /// One step of a wave that is over after so many kills. Returns whether it is.
    pub(super) fn hunt_on(&mut self, number: usize, since: u32, events: &Events) -> bool {
        let Some(wave) = self.waves.get(number) else {
            return false;
        };
        let Some(hunt) = wave.hunt else { return false };
        let (together, every) = (wave.together as u32, wave.every.max(1));
        // Animals are nobody's enemies.
        let is_game = |who: u8| {
            let one = self.state.enemies[usize::from(who)].as_ref();
            one.is_some_and(Enemy::is_game)
        };
        // It does not matter which of the players it was. Whoever is killed by another enemy dies in an
        // [`Event::Crossfire`], and does not count.
        let is_kill = |event: &&Event| match event {
            Event::Wounded { who, wound, .. } => wound.killed && !is_game(*who),
            _ => false,
        };
        let killed = events
            .all
            .iter()
            .map(|told| &told.event)
            .filter(is_kill)
            .count() as u16;
        let left = match self.state.kills_left {
            Some(left) => left.saturating_sub(killed),
            None => hunt.kills,
        };
        self.state.kills_left = Some(left);
        if left == 0 {
            // The last one falls first.
            let mut dead = self.state.enemies.iter().flatten();
            return dead.all(|one| !one.is_dead() || one.since >= portal::OPENS);
        }
        self.look_on();
        // The first of them one after the other, as each needs a place.
        if since < together || since % every == 0 {
            self.send_one(number, hunt.most);
        }
        false
    }

    /// One more of this wave comes for one of the players, if there is room.
    fn send_one(&mut self, number: usize, most: usize) {
        let first: usize = self.waves[..number].iter().map(|w| w.who.len()).sum();
        let last = first + self.waves[number].who.len();
        let players = self.whom_for(first).into_iter().map(|(_, at)| at);
        let players: Vec<Vec3> = players.collect();
        let enemies = &self.state.enemies;
        let away = |enemy: &Enemy| nearest(&players, enemy.position);
        let alive = |enemy: &&Enemy| !enemy.is_dead();
        let mut there = enemies[..last].iter().flatten().filter(alive).count();
        if there >= most {
            let is_lost = |enemy: &Enemy| {
                !enemy.is_dead()
                    && !enemy.knows_of_somebody()
                    && enemy.foe().is_player()
                    && away(enemy) > LOST
                    && !is_seen(&self.level, &players, enemy)
            };
            let all = enemies[..last].iter().enumerate();
            let lost =
                all.filter_map(|(i, one)| Some((i, away(one.as_ref().filter(|e| is_lost(e))?))));
            let Some((i, _)) = lost.max_by(|(_, a), (_, b)| a.total_cmp(b)) else {
                return;
            };
            self.state.enemies[i] = None;
            there -= 1;
        }
        // First those who have not been there, and then the places of the dead.
        let has_room = |i: usize, enemy: &Enemy| {
            let (far, since) = (away(enemy), enemy.since);
            // Whom nobody has searched keeps their things a little longer, unless nobody else is there.
            if there > 0 && since < LIES && !self.bodies.is_searched(i, enemy) {
                return false;
            }
            let is_hidden = far > ASIDE && !is_seen(&self.level, &players, enemy);
            enemy.is_dead()
                && (far > LEFT_ALONE && since >= LIES
                    || since >= LIES_HIDDEN && (is_hidden || there == 0 && far > BESIDE))
        };
        let own = || (first..last).zip(&self.state.enemies[first..last]);
        let comes = |i: usize| !self.waits(&self.waves[number].who[i - first]);
        let vanished = |i: usize| self.bodies.vanished(i);
        let new = own().find(|(i, one)| one.is_none() && vanished(*i).is_none() && comes(*i));
        let new = new.map(|(i, _)| i);
        let is_only_one = |i: usize| {
            let kind = &self.waves[number].who[i - first];
            kind.stalks.is_some_and(|s| s.role == Role::Elite)
        };
        // Whoever has been dead for the longest. Best nobody loses anything by that.
        let oldest = || {
            let dead = own().filter_map(|(i, one)| match one {
                Some(one) => {
                    let died = self.state.step.saturating_sub(one.since.into());
                    has_room(i, one).then_some((!self.bodies.is_searched(i, one), died, i))
                }
                None => Some((false, vanished(i)?, i)),
            });
            let dead = dead.filter(|(_, _, i)| !is_only_one(*i));
            dead.min().map(|(_, _, i)| i)
        };
        if let Some(i) = new.or_else(oldest) {
            let kind = self.waves[number].who[i - first];
            let whom = self.whom_for(i);
            let one = self.somewhere(kind, i, &whom);
            let from = whom.first().map(|(_, at)| *at);
            self.put(i, one.zip(from).map(|(one, from)| self.sent_out(one, from)));
        }
    }

    /// Where somebody new goes first: to one of another faction, to the player, or to some place
    /// around there. If all of them came straight for the player, there would be no end to it.
    fn sent_out(&self, one: Enemy, player: Vec3) -> Enemy {
        let one = self.sent(one, player);
        if !one.foe().is_player() {
            return one;
        }
        let own = u64::from(one.number()) << 40;
        let mut rng =
            Rng::new(Rng::new(self.seed ^ 0x504c_4143_4553).next_u64() ^ self.state.step ^ own);
        if rng.below(100) < TOLD {
            return one.sent_to(player);
        }
        let place = self.place_around(&one, player, LOOKS, &mut rng);
        one.sent_to(place.unwrap_or(player))
    }

    /// Some place in the surroundings of a player that somebody could look for them at.
    fn place_around(
        &self,
        one: &Enemy,
        player: Vec3,
        far: [f32; 2],
        rng: &mut Rng,
    ) -> Option<Vec3> {
        let [least, most] = far.map(|part| part * self.level.arrivals.near);
        let mut all = self.paths.iter();
        let (_, paths) = all.find(|(body, _)| *body == one.kind().body)?;
        let mut places = (0..TRIES).filter_map(|_| paths.anywhere_near(player, most, rng));
        places.find(|at| (*at - player).length() >= least)
    }

    /// Whoever came for a player and has found nobody does not stay behind when that player goes on.
    /// They come along and look around there, still without knowing where it is.
    fn look_on(&mut self) {
        let players: Vec<Vec3> = self.whom_for(0).into_iter().map(|(_, at)| at).collect();
        let far = NEARER[1] * self.level.arrivals.near;
        for i in 0..self.state.enemies.len() {
            // Not all of them in the same step.
            if (self.state.step + i as u64 * 41) % u64::from(LOOKS_ON) != 0 {
                continue;
            }
            let Some(one) = self.state.enemies[i].filter(Enemy::looks_on) else {
                continue;
            };
            let away = |player: &Vec3| (*player - one.position).length();
            let near = players.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
            let Some(player) = near.copied().filter(|player| away(player) > far) else {
                continue;
            };
            let own = (i as u64) << 40;
            let seed = Rng::new(self.seed ^ 0x4c4f_4f4b_4f4e).next_u64();
            let mut rng = Rng::new(seed ^ self.state.step ^ own);
            if let Some(place) = self.place_around(&one, player, NEARER, &mut rng) {
                self.state.enemies[i] = Some(one.sent_to(place));
            }
        }
    }
}
