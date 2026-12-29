//! Those who hold a place together, or guard somebody. They shoot from behind cover, spread out when
//! it gets loud, and leave neither for a shot far away nor after whoever runs from them.

use super::{Role, Stalks, eye, flat};
use crate::STEP_RATE;
use crate::enemies::behaviour::{Around, GIVES_UP};
use crate::enemies::{Enemy, Mood, Whom};
use crate::protocol::{Did, Events};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// The least and the most they stand around, in steps, and how far from their post, in metres.
const STANDS: [u32; 2] = [STEP_RATE * 4, STEP_RATE * 10];
const CALM: f32 = 7.0;
/// For so many seconds after they have learned something they are on their guard.
pub(super) const WARY: u32 = 25;
/// How far around their post they spread out then, and how far from each other, in metres.
const SPREADS: f32 = 16.0;
const APART: f32 = 4.5;
/// How far they go for cover, in metres.
const COVER: f32 = 12.0;
/// So many places they think of.
const THOUGHT: usize = 14;
/// How long they stay behind cover, and how long they watch from a place, in steps.
const HIDES: u16 = (STEP_RATE * 2) as u16;
const WATCHES: u16 = (STEP_RATE * 7) as u16;
/// They hear what the others know every so many steps.
const LOOKS: u64 = 12;
/// Whoever is nearer than this, in metres, is shot at at once.
const CLOSE: f32 = 18.0;
/// So many of a hundred times that they look they shoot on their way.
const ENOUGH: u32 = 5;

impl Enemy {
    /// Whether others guard it.
    pub fn leads(&self) -> bool {
        let role = self.kind.stalks.map(|stalks| stalks.role);
        matches!(role, Some(Role::Leader { .. }))
    }

    /// Where it belongs now: with the one it guards, or where it has always been.
    fn post(&self, around: &Around) -> Vec3 {
        let mut others = around.friends.all.iter().flatten();
        let leader =
            others.find(|one| one.leads() && !one.is_dead() && one.stalk.is_with(&self.stalk));
        let own = self.stalk.post.unwrap_or(self.position);
        leader.map_or(own, |one| one.position)
    }

    /// How far from there it goes, in metres.
    fn keeps(&self) -> f32 {
        match self.kind.stalks.map(|stalks| stalks.role) {
            Some(Role::Guard { keeps } | Role::Leader { keeps, .. }) => keeps.into(),
            _ => f32::MAX,
        }
    }

    pub(super) fn stand_guard(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        let is_time = (around.step + u64::from(self.number)) % LOOKS == 0;
        if is_time {
            self.hear_from_party(around);
        }
        let away = (whom.position - self.position).length();
        let knows = self.stalk.knows();
        let is_in_reach = knows && away <= self.kind.attack.reach;
        // Whoever is hit gets out of sight, unless they are on their way already.
        if self.stalk.is_hit && !matches!(self.mood, Mood::Hunting | Mood::WindingUp) {
            return self.duck(around, rng);
        }
        match self.mood {
            Mood::Standing | Mood::Roaming if knows => self.become_(Mood::Startled),
            Mood::Standing | Mood::Roaming if self.stalk.is_fresh(1) => self.spread(around, rng),
            Mood::Standing | Mood::Roaming => self.idle(around, rng, events),
            Mood::Startled => {
                self.turn_to(self.stalk.last);
                if self.since >= self.kind.startled {
                    match is_in_reach && !self.is_blocked(around, whom) {
                        true => self.take_aim(events),
                        false => self.spread(around, rng),
                    }
                }
            }
            Mood::Hunting | Mood::Stalking => {
                let is_enough = away < CLOSE || is_time && rng.below(100) < ENOUGH;
                if is_in_reach && is_enough && !self.is_blocked(around, whom) {
                    return self.take_aim(events);
                }
                let speed = match self.mood {
                    Mood::Hunting => self.kind.hunts,
                    _ => self.kind.roams,
                };
                if self.go(around, speed, events) || self.since > GIVES_UP {
                    self.become_(Mood::Searching);
                }
            }
            Mood::Searching => {
                self.turn_to(self.stalk.last);
                let is_wary = self.stalk.is_fresh(WARY);
                if is_in_reach && !self.is_blocked(around, whom) {
                    self.take_aim(events);
                } else if self.since == HIDES && is_wary && !self.overlooks(around, self.position) {
                    self.spread(around, rng);
                } else if self.since > WATCHES {
                    match is_wary {
                        true => self.look_closer(around, rng),
                        false => self.become_(Mood::Standing),
                    }
                }
            }
            Mood::WindingUp => {
                self.turn_to(self.stalk.last);
                let attack = self.kind.attack;
                let due = self.aims(whom) + u16::from(self.fired) * attack.between;
                if !self.stalk.sees && self.fired == 0 {
                    self.become_(Mood::Searching);
                } else if self.since >= due
                    && self.is_facing(whom.position)
                    // One after the other, however slow they are.
                    && self.stalk.bullet.is_none()
                {
                    let fired = self.fired + 1;
                    self.fire(stalks, around.level, whom, rng, events);
                    self.fired = fired;
                    if fired >= attack.shots || self.stalk.left == 0 {
                        self.become_(Mood::Recovering);
                    }
                }
            }
            Mood::Recovering => {
                if self.since < self.kind.attack.recover {
                    return;
                }
                if self.stalk.left == 0 || self.stalk.shots >= stalks.leaves_after {
                    // They load it behind cover.
                    if self.stalk.left == 0 {
                        self.stalk.left = stalks.holds;
                    }
                    return self.duck(around, rng);
                }
                match knows {
                    true => self.become_(Mood::WindingUp),
                    false => self.become_(Mood::Searching),
                }
            }
            _ => self.become_(Mood::Standing),
        }
    }

