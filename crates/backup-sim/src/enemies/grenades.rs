//! What an enemy does about a grenade: it runs from one that lies near it, and gets behind something. Some
//! throw one themselves at a player who stays hidden for long. That is seen and heard before it comes.

use super::behaviour::Around;
use super::launchers::Launches;
use super::tactics::Tactics;
use super::{Enemy, Mood, Whom};
use crate::explosives::{Danger, Grenade, Live};
use crate::level::Level;
use crate::protocol::{Did, Events};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// What the rules have to know about that. Times are in steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wits {
    /// Whether it runs from what is about to go off.
    pub evades: bool,
    pub throws: Option<Throws>,
    pub launches: Option<Launches>,
    /// How well it fights, and whether its body can go down on one knee for that.
    pub tactics: Tactics,
    pub kneels: bool,
}

/// How somebody throws grenades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throws {
    pub grenade: Grenade,
    /// How many they have.
    pub carries: u8,
    /// How near and how far off somebody is whom they throw one at, in metres.
    pub from: f32,
    pub to: f32,
    /// For how long somebody has to stay where they cannot be seen.
    pub after: u16,
    /// The warning, with the pin already out.
    pub wind_up: u16,
    /// They think of it once in so many steps, and do it so many times of a hundred.
    pub every: u16,
    pub percent: u8,
}

/// What is on its mind about them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Wary {
    /// Steps since it has seen one near it, and whether it runs already.
    noticed: u16,
    runs: bool,
    /// Steps since it got away from it as far as it can. 0 while it still runs.
    stays: u16,
    /// Where it wanted to go before.
    back: Vec3,
    /// How many it has thrown.
    thrown: u8,
    /// The pin of the one in its hand is out.
    pulled: bool,
    /// For how many steps somebody has been hidden from it, and where they were then.
    hidden: u16,
    spot: Vec3,
    /// How it is to be thrown.
    way: Vec3,
}

/// Steps until somebody has understood what it is that lies there.
const REACTS: u16 = 22;
/// How much faster than they hunt they run from it.
const FASTER: f32 = 1.45;
/// It is noticed from this far beyond where it hurts, in metres, and behind one's back only so near.
const NOTICES: f32 = 1.0;
const FELT: f32 = 4.5;
/// How far somebody looks for something to get behind, in metres.
const LOOKS: [f32; 3] = [7.0, 3.5, 2.0];
/// Something between them and it is worth as much as so many metres.
const COVER: f32 = 7.0;
/// Nobody runs for less than this, in the same measure.
const BETTER: f32 = 0.5;
/// For how many steps it does not come out again, at most, and how often it looks for a better place.
const WAITS: u16 = 120;
const LOOKS_ON: u16 = 20;
/// How long it stays down before it does something else, in steps.
const DUCKS: u16 = 25;
/// Whoever moves further than this, in metres, does not hide.
const STAYS: f32 = 2.5;
/// How fast one can be thrown at most, in metres a second.
const STRONG: f32 = 17.0;
/// How steeply it is thrown: as high as this for each metre ahead. The first that gets there is taken.
const STEEP: [f32; 5] = [0.9, 1.5, 0.6, 0.35, 0.15];
/// It is to come down this part of the way there, as it rolls on, and no further off than so many metres.
const SHORT: f32 = 0.88;
const NEAR: f32 = 4.0;
/// How far aside it is thrown at most, in metres.
const ASIDE: f32 = 1.4;
/// How fast things fall, in metres a second, faster by this much every second.
const FALLS: f32 = 9.81;
/// The way that it flies is looked at in pieces of so many seconds.
const PIECE: f32 = 0.05;

impl Wary {
    pub fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self {
            noticed,
            runs,
            stays,
            back,
            thrown,
            pulled,
            hidden,
            spot,
            way,
        } = *self;
        let floats = [back, spot, way].into_iter();
        let floats = floats.flat_map(|v| [v.x, v.y, v.z]).map(f32::to_bits);
        let small = [
            u32::from(noticed) << 16 | u32::from(hidden),
            u32::from(stays) << 16
                | u32::from(thrown) << 2
                | u32::from(pulled) << 1
                | u32::from(runs),
        ];
        floats.chain(small)
    }
}

