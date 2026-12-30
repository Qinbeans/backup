//! Somebody who is after one player for as long as it takes. They keep far off and out of sight, wait until
//! that one stands still in the open or has their hands full, shoot once or twice, and are gone. Nobody but a
//! player brings them down.

use super::elite::has_cover_beside;
use super::{Role, Stalks, eye, flat};
use crate::STEP_RATE;
use crate::enemies::behaviour::{Around, GIVES_UP};
use crate::enemies::players::Another;
use crate::enemies::{Enemy, Foe, Mood, Whom};
use crate::health::{Health, Wound};
use crate::protocol::{Event, Events};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How long they stand around, and how long they watch from a place without seeing anybody or without a chance to
/// shoot, in steps.
const STANDS: u16 = (STEP_RATE * 6) as u16;
const WATCHES: u16 = (STEP_RATE * 7) as u16;
const TIRES: u16 = (STEP_RATE * 40) as u16;
/// How far they go to the next place when nothing is going on, in metres, and how many of a hundred times it is
/// the nearest to the player of those they think of.
const ROAMS: [f32; 2] = [70.0, 300.0];
const DRIFTS: u32 = 50;
/// They look for footprints, and whether to change their mind, every so many steps.
const LOOKS: u64 = 12;
/// The places that they shoot from are so far from the player, in metres, and so far round from where they are, as
/// part of a [`Turn`]. So many are thought of.
const OFF: [f32; 2] = [85.0, 185.0];
const ROUND: i32 = 13_000;
const THOUGHT: usize = 14;
/// So far off it is best, and where nobody else is this near, in metres.
const BEST: f32 = 130.0;
const APART: f32 = 25.0;
/// Whoever is nearer than this is got away from, and who is as near as the second is shot at at once, in metres.
const NEAR: f32 = 50.0;
const CORNERED: f32 = 18.0;
/// How far away they get, in metres, and how long they run at most, in steps.
const GONE: [f32; 2] = [35.0, 150.0];
const RUNS: u16 = (STEP_RATE * 22) as u16;
/// The first shot falls once somebody has been an easy mark for so many steps.
const EASY: u16 = (STEP_RATE * 2) as u16;
/// After they have shot they do not again for so long, in steps.
const RESTS: u16 = (STEP_RATE * 28) as u16;
/// So long they keep aiming at where somebody was, in steps, and at whoever goes faster than this they do not
/// begin to, in metres a second.
const WAITS: u16 = 40;
const TOO_FAST: f32 = 3.2;
/// Whoever goes no faster than this stands still, in metres a second.
const STILL: f32 = 0.4;
/// After so many seconds without a trace they work out about where somebody is, so far off as a part of how far away
/// that is, and so many times.
const TOLD_AFTER: u32 = 22;
const TOLD_ABOUT: f32 = 0.12;
const TOLD: u8 = 5;
/// Once nobody has hit them for so many steps they get better, by one each so many steps.
const CALM: u16 = (STEP_RATE * 45) as u16;
const MENDS: u64 = 30;
/// Others leave them at least this part of each limb and of what they wear: one of so many.
const REST: u16 = 3;
/// Another player has to be this much further from the rest to be the better one, in metres, and is looked for this
/// far around the one they know of.
const LONELIER: f32 = 25.0;
const TOGETHER: f32 = 200.0;
/// Others of another side are nothing to them unless they are after them, and as near as this, in metres.
const BOTHERS: f32 = 70.0;

/// What they count while they wait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Bides {
    /// For how many steps somebody has been an easy mark.
    easy: u16,
    /// Steps since they were hit.
    calm: u16,
    /// How often they have worked out where somebody is since they last saw them.
    told: u8,
}

impl Bides {
    /// As numbers, to compare it by. There are none for whoever does not wait.
    pub fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self { easy, calm, told } = *self;
        let all = [easy.into(), calm.into(), told.into()];
        all.into_iter().filter(|_| *self != Self::default())
    }
}

impl Enemy {
    /// Whether it follows somebody and waits, and only players bring it down.
    pub fn lurks(&self) -> bool {
        (self.kind.stalks).is_some_and(|stalks| stalks.role == Role::Stalker)
    }

