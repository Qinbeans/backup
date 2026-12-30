//! An enemy with a launcher. It raises it at where somebody is just then and says so, waits, and fires at
//! that place, so that whoever has heard it can be gone. It never does with its own people near there, nor
//! at anybody who is too near for a round to go off.

use super::behaviour::{Around, Blow, LUNGES};
use super::grenades::comes_down;
use super::{Enemy, Mood, Whom};
use crate::explosives::{Live, lifted};
use crate::player::Round;
use crate::protocol::{Did, Events, Harm};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// How somebody uses a launcher. Times are in steps, and lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launches {
    pub round: Round,
    /// How many rounds they have for it.
    pub carries: u8,
    /// Whether it flies straight at somebody, or in an arc that comes down behind things.
    pub is_flat: bool,
    pub from: f32,
    pub to: f32,
    /// The warning, and how long nothing comes after a shot.
    pub wind_up: u16,
    pub waits: u16,
    /// Whether they get away from somebody nearer than `from`, or go at them with what else they have.
    pub backs_off: bool,
}

/// What is on its mind about that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Levels {
    fired: u8,
    /// Steps until it may fire again.
    waits: u16,
    way: Vec3,
}

/// For how long it still fires at where it has seen somebody last.
const REMEMBERS: u16 = 240;
/// How near to where it is meant one has to come down, in metres.
const NEAR: f32 = 3.0;
/// How steeply an arc begins, as metres up for each one ahead.
const STEEP: [f32; 4] = [0.7, 1.0, 0.45, 1.5];
/// How far somebody looks for a place further off, in metres.
const BACK: [f32; 2] = [7.0, 3.5];
/// For how long whoever has something to hide behind stays behind it after a shot.
const LOWERS: u16 = 45;

impl Levels {
    pub fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self { fired, waits, way } = *self;
        [
            u32::from(fired) << 16 | u32::from(waits),
            way.x.to_bits(),
            way.y.to_bits(),
            way.z.to_bits(),
        ]
        .into_iter()
    }
}

impl Enemy {
    /// How many rounds it still has for its launcher.
    pub fn rounds_to_launch(&self) -> u8 {
        let carries = self.kind.wits.launches.map_or(0, |own| own.carries);
        carries.saturating_sub(self.levels.fired)
    }

    /// How many it has fired.
    pub fn launched(&self) -> u8 {
        self.levels.fired
    }

    /// Fire a launcher, or get where that can be done. Returns whether it is busy with that.
    pub(super) fn launches_at(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        events: &mut Events,
    ) -> bool {
        let Some(launches) = self.kind.wits.launches else {
            return false;
        };
        self.levels.waits = self.levels.waits.saturating_sub(1);
        if self.mood == Mood::Levelling {
            self.turn_to(self.position + self.levels.way);
            let is_covered = self.has_cover();
            let is_free = !launches.is_flat || !self.has_friend_before(around, whom);
            if self.since >= launches.wind_up && self.fired == 0 && is_free {
                self.launch(&launches, around, events);
                match is_covered {
                    true => self.fired = 1,
                    false => self.become_(Mood::Recovering),
                }
            } else if self.since >= launches.wind_up + LOWERS {
                self.become_(Mood::Hunting);
            }
            return true;
        }
        let is_after = matches!(self.mood, Mood::Hunting | Mood::Searching | Mood::Stalking);
        if self.rounds_to_launch() == 0 || !is_after || whom.is_dead {
            return false;
        }
        let far = (whom.position - self.position).length();
        if far < launches.from {
            return launches.backs_off && !self.holds_on() && self.backs_off(around, whom, events);
        }
        // It takes no look at every step.
        if self.levels.waits > 0
            || far > launches.to
            || (around.step + u64::from(self.number)) % 6 != 0
        {
            return false;
        }
        let sees = self.sees(around, whom);
        if !(sees || self.knows > 0 && self.since < REMEMBERS && !launches.is_flat) {
            return false;
        }
        let there =
            whom.position + Vec3::new(0.0, if sees && launches.is_flat { 0.7 } else { 0.1 }, 0.0);
        let wide = launches.round.bursts.map_or(0.0, |own| own.burst.fears());
        let own = around.friends.all.iter().flatten();
        let mut own = own.filter(|one| !one.is_dead() && !one.is_against(self));
        if own.any(|one| (one.position - there).length() < wide * 0.7)
            || launches.is_flat && self.has_friend_before(around, whom)
        {
            return false;
        }
        let Some(way) = self.aims_launcher(&launches, around, there) else {
            return false;
        };
        self.levels.way = way;
        events.push(self.did(Did::Levelled));
        self.become_(Mood::Levelling);
        true
    }