/// Whether nothing that stops splinters is between them.
fn is_open(level: &Level, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    (level.first_hit(from, way.normalized()).at - from).length() >= way.length() - 0.05
}

/// Where something ends up that is thrown like this: the first that it hits.
pub(super) fn comes_down(level: &Level, from: Vec3, velocity: Vec3) -> Vec3 {
    let (mut at, mut velocity) = (from, velocity);
    for _ in 0..80 {
        velocity.y -= FALLS * PIECE;
        let way = velocity * PIECE;
        let hit = level.first_hit(at, way.normalized());
        if (hit.at - at).length() <= way.length() {
            return hit.at;
        }
        at += way;
    }
    at
}

impl Enemy {
    /// How many grenades it still has.
    pub fn grenades(&self) -> u8 {
        let carries = self.kind.wits.throws.map_or(0, |throws| throws.carries);
        carries.saturating_sub(self.wary.thrown)
    }

    /// Whether it runs from one.
    pub fn is_scared(&self) -> bool {
        self.wary.runs
    }

    fn hand(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.kind.eyes + 0.15, 0.0)
    }

    /// The nearest that it knows of.
    fn danger(&self, around: &Around) -> Option<Danger> {
        let away = |danger: &Danger| (danger.at - self.position).length();
        let near = around.dangers.iter().filter(|danger| {
            let far = away(danger);
            far < danger.wide + NOTICES
                && (self.wary.runs || far < FELT || self.is_facing(danger.at))
                && is_open(
                    around.level,
                    danger.at + Vec3::new(0.0, 0.1, 0.0),
                    self.middle(),
                )
        });
        near.min_by(|a, b| away(a).total_cmp(&away(b))).copied()
    }

    /// Get out of the way of one that lies near. Returns whether it is busy with that.
    pub(super) fn runs_from(&mut self, around: &mut Around, events: &mut Events) -> bool {
        if !self.kind.wits.evades || (around.dangers.is_empty() && !self.wary.runs) {
            return false;
        }
        // Whoever has pulled a pin throws that one first, and nobody stops in the middle of a charge.
        if matches!(
            self.mood,
            Mood::Throwing
                | Mood::Levelling
                | Mood::Recovering
                | Mood::Charging
                | Mood::Dazed
                | Mood::Quaking
                | Mood::Rearing
                | Mood::Stamping
        ) {
            return false;
        }
        let exposed = self.danger(around);
        self.wary.noticed = match exposed {
            Some(_) => self.wary.noticed.saturating_add(1),
            None => 0,
        };
        let is_sure = self.wary.noticed >= REACTS;
        if !self.wary.runs {
            let Some(danger) = exposed.filter(|_| is_sure) else {
                return false;
            };
            events.push(self.did(Did::Scared));
            (self.wary.runs, self.wary.back) = (true, self.goal);
            self.kneels = false;
            self.gets_away(around, &danger);
        } else if self.wary.stays > 0 {
            if !self.is_near_one(around) {
                self.calms_down();
                return false;
            }
            self.wary.stays = self.wary.stays.saturating_add(1);
            // Whoever has waited for long enough only runs from what lies at their feet.
            let far = if self.holds_on() { f32::MAX } else { FELT };
            let is_time = is_sure && self.wary.stays % LOOKS_ON == 0;
            let danger = exposed.filter(|danger| {
                let away = (danger.at - self.position).length();
                is_time && away < far
            });
            if let Some(danger) = danger {
                self.gets_away(around, &danger);
            }
        } else {
            match exposed {
                Some(danger) if self.since % 45 == 0 => self.gets_away(around, &danger),
                None if !self.is_near_one(around) => self.wary.stays = 1,
                _ => {}
            }
        }
        if self.wary.stays > 0 {
            return false;
        }
        if self.go(around, self.kind.hunts * FASTER, events) {
            self.wary.stays = 1;
        }
        true
    }

    /// Whether it stays where it got to. It turns, ducks and shoots there, but does not walk.
    pub(super) fn holds_on(&self) -> bool {
        self.wary.runs && (1..=WAITS).contains(&self.wary.stays)
    }

    /// Whether one lies so near that it would be hurt without cover.
    fn is_near_one(&self, around: &Around) -> bool {
        let mut all = around.dangers.iter();
        all.any(|danger| (danger.at - self.position).length() < danger.wide + NOTICES)
    }

    fn calms_down(&mut self) {
        (self.wary.runs, self.wary.stays) = (false, 0);
        if self.knows == 0 {
            self.goal = self.wary.back;
        }
    }

    /// Run to a better place, or get down where it is if there is none.
    fn gets_away(&mut self, around: &Around, danger: &Danger) {
        let Some(place) = self.shelter(around, danger) else {
            self.wary.stays = self.wary.stays.max(1);
            return;
        };
        self.goal = place;
        self.wary.stays = 0;
        self.become_(Mood::Hunting);
    }

    /// Stay down behind something and look out for whom it is after, unless it can attack them from
    /// there. Returns whether it is busy with that.
    pub(super) fn ducks(&mut self, around: &mut Around, whom: &Whom) -> bool {
        if !self.holds_on() {
            if self.mood == Mood::Ducking {
                self.become_(Mood::Hunting);
            }
            return false;
        }
        let is_down = self.mood == Mood::Ducking;
        let is_free = matches!(
            self.mood,
            Mood::Hunting | Mood::Searching | Mood::Stalking | Mood::Startled
        );
        if !is_down && !is_free {
            return false;
        }
        let is_near = (whom.position - self.position).length() <= self.kind.attack.reach;
        let attacks =
            is_near && !whom.is_dead && self.sees(around, whom) && !self.is_blocked(around, whom);
        if attacks {
            if is_down && self.since < DUCKS {
                self.turn_to(whom.position);
                return true;
            }
            if is_down {
                self.become_(Mood::Hunting);
            }
            return false;
        }
        if !is_down {
            self.become_(Mood::Ducking);
        }
        self.turn_to(whom.position);
        true
    }

    /// The best place near by to get away from it, if that is any better than here.
    fn shelter(&self, around: &Around, danger: &Danger) -> Option<Vec3> {
        let from = danger.at + Vec3::new(0.0, 0.15, 0.0);
        let far = |place: Vec3| (place - danger.at).length().min(danger.wide * 1.2);
        let covered = |place: Vec3| {
            let chest = place + Vec3::new(0.0, 1.0, 0.0);
            let is_covered = !is_open(around.level, from, chest);
            if is_covered { COVER } else { 0.0 }
        };
        let own = far(self.position) + covered(self.position) + BETTER;
        let mut best = (own, None);
        for away in LOOKS {
            for i in 0..12u16 {
                let (sin, cos) = Turn(i * 5461).sin_cos();
                let there = self.position + Vec3::new(sin, 0.0, -cos) * away;
                let Some(place) = around.paths.stands(there, 1.2) else {
                    continue;
                };
                // It is no use if the way there leads past it.
                let way = (place - self.position).normalized();
                let past = (danger.at - self.position).normalized().dot(way).max(0.0);
                let worth = far(place) + covered(place)
                    - past * 8.0
                    - (place - self.position).length() * 0.2;
                if worth > best.0 {
                    best = (worth, Some(place));
                }
            }
        }
        best.1
    }

    /// Somebody dead lets go of the one in their hand.
    pub(super) fn lets_fall(&mut self, around: &mut Around) {
        let Some(throws) = self.kind.wits.throws.filter(|_| self.wary.pulled) else {
            return;
        };
        self.wary.pulled = false;
        self.wary.thrown = self.wary.thrown.saturating_add(1);
        let at = self.position + Vec3::new(0.0, 0.7, 0.0);
        let rng = self.chances(around);
        let one = Live::thrown(&throws.grenade, throws.grenade.fuse, self.as_foe(), rng);
        around.friends.thrown.push(one.from(at, Vec3::ZERO));
    }

    /// Think of throwing one, and do so. Returns whether it is busy with that.
    pub(super) fn throws_at(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) -> bool {
        let Some(throws) = self.kind.wits.throws else {
            return false;
        };
        if self.mood == Mood::Throwing {
            self.turn_to(self.position + self.wary.way);
            if self.since >= throws.wind_up {
                (self.wary.pulled, self.wary.hidden) = (false, 0);
                self.wary.thrown = self.wary.thrown.saturating_add(1);
                let own = self.chances(around);
                let one = Live::thrown(&throws.grenade, throws.grenade.fuse, self.as_foe(), own);
                around
                    .friends
                    .thrown
                    .push(one.from(self.hand(), self.wary.way));
                events.push(self.did(Did::Threw));
                self.become_(Mood::Recovering);
            }
            return true;
        }
        // A hit has made it drop everything else, and it holds on to that.
        self.wary.pulled = false;
        if self.grenades() == 0 || whom.is_dead || !whom.is_player() {
            self.wary.hidden = 0;
            return false;
        }
        let is_after = matches!(
            self.mood,
            Mood::Hunting | Mood::Searching | Mood::Stalking | Mood::WindingUp
        );
        // It takes no look at every step.
        if (around.step + u64::from(self.number)) % 6 == 0 {
            let has_moved = (whom.position - self.wary.spot).length() > STAYS;
            let is_known = match self.kind.stalks {
                Some(_) => self.stalk.is_fresh(20),
                None => self.kind.tracks || self.is_flood || self.knows > 0 || self.wary.hidden > 0,
            };
            if has_moved || !is_after || !is_known || self.sees(around, whom) {
                (self.wary.hidden, self.wary.spot) = (0, whom.position);
            }
        }
        if is_after {
            self.wary.hidden = self.wary.hidden.saturating_add(1);
        }
        let far = (whom.position - self.position).length();
        if self.wary.hidden < throws.after
            || (self.wary.hidden - throws.after) % throws.every.max(1) != 0
            || !(throws.from..=throws.to).contains(&far)
            || rng.below(100) >= u32::from(throws.percent)
        {
            return false;
        }
        let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * ASIDE;
        let there = self.wary.spot + Vec3::new(aside(), 0.1, aside());
        let wide = throws.grenade.burst.fears() * 0.7;
        let own = around.friends.all.iter().flatten();
        let mut own = own.filter(|one| !one.is_dead() && !one.is_against(self));
        if own.any(|one| (one.position - there).length() < wide) {
            return false;
        }
        let Some(way) = self.aims_throw(around.level, there) else {
            return false;
        };
        self.wary.way = way;
        self.wary.pulled = true;
        events.push(self.did(Did::Pinned));
        self.become_(Mood::Throwing);
        true
    }

    /// How to throw something so that it comes down there, if that can be done.
    fn aims_throw(&self, level: &Level, there: Vec3) -> Option<Vec3> {
        let from = self.hand();
        let away = there - from;
        let flat = Vec3::new(away.x, 0.0, away.z);
        let far = flat.length() * SHORT;
        let ahead = flat.normalized();
        STEEP.into_iter().find_map(|steep| {
            let falls = far * steep - away.y;
            if falls <= 0.1 {
                return None;
            }
            let along = (FALLS * far * far / (2.0 * falls)).sqrt();
            let velocity = ahead * along + Vec3::new(0.0, along * steep, 0.0);
            let ends = comes_down(level, from, velocity);
            let is_there = (ends - there).length() < NEAR;
            (velocity.length() <= STRONG && is_there).then_some(velocity)
        })
    }
}

wire!(struct Wits { evades, throws, launches, tactics, kneels });
wire!(struct Throws { grenade, carries, from, to, after, wind_up, every, percent });
