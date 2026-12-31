//! How well somebody fights: whether they go down on a knee to shoot, run from one place to the next, and
//! get behind something before they load, or stand in the open and fumble with what is in their hands.
//!
//! Whoever hunts by a plan of their own does most of that there. This is for everybody else, and for
//! what all of them have in common.

use super::behaviour::Around;
use super::{Enemy, Mood, Role, Whom};
use crate::STEP_RATE;
use crate::health::Limb;
use crate::protocol::{Did, Events};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// How much of that somebody has learnt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tactics {
    /// Nothing, but they also make no mistakes: machines, and whoever has ways of their own.
    #[default]
    None,
    /// They stay in the open, stumble, and get down where they stand when they are hit.
    Clumsy,
    /// They kneel to shoot, and get behind something now and then after they have.
    Trained,
    /// They nearly always do, and run faster.
    Drilled,
    /// The same, and nobody sees them load.
    Expert,
}

/// What is on somebody's mind about that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Drill {
    /// Where whoever they are after was when they got behind something.
    last: Vec3,
    /// For how many steps they stay there.
    stays: u16,
    /// Steps until they think of it again.
    pub(super) waits: u16,
    /// They go to where they have heard somebody, and have not seen them there.
    pub(super) by_ear: bool,
}

/// How much of somebody's height is left on one knee, as the models do it.
pub const LOW: f32 = 0.8;
/// So much lower than their eyes they hold a gun, in metres.
pub(super) const BELOW: f32 = 0.2;
/// Nobody kneels before somebody as near as this, or turns their back to them, in metres.
const CLOSE: f32 = 6.0;
/// How far they look for something to get behind, in metres, and how many places they think of.
const AROUND: f32 = 9.0;
const THOUGHT: usize = 20;
/// They do not run there for longer than this, and stay between these, in steps.
const RUNS: u16 = (STEP_RATE * 5) as u16;
const STAYS: [u16; 2] = [(STEP_RATE * 5 / 4) as u16, (STEP_RATE * 11 / 4) as u16];
/// Guards stay down for so long where they have run to, in steps, if they knew of somebody so many seconds ago.
const LOOKS_OUT: u16 = 70;
const WARY: u32 = 12;
/// If there was nothing they think of it again after so many.
const AGAIN: u16 = (STEP_RATE * 2) as u16;
/// Whoever holds a place and is shot at from where they cannot do anything about it looks further for that, in
/// metres, and stays longer. Else they get behind something only every so many steps: the others are there to
/// be hidden behind.
const FURTHER: f32 = 14.0;
const SITS: [u16; 2] = [(STEP_RATE * 6) as u16, (STEP_RATE * 10) as u16];
const PROUD: u16 = (STEP_RATE * 12) as u16;
/// The fastest that anybody runs from one place to the next, in metres a second, and how far it has to be.
const FASTEST: f32 = 5.0;
const FAR: f32 = 3.5;
/// Guards run no more than so many times faster, as there are four of them with one boss.
const GUARDS: f32 = 1.5;
/// Further off than this whoever comes for somebody and does not see them runs as well, in metres.
const UNSEEN: f32 = 18.0;
/// So much longer is a step then.
const LONGER: f32 = 1.35;
/// So many of a hundred times whoever is clumsy fumbles before a shot or a blow, and one of so many steps
/// on the run they stumble. It takes them between so many steps to get over that.
const FUMBLES: u32 = 20;
const STUMBLES: u32 = 480;
const TAKES: [u16; 2] = [45, 85];
/// So many of a hundred times they get down where they are when they are hit.
const COWERS: u32 = 35;

impl Tactics {
    /// How many of a hundred times they get behind something after they have shot, and once they are hit.
    fn hides(self) -> [u32; 2] {
        match self {
            Self::None | Self::Clumsy => [0, 0],
            Self::Trained => [40, 55],
            Self::Drilled => [70, 80],
            Self::Expert => [80, 90],
        }
    }

    /// How much faster they run where they do not want to be seen.
    fn faster(self) -> f32 {
        match self {
            Self::None | Self::Clumsy => 1.0,
            Self::Trained => 1.45,
            Self::Drilled => 1.6,
            Self::Expert => 1.75,
        }
    }
}