    fn launch(&mut self, launches: &Launches, around: &mut Around, events: &mut Events) {
        self.levels.fired = self.levels.fired.saturating_add(1);
        self.levels.waits = launches.waits;
        let own = self.chances(around);
        if let Some(one) = Live::launched(&launches.round, self.as_foe(), own) {
            let one = one.from(self.shoulder(), self.levels.way);
            around.friends.thrown.push(one);
        }
        events.push(self.did(Did::Launched));
    }

    /// Whoever hunts and has a launcher but no gun strikes whoever gets next to it. Returns whether it is busy
    /// with that, and the blow.
    pub(super) fn fends_off(
        &mut self,
        around: &Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) -> (bool, Option<Blow>) {
        let attack = self.kind.attack;
        if self.kind.wits.launches.is_none() || attack.hits.is_some() {
            return (false, None);
        }
        let away = (whom.position - self.position).length();
        match self.mood {
            Mood::WindingUp if self.since < attack.wind_up => {
                self.turn_to(whom.position);
                (true, None)
            }
            Mood::WindingUp => {
                events.push(self.did(Did::Swung));
                self.become_(Mood::Recovering);
                let lands = away <= attack.reach + LUNGES && self.sees(around, whom);
                (true, lands.then(|| self.blow(Harm::Blow, rng)))
            }
            Mood::Hunting | Mood::Searching | Mood::Stalking
                if away <= attack.reach && !whom.is_dead && self.sees(around, whom) =>
            {
                events.push(self.did(Did::WoundUp));
                self.become_(Mood::WindingUp);
                (true, None)
            }
            _ => (false, None),
        }
    }

    fn shoulder(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.kind.eyes - 0.1, 0.0)
    }

    /// Get away from somebody who is too near.
    fn backs_off(&mut self, around: &mut Around, whom: &Whom, events: &mut Events) -> bool {
        let is_towards =
            (self.goal - whom.position).length() < (self.position - whom.position).length();
        if self.since % 40 == 0 || is_towards {
            let away = self.position - whom.position;
            let away = Vec3::new(away.x, 0.0, away.z).normalized();
            let aside = Vec3::new(-away.z, 0.0, away.x);
            let ways = [away, away + aside, away - aside, aside, aside * -1.0];
            let mut places = BACK
                .into_iter()
                .flat_map(|far| ways.map(|way| way.normalized() * far));
            let free = places.find_map(|way| around.paths.stands(self.position + way, 1.5));
            match free {
                Some(place) => self.goal = place,
                None => return false,
            }
        }
        // Whoever cannot get any further away fights as others do.
        !self.go(around, self.kind.hunts, events)
    }

    /// How it has to leave so that it comes down there, if nothing is in the way.
    fn aims_launcher(&self, launches: &Launches, around: &Around, there: Vec3) -> Option<Vec3> {
        let from = self.shoulder();
        let away = there - from;
        let speed = f32::from(launches.round.speed);
        let ends = |velocity: Vec3| comes_down(around.level, from, velocity);
        if launches.is_flat {
            let velocity = lifted(away.normalized(), speed, away.length());
            // It may fly on behind them.
            let far = (ends(velocity) - from).length();
            return (far > away.length() - NEAR).then_some(velocity);
        }
        let flat = Vec3::new(away.x, 0.0, away.z);
        let (far, ahead) = (flat.length(), flat.normalized());
        STEEP.into_iter().find_map(|steep| {
            let falls = far * steep - away.y;
            if falls <= 0.1 {
                return None;
            }
            let along = (9.81 * far * far / (2.0 * falls)).sqrt();
            let velocity = ahead * along + Vec3::new(0.0, along * steep, 0.0);
            let is_there = (ends(velocity) - there).length() < NEAR;
            (velocity.length() <= speed && is_there).then_some(velocity)
        })
    }
}

wire!(struct Launches { round, carries, is_flat, from, to, wind_up, waits, backs_off });
