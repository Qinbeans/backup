//! Whoever is badly hurt and knows how to treat it runs to where nobody sees them, kneels down and does so,
//! while their guards go for whoever is after them. Whoever hurts them enough meanwhile spoils it, and a
//! grenade drives them out. Each has only so many of those.

use super::behaviour::Around;
use super::foes::Whom;
use super::{Enemy, Mood};
use crate::health::Limb;
use crate::protocol::{Did, Event, Events};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Times are in steps, and shares are parts of a hundred of what its chest takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mends {
    /// It does so once there is less than this share left.
    pub below: u8,
    /// How often, whether it comes to anything or not.
    pub times: u8,
    /// How long it kneels, and how much it gets back at the end of it.
    pub takes: u16,
    pub gets: u8,
    /// As much damage in that time spoils it.
    pub spoils: u16,
    /// How fast it runs there, in metres a second, and how far off that is at most.
    pub speed: f32,
    pub within: f32,
}

wire!(struct Mends { below, times, takes, gets, spoils, speed, within });

/// What it has done of that so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Mending {
    used: u8,
    /// How much it was hurt since it knelt down.
    hurt: u16,
    /// Until it looks for a place again.
    waits: u16,
}

wire!(struct Mending { used, hurt, waits });

/// How many places it thinks of at once, and how long it takes until it does again.
const THOUGHT: usize = 24;
const AGAIN: u16 = 90;
/// It does not run for longer than this.
const RUNS: u16 = 600;
/// How much nearer to somebody it may get by it, in metres.
const NEARER: f32 = 2.0;

impl Mending {
    pub fn numbers(self) -> [u32; 3] {
        [self.used.into(), self.hurt.into(), self.waits.into()]
    }
}

impl Enemy {
    /// Whether it is out of the fight just now to treat a wound, or on its way to that.
    pub fn is_mending(&self) -> bool {
        matches!(self.mood, Mood::FallingBack | Mood::Mending)
    }

    /// Returns whether it is busy with that.
    pub(super) fn mends(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) -> bool {
        let Some(mends) = self.kind.mends else {
            return false;
        };
        let full = self.kind.health.left(Limb::Torso);
        self.mending.waits = self.mending.waits.saturating_sub(1);
        match self.mood {
            Mood::FallingBack => {
                let is_there = self.go(around, mends.speed, events) || self.since > RUNS;
                if is_there && self.is_unseen(around, self.position) {
                    self.mending.hurt = 0;
                    let (who, at) = (self.number, self.position);
                    let did = Did::Knelt;
                    events.push(Event::Enemy { who, at, did });
                    self.become_(Mood::Mending);
                } else if is_there {
                    // Somebody came after it, or there is no way.
                    self.mending.waits = AGAIN;
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Mending => {
                self.turn_to(whom.position);
                if self.since >= mends.takes {
                    let gets = u32::from(full) * u32::from(mends.gets) / 100;
                    self.health.mend(Limb::Torso, gets as u16, full);
                    self.mending.used += 1;
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Hunting | Mood::Searching | Mood::Stalking | Mood::Recovering => {
                let share = u32::from(self.health.left(Limb::Torso)) * 100;
                let is_hurt = share < u32::from(full) * u32::from(mends.below);
                let may = self.mending.used < mends.times && self.mending.waits == 0;
                if !is_hurt || !may {
                    return false;
                }
                let Some(place) = self.hides(around, whom, mends.within, rng) else {
                    self.mending.waits = AGAIN;
                    return false;
                };
                self.goal = place;
                self.become_(Mood::FallingBack);
            }
            _ => return false,
        }
        true
    }

    /// Take in what somebody did to it while it kneels. Returns whether that was enough.
    pub(super) fn is_spoilt(&mut self, damage: u16) -> bool {
        let Some(mends) = self.kind.mends.filter(|_| self.mood == Mood::Mending) else {
            return false;
        };
        self.mending.hurt = self.mending.hurt.saturating_add(damage);
        let is_enough = self.mending.hurt >= mends.spoils;
        self.mending.used += u8::from(is_enough);
        is_enough
    }

    /// Whether none of the players could see it there.
    fn is_unseen(&self, around: &Around, place: Vec3) -> bool {
        let head = place + Vec3::new(0.0, self.kind.eyes, 0.0);
        let mut all = around.living();
        !all.any(|one| around.level.is_seen_by_enemies(head, one.eye))
    }

    /// The nearest place it thinks of where it would be out of sight, and that is not towards somebody.
    fn hides(&self, around: &Around, whom: &Whom, within: f32, rng: &mut Rng) -> Option<Vec3> {
        let away = |place: Vec3| (whom.position - place).length();
        let least = away(self.position) - NEARER;
        let far = |place: &Vec3| (*place - self.position).length();
        let places = (0..THOUGHT).filter_map(|_| {
            let place = around.paths.anywhere_near(self.position, within, rng)?;
            let fits = away(place) > least
                && self.within_reach_of_home(place) == place
                && !self.kind.body.is_stuck(around.level, place)
                && self.is_unseen(around, place);
            fits.then_some(place)
        });
        places.min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}