impl Drill {
    /// Everything about it as numbers, to compare it by. There are none for whoever never thinks of it.
    pub fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self {
            last,
            stays,
            waits,
            by_ear,
        } = *self;
        let all = [last.x, last.y, last.z].map(f32::to_bits);
        let all = all
            .into_iter()
            .chain([stays, waits, by_ear.into()].map(u32::from));
        all.filter(|_| *self != Self::default())
    }
}

/// Any number from the first to the second.
fn between(rng: &mut Rng, [least, most]: [u16; 2]) -> u16 {
    least + rng.below(u32::from(most - least) + 1) as u16
}

impl Enemy {
    pub(super) fn tactics(&self) -> Tactics {
        self.kind.wits.tactics
    }

    /// Whether it is behind something, or as good as, and has not looked out again yet.
    fn waits_behind(&self) -> bool {
        match self.kind.stalks.map(|stalks| stalks.role) {
            Some(Role::Elite) => self.mood == Mood::Recovering && self.stalk.hides(),
            Some(Role::Guard { .. }) => {
                self.mood == Mood::Searching && self.since < LOOKS_OUT && self.stalk.is_fresh(WARY)
            }
            _ => false,
        }
    }

    /// Whether it is down on one knee.
    pub fn kneels(&self) -> bool {
        self.kneels
    }

    /// How much of its height there is just now.
    pub(super) fn height(&self) -> f32 {
        if self.kneels { LOW } else { 1.0 }
    }

    /// Whether it runs from one place to the next with its head down, and cannot shoot.
    pub fn is_dashing(&self) -> bool {
        let flat = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        self.tactics() > Tactics::Clumsy && flat.length() > self.kind.hunts * 1.2
    }

    /// How fast it goes to a place that is not right before it.
    pub(super) fn dash(&self) -> f32 {
        let hunts = self.kind.hunts;
        let way = self.goal - self.position;
        if Vec3::new(way.x, 0.0, way.z).length() < FAR || self.health.broken(Limb::LEGS) > 0 {
            return hunts;
        }
        let guards =
            (self.kind.stalks).is_some_and(|stalks| matches!(stalks.role, Role::Guard { .. }));
        let most = if guards { GUARDS } else { f32::MAX };
        (hunts * self.tactics().faster().min(most)).min(FASTEST.max(hunts))
    }

    /// How fast it comes nearer to somebody so far away.
    pub(super) fn nears(&self, sees: bool, whom: &Whom) -> f32 {
        let away = (whom.position - self.position).length();
        if !sees && away > UNSEEN || self.hears_busy(whom) {
            self.dash()
        } else if self.creeps(sees, whom) {
            self.kind.roams
        } else {
            self.kind.hunts
        }
    }

    /// Whether it goes slowly although it is after somebody, to be heard less.
    pub fn is_creeping(&self) -> bool {
        let flat = Vec3::new(self.velocity.x, 0.0, self.velocity.z).length();
        let is_slow = flat > 0.1 && flat <= self.kind.roams * 1.05;
        is_slow && self.tactics() > Tactics::Clumsy && self.kind.roams < self.kind.hunts * 0.8
    }

    /// How long its steps are at this speed.
    pub(super) fn strides_at(&self, speed: f32) -> f32 {
        // Those who kneel are the ones who also have a clip for that.
        let is_fast = self.kind.wits.kneels
            && self.tactics() > Tactics::Clumsy
            && speed > self.kind.hunts * 1.2;
        let is_slow = self.tactics() > Tactics::Clumsy && speed <= self.kind.roams;
        match (is_fast, is_slow) {
            (true, _) => self.kind.strides[1] * LONGER,
            (_, true) => self.kind.strides[0],
            _ => self.kind.strides[1],
        }
    }

