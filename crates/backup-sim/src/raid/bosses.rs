//! The boss of a level: whoever comes with certain waves, and again if they were killed, with those who guard them.

use super::Raid;
use crate::STEP_RATE;
use crate::enemies::{Enemy, Kind, nearest};
use crate::level::BLOCK_SIZE;
use crate::protocol::{Event, Events, MOST_ENEMIES};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// How many can guard one of them.
pub const MOST_GUARDS: usize = 8;

/// They keep together by this number, which nobody else has.
const PARTY: u8 = u8::MAX;
/// They come so many steps after their wave has begun, and one after the other.
const AFTER: u32 = STEP_RATE * 4;
const EVERY: u64 = 4;
/// So far around whom they guard they appear, in metres, how far from each other, and at how many places they
/// are tried.
const AROUND: f32 = 7.0;
const APART: f32 = 1.5;
const TRIED: usize = 24;
/// So near to their own place whoever holds one appears, and not as near to a player as this, in metres.
const NEAR: f32 = 12.0;
const AWAY: f32 = 15.0;
/// So much further than they themselves their guards go, in metres.
const STANDS_BY: f32 = 10.0;

const UP: Vec3 = Vec3::new(0.0, 1.6, 0.0);

/// Who comes, when, and where.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boss {
    /// They themselves, and then those who guard them.
    pub who: Vec<Kind>,
    /// With which waves they come, of which the first has the number 1. 0 is from the beginning, and then they
    /// are somewhere far off each time, and know of nobody. After the first time they only come if they are dead.
    pub comes: Vec<u8>,
    pub place: Place,
    /// The number of the first of them.
    first: usize,
}

/// Where they come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Place {
    /// They come for the players.
    #[default]
    Anywhere,
    /// They stay around the place of the level that belongs to somebody.
    Guarded,
    /// Or around this one.
    At(Vec3),
}

/// How far it has got with them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Returns {
    /// How many times have been decided.
    pub times: u8,
    /// Who still has to appear of those who come now, one bit for each.
    pub left: u16,
}

wire!(struct Returns { times, left });

impl Returns {
    pub(crate) fn bytes(self) -> [u8; 3] {
        let [low, high] = self.left.to_le_bytes();
        [self.times, low, high]
    }
}

impl Boss {
    pub fn new(who: Vec<Kind>, comes: Vec<u8>, place: Place) -> Self {
        Self {
            who,
            comes,
            place,
            first: 0,
        }
    }

    /// How many numbers they need, as the bodies stay.
    fn many(&self) -> usize {
        self.who.len() * self.comes.len()
    }

    /// Whether this is the number of one of them, or of one of their guards.
    pub(super) fn has(&self, number: usize) -> bool {
        (self.first..self.first + self.many()).contains(&number)
    }

    /// Whether they walk about by themselves.
    fn roams(&self) -> bool {
        self.comes.first() == Some(&0)
    }

    /// Whether an enemy with this number is one of those who do not come for the players, so that no wave waits
    /// for them.
    pub(super) fn keeps_to_itself(&self, number: usize) -> bool {
        let comes = self.place == Place::Anywhere && !self.roams();
        !comes && self.has(number)
    }
}

impl Raid {
    /// With a boss. Only once everybody else is known.
    ///
    /// # Panics
    /// If there are too many, or nobody.
    pub fn with_boss(mut self, mut boss: Boss) -> Self {
        assert!(
            (1..=1 + MOST_GUARDS).contains(&boss.who.len()),
            "{} with a boss",
            boss.who.len()
        );
        self.know_ways(boss.who.iter().map(|kind| kind.body));
        boss.first =
            self.in_waves() + super::MOST_OF_FLOOD + self.roamers.who.len() + self.elites.who.len();
        assert!(boss.first + boss.many() <= MOST_ENEMIES, "too many enemies");
        if let (Place::At(at), Some(first)) = (boss.place, boss.who.first()) {
            // That is theirs then, and no way out opens there.
            self.level.guarded = Some((at, f32::from(first.keeps) + STANDS_BY));
        }
        self.boss = boss;
        self.state.returns = Some(Returns::default());
        if self.boss.roams() {
            for _ in 0..=self.boss.who.len() {
                self.send_boss(&mut Events::default());
            }
        }
        self
    }

    /// Those who are there already keep together, and stay with the first of them. To try things out with.
    pub fn with_all_together(mut self) -> Self {
        for one in self.state.enemies.iter_mut() {
            *one = one.map(|one| one.of_party(PARTY).at_post());
        }
        self
    }