    /// Whether another one is worth turning on: whoever only follows a player leaves all others alone.
    pub(in crate::enemies) fn is_bothered_by(&self, other: &Self) -> bool {
        !self.lurks()
            || other.foe == self.as_foe() && (other.position - self.position).length() < BOTHERS
    }

    /// What becomes of a wound by somebody who is not a player: whoever only players bring down keeps a rest. `before`
    /// is how it was.
    pub(in crate::enemies) fn keeps_a_rest(&mut self, before: &Health, wound: Wound) -> Wound {
        if !self.lurks() {
            return wound;
        }
        let whole = &self.kind.health;
        let keeps = |now: &mut u16, was: u16, whole: u16| *now = (*now).max(was.min(whole / REST));
        let limbs = before.left.iter().zip(&whole.left);
        for (now, (was, whole)) in self.health.left.iter_mut().zip(limbs) {
            keeps(now, *was, *whole);
        }
        let was = before.armour.iter().chain(&before.plates);
        let both = was.zip(whole.armour.iter().chain(&whole.plates));
        let worn = self.health.armour.iter_mut().chain(&mut self.health.plates);
        for (now, (was, whole)) in worn.zip(both) {
            keeps(&mut now.holds, was.holds, whole.holds);
        }
        Wound {
            killed: false,
            ..wound
        }
    }

    pub(super) fn lurk(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        let away = (whom.position - self.position).length();
        let is_time = (around.step + u64::from(self.number)) % LOOKS == 0;
        let knows = self.stalk.knows();
        self.mend(around.step);
        self.weigh(around, whom, events);
        if !whom.is_player() {
            return self.shoot_back(stalks, around, whom, rng, events);
        }
        let is_aiming = matches!(self.mood, Mood::WindingUp | Mood::Recovering);
        let is_cornered = knows && away < CORNERED;
        if is_cornered && !is_aiming {
            return self.take_aim_at(events);
        }
        let is_found = self.stalk.is_hit || knows && away < NEAR;
        if is_found && !is_cornered && self.mood != Mood::Hunting {
            // One shot that is as good as fired is fired.
            let is_late = self.mood == Mood::WindingUp && self.since * 2 > self.aims(whom);
            if self.stalk.is_hit || !is_late {
                return self.slip_away(around, whom, rng);
            }
        }
        let is_easy = knows
            && self.stalk.bides.easy >= EASY
            && self.rests == 0
            && away <= self.kind.attack.reach;
        let is_new = self.stalk.is_fresh(1);
        let is_idle = matches!(self.mood, Mood::Standing | Mood::Roaming) && !is_new && !knows;
        if is_idle && is_time && self.finds_prints(around) {
            return;
        }
        match self.mood {
            Mood::Standing | Mood::Roaming if is_new || knows => {
                self.stalk.bides.told = 0;
                self.creep(around, rng);
            }
            Mood::Standing => {
                self.look_around(around, rng);
                if self.since > STANDS {
                    self.wander(around, whom, rng);
                }
            }
            Mood::Roaming => {
                if self.go(around, self.kind.roams, events) || self.since > GIVES_UP {
                    self.become_(Mood::Standing);
                }
            }
            Mood::Stalking | Mood::Searching if is_easy && !self.is_blocked(around, whom) => {
                self.take_aim_at(events);
            }
            Mood::Stalking => {
                let speed = match away > OFF[1] {
                    true => self.kind.hunts,
                    false => (self.kind.roams + self.kind.hunts) / 2.0,
                };
                let is_there = self.go(around, speed, events);
                let off = (self.goal - self.stalk.last).length();
                let is_wrong = self.stalk.is_fresh(1) && !(NEAR..OFF[1] * 1.4).contains(&off);
                if is_there || self.since > GIVES_UP {
                    self.become_(Mood::Searching);
                } else if is_time && !knows && !self.stalk.is_fresh(10) && self.finds_prints(around)
                    || is_wrong && self.since > STANDS
                {
                    self.become_(Mood::Searching);
                    self.creep(around, rng);
                }
            }
            Mood::Searching => {
                self.turn_to(self.stalk.last);
                let is_too_far = knows && away > OFF[1] * 1.4;
                let is_over = self.since > TIRES || !self.stalk.sees && self.since > WATCHES;
                if is_over || is_too_far && self.since > STANDS {
                    self.go_on_after(around, rng);
                }
            }
            Mood::WindingUp => {
                self.turn_to(self.stalk.last);
                let is_gone = !self.stalk.sees && self.stalk.age > WAITS;
                let is_early = self.since * 2 < self.aims(whom);
                let runs = whom.velocity.length() > TOO_FAST && is_early && away > NEAR;
                if is_gone || runs {
                    self.stalk.bides.easy = 0;
                    self.become_(Mood::Searching);
                } else if self.since >= self.aims(whom)
                    && knows
                    && self.is_facing(whom.position)
                    && !self.is_blocked(around, whom)
                {
                    self.fire(stalks, around.level, whom, rng, events);
                    self.become_(Mood::Recovering);
                }
            }
            Mood::Recovering => {
                if !self.is_ready_again(stalks) {
                    return;
                }
                if is_cornered || knows && self.stalk.shots < stalks.leaves_after {
                    return self.take_aim_at(events);
                }
                self.slip_away(around, whom, rng);
            }
            Mood::Hunting => {
                if self.go(around, self.kind.hunts, events) || self.since > RUNS {
                    self.become_(Mood::Searching);
                }
            }
            _ => self.become_(Mood::Standing),
        }
    }