    /// Go down on a knee, or get up again, at the end of a step.
    pub(super) fn sets_posture(&mut self, around: &Around, whom: &Whom) {
        if !self.kind.wits.kneels || self.is_dead() {
            self.kneels = false;
            return;
        }
        let has_gun = self.kind.attack.hits.is_some();
        let knows_how = self.tactics() > Tactics::Clumsy;
        self.kneels = match self.mood {
            Mood::Ducking | Mood::Covering => true,
            // It has made up its mind before it aims.
            Mood::WindingUp if self.since > 0 => self.kneels,
            Mood::WindingUp => {
                let away = (whom.position - self.position).length();
                // Not only its eyes have to be above what it kneels behind, but its gun too.
                let low = self.position + Vec3::new(0.0, self.kind.eyes * LOW - BELOW, 0.0);
                let shoots = |high: Vec3| around.level.is_seen_by_enemies(low, high);
                has_gun && knows_how && away > CLOSE && shoots(whom.eye) && shoots(whom.chest)
            }
            Mood::Recovering => self.kneels || self.waits_behind(),
            Mood::Searching => self.waits_behind(),
            _ => false,
        };
    }

    /// Whether somebody with their eye here could shoot at it if it was there on one knee.
    pub(super) fn is_open_to(&self, around: &Around, eye: Vec3, there: Vec3) -> bool {
        let part = if self.kind.wits.kneels { LOW } else { 1.0 };
        let head = there + Vec3::new(0.0, self.kind.eyes * part, 0.0);
        around.level.is_seen_by_enemies(head, eye)
    }

    /// Whether somebody there sees any of it: whoever is large sticks out at the sides.
    fn sticks_out(&self, around: &Around, eye: Vec3, there: Vec3) -> bool {
        let aside = eye - there;
        let aside = Vec3::new(-aside.z, 0.0, aside.x).normalized() * self.kind.body.half_width;
        let parts = [0.25, 0.6, 0.95].map(|part| Vec3::new(0.0, self.kind.eyes * part, 0.0));
        let mut all = parts
            .into_iter()
            .flat_map(|up| [there + up, there + up + aside, there + up - aside]);
        all.any(|at| around.level.is_seen_by_enemies(at, eye))
    }

