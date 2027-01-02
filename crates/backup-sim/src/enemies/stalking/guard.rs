//! Those who hold a place together, or guard somebody. They shoot from behind cover, spread out when
//! it gets loud, and leave neither for a shot far away nor after whoever runs from them.

use super::{Role, Stalks, eye, flat};
use crate::STEP_RATE;
use crate::enemies::behaviour::{Around, GIVES_UP};
use crate::enemies::{Enemy, Mood, Whom};
use crate::protocol::{Did, Events};
use crate::utils::angle::Turn;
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
/// For so many steps they do not think of shooting on the way there.
const GETS_THERE: u16 = (STEP_RATE * 5 / 2) as u16;
const GETS_AWAY: u32 = 50;
/// So many places they think of.
const THOUGHT: usize = 14;
/// How long they stay behind cover, and how long they watch from a place, in steps.
const HIDES: u16 = (STEP_RATE * 2) as u16;
const WATCHES: u16 = (STEP_RATE * 7) as u16;
/// They hear what the others know every so many steps.
const LOOKS: u64 = 12;
/// Whoever is nearer than this, in metres, is shot at at once.
const CLOSE: f32 = 18.0;
/// Whoever goes with a boss is told after so many seconds without a trace of somebody where they are, and so far
/// off it may be, as a part of how far away that is.
const TOLD_AFTER: u32 = 5;
const TOLD_ABOUT: f32 = 0.15;
/// Once that one is dead they look for somebody by themselves, and find a trace after so many seconds without one.
const LOOKS_AFTER: u32 = 15;
/// Once their boss is as near as this to somebody they go round to the sides, in metres. So far off they stay
/// then, and so far round, as turns: a quarter, and as much again and a third for the next two.
const GOES_ROUND: f32 = 18.0;
const OFF: f32 = 13.0;
const SIDES: [i32; 2] = [15_000, 8_000];
/// From so near to so far they run at somebody who has their hands full, in metres.
const BESIDE: f32 = 8.0;
const PUSHES: f32 = 24.0;
/// Whoever guards somebody who keeps to a place stands this far before them, and as far as that around there, in
/// metres.
const BEFORE: f32 = 4.0;
const SHIELDS: f32 = 3.5;
/// Once less than one of so many parts of their boss is left, all of them go for whoever has done that.
const BADLY_HURT: u16 = 3;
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
        let leader = leader.or_else(|| self.boss(around));
        let own = self.stalk.post.unwrap_or(self.position);
        // There is nobody left to stay with, and nothing that they hold.
        let own = if self.has_lost(around) {
            self.position
        } else {
            own
        };
        leader.map_or(own, |one| one.position)
    }

    /// Whoever it came with who goes for people by themselves, and does not hold a place.
    fn boss<'a>(&self, around: &'a Around) -> Option<&'a Self> {
        let mut others = around.friends.all.iter().flatten();
        others.find(|one| {
            one.kind.stalks.is_none() && !one.is_dead() && one.stalk.is_with(&self.stalk)
        })
    }

    /// Whether whoever it came with is dead.
    fn has_lost(&self, around: &Around) -> bool {
        let is_one = |one: &Self| {
            one.kind.stalks.is_none() && one.is_dead() && one.stalk.is_with(&self.stalk)
        };
        self.stalk.party != 0
            && self.boss(around).is_none()
            && around.friends.all.iter().flatten().any(is_one)
    }

    /// Whether guards of this one are left, with nobody else to go with: they go by it being dead.
    pub(crate) fn is_missed(&self, all: &[Option<Self>]) -> bool {
        let others = all.iter().flatten();
        let own = others.filter(|one| !one.is_dead() && one.stalk.is_with(&self.stalk));
        let (guards, bosses): (Vec<&Self>, Vec<&Self>) =
            own.partition(|one| one.kind.stalks.is_some());
        self.kind.stalks.is_none() && bosses.is_empty() && !guards.is_empty()
    }

    /// Whoever it goes with knows where somebody is, and says about where.
    fn hear_from_boss(&mut self, around: &Around, whom: &Whom, rng: &mut Rng) {
        if self.kind.tracks && !self.stalk.is_fresh(LOOKS_AFTER) && self.has_lost(around) {
            let off = (whom.position - self.position).length() * TOLD_ABOUT;
            let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
            let at = whom.position + Vec3::new(aside(), 0.0, aside());
            let at = around.paths.stands(at, 4.0).unwrap_or(whom.position);
            return self.stalk.learn(at);
        }
        let Some(boss) = self.boss(around).filter(|boss| boss.knows > 0) else {
            return;
        };
        if self.stalk.is_fresh(TOLD_AFTER) || boss.foe != self.foe && self.stalk.sees {
            return;
        }
        let off = (boss.goal - self.position).length() * TOLD_ABOUT;
        let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
        let at = boss.goal + Vec3::new(aside(), 0.0, aside());
        if boss.foe != self.foe {
            (self.foe, self.held) = (boss.foe, 0);
            self.stalk.sure = 0;
        }
        self.stalk
            .learn(around.paths.stands(at, 4.0).unwrap_or(boss.goal));
    }

    /// Around whom it takes its place, and how far from there at most: around its post, or on its own side of
    /// somebody whom its boss has got to.
    fn ring(&self, around: &Around) -> (Vec3, f32) {
        let post = self.post(around);
        let last = self.stalk.last;
        let way = flat(post - last);
        if self.shields(around) {
            let before = flat(last - post).normalized() * BEFORE.min(way.length() * 0.5);
            return (post + before, SHIELDS);
        }
        if self.boss(around).is_none() || way.length() > GOES_ROUND {
            let ahead = flat(last - post).normalized() * (SPREADS / 3.0);
            return (post + ahead, SPREADS);
        }
        let [least, more] = SIDES;
        let turn = least + more * i32::from(self.number / 2 % 2);
        let side = if self.number % 2 == 0 { turn } else { -turn };
        let (sin, cos) = Turn::default().turned(side).sin_cos();
        let way = way.normalized();
        let to = Vec3::new(way.x * cos - way.z * sin, 0.0, way.x * sin + way.z * cos);
        (last + to * OFF, OFF / 2.0)
    }

    /// Whether it stands before the one that it guards, and does not think of itself.
    fn shields(&self, around: &Around) -> bool {
        self.boss(around).is_some_and(Self::is_shielded)
    }

    /// Whoever sends current through the floor has people who would die for them. Those of the others get
    /// behind something and go round to the sides.
    pub(in crate::enemies) fn is_shielded(&self) -> bool {
        self.kind.attack.current.is_some()
    }

    /// Whether whoever it stands before is badly hurt. Then nothing holds it back.
    fn avenges(&self, around: &Around) -> bool {
        let boss = self.boss(around).filter(|boss| boss.is_shielded());
        boss.is_some_and(|boss| {
            let left = |health: &crate::health::Health| health.left(crate::health::Limb::Torso);
            left(&boss.health) < left(&boss.kind.health) / BADLY_HURT
        })
    }

    /// Whether to run at somebody who cannot shoot back just now. Every other one does, and the others keep
    /// them down.
    fn pushes(&self, around: &Around, whom: &Whom, away: f32) -> bool {
        let covers = self.boss(around).is_some_and(Self::is_mending);
        if (covers || self.avenges(around)) && self.stalk.is_fresh(WARY) {
            return away > BESIDE / 2.0;
        }
        let boss = self.stalk.party != 0 && self.kind.tracks;
        boss && self.number % 2 == 0
            && whom.is_busy
            && (self.stalk.is_fresh(2) || self.hears_busy(whom))
            && (BESIDE..PUSHES).contains(&away)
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
            self.hear_from_boss(around, whom, rng);
        }
        let away = (whom.position - self.position).length();
        let knows = self.stalk.knows();
        let has_gun = self.kind.attack.hits.is_some();
        let is_in_reach = knows && has_gun && away <= self.kind.attack.reach;
        // Whoever is hit gets out of sight, unless they are on their way already.
        let ducks = !self.shields(around);
        if ducks && self.stalk.is_hit && !matches!(self.mood, Mood::Hunting | Mood::WindingUp) {
            return self.duck(around, rng);
        }
        let is_free = matches!(self.mood, Mood::Hunting | Mood::Stalking | Mood::Searching);
        if is_time && is_free && self.pushes(around, whom, away) {
            self.goal = self.stalk.last;
            if self.mood != Mood::Hunting {
                self.become_(Mood::Hunting);
            }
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
                // Whoever has been hit gets behind something first.
                let is_enough =
                    away < CLOSE && self.drill.waits == 0 || is_time && rng.below(100) < ENOUGH;
                let is_enough = is_enough && !self.pushes(around, whom, away);
                if is_in_reach && is_enough && !self.is_blocked(around, whom) {
                    return self.take_aim(events);
                }
                let speed = match self.mood {
                    // Fast from one place to the next, but not at somebody.
                    Mood::Hunting if !self.pushes(around, whom, away) => self.dash(),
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
                let is_blind = || is_wary && !self.overlooks(around, self.position);
                // It has gone too far, or who it belongs to has gone on.
                let is_left = !self.may_go(around, self.position) && self.since > HIDES;
                if is_in_reach && !self.is_blocked(around, whom) {
                    self.take_aim(events);
                } else if is_left || self.since == HIDES && is_blind() {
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
                if !has_gun || self.stalk.left == 0 || self.stalk.shots >= stalks.leaves_after {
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
        let ring = self.ring(around);
        let found = self.finds(around, rng, ring, |at| self.overlooks(around, at));
        let found = found.or_else(|| self.finds(around, rng, ring, |_| true));
        self.goal = found.unwrap_or(self.position);
        self.become_(Mood::Hunting);
    }

    /// Get out of sight.
    fn duck(&mut self, around: &Around, rng: &mut Rng) {
        self.stalk.shots = 0;
        let near = (self.position, COVER);
        match self.finds(around, rng, near, |at| {
            !self.is_open_to(around, eye(self.stalk.last), at)
        }) {
            Some(at) => {
                self.goal = at;
                // Every other time they fire back from where they are as soon as they can.
                self.drill.waits = if rng.below(100) < GETS_AWAY {
                    GETS_THERE
                } else {
                    0
                };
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