    /// Somebody who is not a player is after them. They neither hide nor wait then.
    fn shoot_back(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        let knows = self.stalk.knows();
        match self.mood {
            Mood::WindingUp => {
                self.turn_to(self.stalk.last);
                if !self.stalk.sees && self.stalk.age > WAITS {
                    self.become_(Mood::Searching);
                } else if self.since >= self.aims(whom)
                    && knows
                    && self.is_facing(whom.position)
                    && !self.is_blocked(around, whom)
                {
                    self.fire(stalks, around.level, whom, rng, events);
                    self.become_(Mood::Recovering);
                }
            }
            Mood::Recovering => {
                if self.is_ready_again(stalks) {
                    self.become_(Mood::Searching);
                }
            }
            _ if knows => self.take_aim_at(events),
            Mood::Searching => {
                self.turn_to(self.stalk.last);
                if self.since > WATCHES {
                    self.become_(Mood::Standing);
                }
            }
            _ => self.become_(Mood::Searching),
        }
    }

    fn take_aim_at(&mut self, events: &mut Events) {
        self.become_(Mood::WindingUp);
        self.warn(events);
    }

    /// Whether there is a round in the chamber again.
    fn is_ready_again(&mut self, stalks: &Stalks) -> bool {
        let is_empty = self.stalk.left == 0;
        let takes = match is_empty {
            true => stalks.reloads,
            false => self.kind.attack.recover,
        };
        let is_ready = self.since >= takes;
        if is_ready && is_empty {
            self.stalk.left = stalks.holds;
        }
        is_ready
    }

    /// Get better once it is quiet. What they wear does not.
    fn mend(&mut self, step: u64) {
        let bides = &mut self.stalk.bides;
        if self.stalk.is_hit {
            bides.calm = 0;
        }
        bides.calm = bides.calm.saturating_add(1);
        if bides.calm > CALM && (step + u64::from(self.number)) % MENDS == 0 {
            let whole = self.kind.health.left;
            for (left, whole) in self.health.left.iter_mut().zip(whole) {
                *left = (*left + 1).min(whole);
            }
        }
    }