    /// The nearest place it thinks of where whoever it is after does not see it. That can be right behind
    /// what it stands at.
    fn finds_cover(&self, around: &Around, whom: &Whom, rng: &mut Rng) -> Option<Vec3> {
        let holds = self.kind.keeps > 0;
        let shows = |at: Vec3| match holds {
            true => self.sticks_out(around, whom.eye, at),
            false => self.is_open_to(around, whom.eye, at),
        };
        if !shows(self.position) {
            return Some(self.position);
        }
        let around_it = if holds { FURTHER } else { AROUND };
        let far = |at: &Vec3| (*at - self.position).length();
        let places = (0..THOUGHT).filter_map(|_| {
            let at = around.paths.anywhere_near(self.position, around_it, rng)?;
            let fits = (at - whom.position).length() > CLOSE
                && self.within_reach_of_home(at) == at
                && !self.kind.body.is_stuck(around.level, at)
                && !shows(at);
            fits.then_some(at)
        });
        places.min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Think of getting behind something, and do so. `is_hit` is whether somebody has just hit it. Returns
    /// whether it is busy with that.
    pub(super) fn covers(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        is_hit: bool,
        rng: &mut Rng,
        events: &mut Events,
    ) -> bool {
        self.drill.waits = self.drill.waits.saturating_sub(1);
        let away = (whom.position - self.position).length();
        match self.mood {
            Mood::Dashing => {
                let is_there = self.go(around, self.dash(), events) || self.since > RUNS;
                if away < CLOSE && self.sees(around, whom) {
                    self.become_(Mood::Hunting);
                } else if is_there {
                    self.become_(Mood::Covering);
                }
                return true;
            }
            Mood::Covering => {
                self.turn_to(self.drill.last);
                // Behind something is where one loads.
                let loads = self.kind.attack.reload > 0 && self.left == 0;
                let stays = match loads {
                    true => self.kind.attack.reload.max(self.drill.stays),
                    false => self.drill.stays,
                };
                let is_found = is_hit
                    || self.since > self.kind.startled
                        && (self.sees(around, whom) || self.hears_busy(whom));
                if self.since < stays && (loads || !is_found) {
                    return true;
                }
                if loads {
                    self.left = self.kind.attack.holds;
                }
                // It gets up, and shoots from there if it can. If not, it goes to where they were.
                self.goal = self.within_reach_of_home(self.drill.last);
                self.drill.waits = if self.kind.keeps > 0 { PROUD } else { 0 };
                self.become_(Mood::Hunting);
                return true;
            }
            Mood::Fumbling => {
                if self.since >= self.drill.stays {
                    self.become_(Mood::Hunting);
                }
                return true;
            }
            _ => {}
        }
        // Whoever hunts by a plan has their own way of it, and nobody runs from the last wave.
        if self.kind.stalks.is_some() || self.is_flood || whom.is_dead {
            return false;
        }
        if self.tactics() == Tactics::Clumsy {
            return self.fumbles(whom, is_hit, away, rng, events);
        }
        // Whoever cannot get at them, or shoot back, does not stand there for them.
        let is_calm = matches!(self.mood, Mood::Standing | Mood::Roaming | Mood::Startled);
        let is_target = is_hit
            && !self.is_at_home(whom.position)
            && away > self.kind.attack.reach
            && (is_calm || matches!(self.mood, Mood::Hunting | Mood::Recovering));
        let place = is_target.then(|| self.finds_cover(around, whom, rng));
        if let Some(place) = place.flatten() {
            self.hides_at(place, whom, between(rng, SITS));
            return true;
        }
        let [after, once_hit] = self.tactics().hides();
        let after = if self.kind.keeps > 0 { 0 } else { after };
        let is_free = matches!(self.mood, Mood::Hunting | Mood::Recovering);
        let is_empty = self.mood == Mood::Loading && self.since == 1;
        let has_shot = self.mood == Mood::Recovering && self.since == 1 && self.since_shot <= 2;
        let share = match (is_empty, is_hit && is_free, has_shot) {
            (true, ..) if self.tactics() == Tactics::Expert => 100,
            (_, true, _) => once_hit,
            (.., true) => after,
            _ => return false,
        };
        let has_gun = self.kind.attack.hits.is_some();
        let waits = self.drill.waits > 0 && !(is_empty && self.kind.keeps > 0);
        if !has_gun || waits || away < CLOSE || rng.below(100) >= share {
            return false;
        }
        let Some(place) = self.finds_cover(around, whom, rng) else {
            self.drill.waits = AGAIN;
            return false;
        };
        self.hides_at(place, whom, between(rng, STAYS));
        true
    }

    /// Get there, and stay for so many steps.
    fn hides_at(&mut self, place: Vec3, whom: &Whom, stays: u16) {
        self.drill.last = whom.position;
        self.drill.stays = stays;
        self.knows = 0;
        self.goal = place;
        self.become_(match place == self.position {
            true => Mood::Covering,
            false => Mood::Dashing,
        });
    }

    /// What goes wrong for whoever has never learnt it.
    fn fumbles(
        &mut self,
        whom: &Whom,
        is_hit: bool,
        away: f32,
        rng: &mut Rng,
        events: &mut Events,
    ) -> bool {
        let is_free = matches!(self.mood, Mood::Hunting | Mood::Recovering);
        if is_hit && is_free && away > CLOSE && rng.below(100) < COWERS {
            self.drill.last = whom.position;
            self.drill.stays = between(rng, TAKES);
            self.become_(Mood::Covering);
            return true;
        }
        let begins = self.mood == Mood::WindingUp && self.since == 1;
        let runs = self.mood == Mood::Hunting && self.velocity.length() > self.kind.hunts * 0.5;
        let is_time = begins && rng.below(100) < FUMBLES
            || runs && away > CLOSE / 2.0 && rng.below(STUMBLES) == 0;
        if !is_time {
            return false;
        }
        self.drill.stays = between(rng, TAKES);
        events.push(self.did(Did::Fumbled));
        self.become_(Mood::Fumbling);
        true
    }
}

wire!(
    enum Tactics {
        None,
        Clumsy,
        Trained,
        Drilled,
        Expert,
    }
);