    /// Stand around near the post, and go a few steps now and then.
    pub(super) fn idle(&mut self, around: &mut Around, rng: &mut Rng, events: &mut Events) {
        if self.mood == Mood::Roaming {
            if self.go(around, self.kind.roams, events) || self.since > GIVES_UP {
                self.become_(Mood::Standing);
            }
            return;
        }
        self.look_around(around, rng);
        let [least, most] = STANDS;
        let own = self.position.x.to_bits() ^ (u32::from(self.number) * 977);
        let post = self.post(around);
        let is_away = (post - self.position).length() > CALM * 2.0;
        if is_away || u32::from(self.since) > least + own % (most - least) {
            let near = around.paths.anywhere_near(post, CALM, rng);
            self.goal = near.unwrap_or(post);
            self.become_(Mood::Roaming);
        }
    }

    fn take_aim(&mut self, events: &mut Events) {
        self.become_(Mood::WindingUp);
        events.push(self.did(Did::WoundUp));
    }

    /// Whether one sees from a place where the other one was.
    fn overlooks(&self, around: &Around, at: Vec3) -> bool {
        around.level.is_seen(eye(at), eye(self.stalk.last))
    }

    /// The first place that is good enough of some that are so near to another, and not too far from
    /// the post.
    fn finds(
        &self,
        around: &Around,
        rng: &mut Rng,
        (near, far): (Vec3, f32),
        is_good: impl Fn(Vec3) -> bool,
    ) -> Option<Vec3> {
        (0..THOUGHT).find_map(|_| {
            let at = around.paths.anywhere_near(near, far, rng)?;
            let fits = self.may_go(around, at) && !self.is_someones(around, at, APART);
            (fits && is_good(at)).then_some(at)
        })
    }

    /// Take a place of one's own around the post, best one from which one sees where the noise came
    /// from.
    pub(super) fn spread(&mut self, around: &Around, rng: &mut Rng) {
        self.stalk.shots = 0;
        let post = self.post(around);
        let ahead = flat(self.stalk.last - post).normalized() * (SPREADS / 3.0);
        let ring = (post + ahead, SPREADS);
        let found = self.finds(around, rng, ring, |at| self.overlooks(around, at));
        let found = found.or_else(|| self.finds(around, rng, ring, |_| true));
        self.goal = found.unwrap_or(self.position);
        self.become_(Mood::Hunting);
    }

    /// Get out of sight.
    fn duck(&mut self, around: &Around, rng: &mut Rng) {
        self.stalk.shots = 0;
        let near = (self.position, COVER);
        match self.finds(around, rng, near, |at| !self.overlooks(around, at)) {
            Some(at) => {
                self.goal = at;
                self.become_(Mood::Hunting);
            }
            None => self.spread(around, rng),
        }
    }

    /// Nobody has shown up for a while. One of them goes and looks, if that is not too far, and the
    /// others take another place.
    fn look_closer(&mut self, around: &Around, rng: &mut Rng) {
        let mut others = around.friends.all.iter().flatten();
        let is_first = !others.any(|other| {
            other.stalk.is_with(&self.stalk)
                && !other.is_dead()
                && !other.leads()
                && other.number < self.number
        });
        if is_first && self.may_go(around, self.stalk.last) {
            self.goal = self.stalk.last;
            return self.become_(Mood::Stalking);
        }
        self.spread(around, rng);
    }

    /// Whether a place is no further from the post than it goes.
    pub(super) fn may_go(&self, around: &Around, at: Vec3) -> bool {
        (at - self.post(around)).length() <= self.keeps()
    }
}