    /// Think about whether that one is easy to hit now: all of them is to be seen, and they stand still, have their
    /// hands full, or shoot at somebody. Whoever only walks is that, too, after four times as long.
    fn weigh(&mut self, around: &Around, whom: &Whom, events: &Events) {
        if (around.step + u64::from(self.number)) % super::LOOKS != 0 {
            return;
        }
        if !self.stalk.knows() || !whom.is_player() {
            self.stalk.bides.easy = self.stalk.bides.easy.saturating_sub(super::LOOKS as u16);
            return;
        }
        self.stalk.bides.told = 0;
        let Foe::Player(who) = whom.foe else { return };
        let shoots = events
            .of(who)
            .any(|event| matches!(event, Event::Fired { .. }));
        let looks = super::LOOKS as u16;
        let knees = whom.position + Vec3::new(0.0, 0.4, 0.0);
        let is_open = around.level.is_seen_by_enemies(self.eye(), knees);
        let speed = whom.velocity.length();
        let easy = &mut self.stalk.bides.easy;
        *easy = match () {
            () if !is_open || speed > TOO_FAST => easy.saturating_sub(looks * 2),
            () if whom.is_busy || shoots => easy.saturating_add(looks * 3),
            () if speed < STILL => easy.saturating_add(looks),
            () => easy.saturating_add(looks / 4),
        };
    }

    /// Nobody can be seen from here, or not well. Look from somewhere else, or work out where they are, or give up.
    fn go_on_after(&mut self, around: &Around, rng: &mut Rng) {
        if self.stalk.is_fresh(TOLD_AFTER) {
            return self.creep(around, rng);
        }
        if self.finds_prints(around) {
            return;
        }
        let whom = self.loneliest(around, |_| true);
        let Some(whom) = whom.filter(|_| self.stalk.bides.told < TOLD) else {
            self.stalk.forget();
            return self.become_(Mood::Standing);
        };
        self.stalk.bides.told += 1;
        (self.foe, self.held) = (whom.foe, 0);
        let off = (whom.position - self.position).length() * TOLD_ABOUT;
        let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
        let at = whom.position + Vec3::new(aside(), 0.0, aside());
        self.stalk
            .learn(around.paths.stands(at, 4.0).unwrap_or(whom.position));
        self.creep(around, rng);
    }

    /// Go to a place far off from where one sees where the player was, best one that has something to get behind,
    /// and by a way that they do not see.
    fn creep(&mut self, around: &Around, rng: &mut Rng) {
        self.stalk.shots = 0;
        let last = self.stalk.last;
        let from = flat(self.position - last).normalized();
        let [near, far] = OFF;
        let is_seen = |at: Vec3| around.level.is_seen_by_enemies(eye(at), eye(last));
        let turned = |turn: i32| {
            let (sin, cos) = Turn::default().turned(turn).sin_cos();
            Vec3::new(
                from.x * cos - from.z * sin,
                0.0,
                from.x * sin + from.z * cos,
            )
        };
        let mut best: Option<(f32, Vec3)> = None;
        for _ in 0..THOUGHT {
            let turn = rng.below(2 * ROUND as u32) as i32 - ROUND;
            let off = near + rng.below(100) as f32 / 100.0 * (far - near);
            let at = around
                .paths
                .anywhere_near(last + turned(turn) * off, 5.0, rng);
            let fits = |at: &Vec3| is_seen(*at) && !self.is_someones(around, *at, APART);
            let Some(at) = at.filter(fits) else { continue };
            let way = at - self.position;
            // How much of the way there one is seen, over the ground as it is.
            let shown = [0.25, 0.5, 0.75].into_iter().filter(|part| {
                let on_it = around.paths.stands(self.position + way * *part, 6.0);
                on_it.is_none_or(is_seen)
            });
            let covered = has_cover_beside(around, at, last);
            let costs = shown.count() as f32 * 40.0
                + way.length() * 0.6
                + ((at - last).length() - BEST).abs() * 0.5
                + if covered { 0.0 } else { 50.0 };
            if best.is_none_or(|(least, _)| costs < least) {
                best = Some((costs, at));
            }
        }
        let at = best.map(|(_, at)| at);
        // From nowhere there does one see that. A little nearer then.
        let at = at.or_else(|| around.paths.anywhere_near(last + from * near, 20.0, rng));
        self.goal = at.unwrap_or(last);
        self.become_(Mood::Stalking);
    }