    /// The next of them comes, if it is time.
    pub(super) fn send_boss(&mut self, events: &mut Events) {
        let Some(mut returns) = self.state.returns else {
            return;
        };
        if self.state.step % EVERY != 0 {
            return;
        }
        let time = usize::from(returns.times);
        let Some(due) = self.boss.comes.get(time).copied() else {
            return;
        };
        let many = self.boss.who.len();
        if returns.left == 0 {
            let has_begun = self.state.step > u64::from(self.quiet);
            let wave = self.state.wave + 1;
            let is_time = has_begun && wave == due && self.state.wave_since >= AFTER;
            if due != 0 && wave <= due && !is_time {
                return;
            }
            // Whoever lives is not there twice.
            let lives = |member: usize| {
                let mut before = (0..time).map(|time| self.boss.first + time * many + member);
                before.any(|i| self.state.enemies[i].is_some_and(|one| !one.is_dead()))
            };
            match lives(0) {
                true => returns.times += 1,
                false => {
                    let all = (0..many).filter(|member| !lives(*member));
                    returns.left = all.fold(0, |left, member| left | 1 << member);
                }
            }
        }
        let member = returns.left.trailing_zeros() as usize;
        if member < many {
            let number = self.boss.first + time * many + member;
            let new = match member {
                0 => self.boss_somewhere(number),
                _ => self.guard_somewhere(member, number),
            };
            if new.is_some() {
                self.put(number, new);
                returns.left &= returns.left - 1;
                returns.times += u8::from(returns.left == 0);
                if member == 0 && due != 0 {
                    let (who, again) = (number as u8, time > 0);
                    events.push(Event::BossComes { who, again });
                }
            }
        }
        self.state.returns = Some(returns);
    }

    /// The boss, wherever they come.
    fn boss_somewhere(&mut self, number: usize) -> Option<Enemy> {
        let kind = *self.boss.who.first()?;
        let whom = self.whom_for(number);
        let (who, goal) = *whom.first()?;
        let place = match self.boss.place {
            Place::Anywhere => None,
            Place::Guarded => self.level.guarded.map(|(middle, _)| middle),
            Place::At(at) => Some(at),
        };
        let players: Vec<Vec3> = whom.iter().map(|(_, at)| *at).collect();
        let seed = self.seed ^ (number as u64) << 24 ^ self.state.step << 32;
        let mut ways = self.paths.iter();
        let (_, paths) = ways.find(|(body, _)| *body == kind.body)?;
        let known = |one: Enemy| one.numbered(number as u8).sent_for(who).of_party(PARTY);
        if let Some(place) = place {
            let mut rng = Rng::new(seed ^ 0x706c_6163);
            let facing = Turn(rng.below(1 << 16) as u16);
            let post = paths.stands(place, NEAR).unwrap_or(place);
            let drawn = (0..TRIED).filter_map(|_| paths.anywhere_near(post, NEAR, &mut rng));
            let mut all = std::iter::once(post).chain(drawn);
            let fits = |at: &Vec3| {
                let is_level = (at.y - post.y).abs() < BLOCK_SIZE * 5.0;
                is_level && nearest(&players, *at) > AWAY && !self.is_seen_by(&whom, *at)
            };
            let there = all.find(fits).map(|at| Enemy::new(kind, at, facing));
            // Or from elsewhere, and then they go there.
            let one = there.or_else(|| self.somewhere(kind, number, &whom))?;
            return Some(known(one).at_post_of(post));
        }
        if self.boss.roams() {
            let own = (None, None);
            let far = Enemy::who_hunts(kind, &self.level, paths, &players, &[], own, seed);
            // A small level has nothing that is so far off.
            let one = far.or_else(|| self.somewhere(kind, number, &whom))?;
            return Some(known(one).at_post());
        }
        let one = self.somewhere(kind, number, &whom)?;
        Some(known(one).at_post().sent_to(goal))
    }

    fn is_seen_by(&self, whom: &[(u8, Vec3)], at: Vec3) -> bool {
        let mut eyes = whom.iter().map(|(_, eye)| *eye + UP);
        eyes.any(|eye| self.level.is_seen(eye, at + UP))
    }

    /// One of those who guard them, near them and best out of sight.
    fn guard_somewhere(&mut self, member: usize, number: usize) -> Option<Enemy> {
        let kind = *self.boss.who.get(member)?;
        let whom = self.whom_for(number);
        let (who, _) = *whom.first()?;
        let boss = self.state.enemies[number - member].map(|boss| boss.position)?;
        let mut ways = self.paths.iter();
        let (_, paths) = ways.find(|(body, _)| *body == kind.body)?;
        let seed = self.seed ^ 0x6275_6464 ^ (number as u64) << 24 ^ self.state.step << 32;
        let mut rng = Rng::new(seed);
        let is_free = |at: &Vec3| {
            let mut all = self.state.enemies.iter().flatten();
            // On the same floor, and not over or below it.
            (at.y - boss.y).abs() < BLOCK_SIZE * 5.0
                && all.all(|one| one.is_dead() || (one.position - *at).length() > APART)
        };
        let drawn = (0..TRIED).filter_map(|_| paths.anywhere_near(boss, AROUND, &mut rng));
        let drawn: Vec<Vec3> = drawn.filter(is_free).collect();
        let hidden = drawn.iter().find(|at| !self.is_seen_by(&whom, **at));
        let facing = Turn(rng.below(1 << 16) as u16);
        let one = hidden
            .or(drawn.first())
            .map(|at| Enemy::new(kind, *at, facing));
        let one = one.or_else(|| self.somewhere(kind, number, &whom))?;
        let one = one.numbered(number as u8).sent_for(who);
        Some(one.of_party(PARTY).at_post())
    }
}