    /// Be gone: to somewhere that the player does not see, and not past them.
    fn slip_away(&mut self, around: &Around, whom: &Whom, rng: &mut Rng) {
        if self.stalk.shots > 0 {
            self.rests = RESTS;
        }
        self.stalk.shots = 0;
        self.stalk.bides.easy = 0;
        let to_them = flat(whom.position - self.position);
        let from = whom.position;
        let [near, far] = GONE;
        let mut best: Option<(f32, Vec3)> = None;
        for i in 0..THOUGHT * 2 {
            let within = if i % 2 == 0 { far } else { far / 2.0 };
            let Some(at) = around.paths.anywhere_near(self.position, within, rng) else {
                continue;
            };
            let way = flat(at - self.position);
            let is_past = way.normalized().dot(to_them.normalized()) > 0.3;
            if way.length() < near || is_past || around.level.is_seen(eye(at), eye(from)) {
                continue;
            }
            let half = around.paths.stands(self.position + way * 0.5, 6.0);
            let is_shown = half.is_none_or(|at| around.level.is_seen(eye(at), eye(from)));
            let costs = way.length() + if is_shown { 60.0 } else { 0.0 };
            if best.is_none_or(|(least, _)| costs < least) {
                best = Some((costs, at));
            }
        }
        let back = self.position - to_them.normalized() * near * 1.5;
        let at = best.map(|(_, at)| at);
        let at = at.or_else(|| around.paths.anywhere_near(back, near / 2.0, rng));
        self.goal = at.unwrap_or(self.position);
        self.become_(Mood::Hunting);
    }

    /// Go on to another place, all over the level.
    fn wander(&mut self, around: &Around, whom: &Whom, rng: &mut Rng) {
        let places = &around.level.arrivals.places;
        let [least, most] = ROAMS;
        let drawn = (0..24).filter_map(|_| {
            let any = rng.below(places.len().max(1) as u32) as usize;
            let off = |at: &Vec3| (*at - self.position).length();
            let at = places.get(any).copied()?;
            (least..most).contains(&off(&at)).then_some(at)
        });
        let drawn: Vec<Vec3> = drawn.take(5).collect();
        let away = |at: &Vec3| (*at - whom.position).length();
        let goal = match rng.below(100) < DRIFTS {
            true => (drawn.iter()).min_by(|a, b| away(a).total_cmp(&away(b))),
            false => drawn.first(),
        };
        let near = || around.paths.anywhere_near(self.position, least, rng);
        self.goal = goal.copied().or_else(near).unwrap_or(self.position);
        self.become_(Mood::Roaming);
    }

    /// The one of the players who is furthest from all others, of those who fit.
    fn loneliest(&self, around: &Around, fits: impl Fn(&Whom) -> bool) -> Option<Whom> {
        let all = around.living().filter(|whom| fits(whom));
        let alone = |whom: &Whom| self.is_alone(around, whom);
        all.max_by(|a, b| alone(a).total_cmp(&alone(b))).copied()
    }

    /// How far a player is from the nearest other one.
    fn is_alone(&self, around: &Around, whom: &Whom) -> f32 {
        let others = around.living().filter(|other| other.foe != whom.foe);
        let away = others.map(|other| (other.position - whom.position).length());
        away.fold(f32::MAX, f32::min)
    }

    /// Of several players the one who is alone, once it knows of any.
    pub(in crate::enemies) fn finds_loner(&self, around: &Around) -> Option<Another> {
        let is_time = (around.step + u64::from(self.number)) % LOOKS == 0;
        let is_busy = matches!(
            self.mood,
            Mood::WindingUp | Mood::Recovering | Mood::Hunting
        );
        if !is_time || is_busy {
            return None;
        }
        let now = self.foe;
        let last = self.stalk.last;
        let is_about =
            |whom: &Whom| (whom.position - last).length() < TOGETHER || self.sees(around, whom);
        let best = self
            .loneliest(around, is_about)
            .filter(|one| one.foe != now)?;
        let is_better = around
            .living()
            .find(|whom| whom.foe == now)
            .is_none_or(|whom| {
                self.is_alone(around, &best) > self.is_alone(around, whom) + LONELIER
            });
        is_better.then_some(Another::Better(best))
    }
}
