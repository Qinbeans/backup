//! Running somebody down: whoever does it braces first, then goes nearly straight on, and if a
//! wall is what ends it, stands there dazed. Whoever is hit is as after a blast.

use super::behaviour::{Around, Blow};
use super::{Enemy, Mood, Whom};
use crate::STEP;
use crate::health::Region;
use crate::protocol::{Did, Event, Events, Harm};
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// How near and how far away somebody is whom it does this to, in metres.
    pub from: f32,
    pub to: f32,
    /// In metres a second, and metres from one footstep to the next.
    pub speed: f32,
    pub stride: f32,
    /// How long it braces, which is the time to get ready, and how long it runs at most.
    pub wind_up: u16,
    pub lasts: u16,
    /// How far it can turn in a step meanwhile.
    pub turns: u16,
    pub damage: u16,
    /// How long it is dazed by a wall, and how long until it does this again.
    pub dazed: u16,
    pub every: u16,
}

/// What it gets on by at least, of what it wanted, if nothing stops it. Along a wall it is less.
const STOPPED: f32 = 0.6;
/// Whoever is as near as this beside its own width is run down, in metres.
const TOUCHES: f32 = 0.75;

impl Enemy {
    /// Whether to begin with it now.
    pub(super) fn charges(&self, around: &Around, whom: &Whom) -> bool {
        self.kind.attack.charge.is_some_and(|charge| {
            let away = (whom.position - self.position).length();
            self.rests == 0
                && self.is_at_home(whom.position)
                && (charge.from..=charge.to).contains(&away)
                && self.is_facing(whom.position)
                && around
                    .paths
                    .is_clear(around.level, self.position, whom.position)
        })
    }

    /// One step of running.
    pub(super) fn charge(
        &mut self,
        charge: &Charge,
        around: &mut Around,
        whom: &Whom,
        events: &mut Events,
    ) -> Option<Blow> {
        // Whoever is behind it already is safe.
        if self.ahead().dot(whom.position - self.position) > 0.0 {
            self.turn_by(whom.position, charge.turns);
        }
        let step = charge.speed * STEP;
        let before = self.position;
        self.walk(around, self.ahead() * step, charge.stride, events);
        if self.is_dead() {
            return None;
        }
        let gone = self.ahead().dot(self.position - before);
        let away = whom.position - self.position;
        let is_met = Vec3::new(away.x, 0.0, away.z).length() < self.kind.body.half_width + TOUCHES
            && away.y.abs() < self.kind.body.height;
        if is_met && !whom.is_dead && self.sees(around, whom) {
            events.push(self.did(Did::Rammed));
            self.become_(Mood::Recovering);
            return Some(Blow {
                region: Region::Torso,
                chance: 0,
                damage: charge.damage,
                penetration: self.kind.attack.penetration,
                how: Harm::Blow,
            });
        }
        if gone < step * STOPPED {
            events.push(self.did(Did::Crashed));
            self.become_(Mood::Dazed);
        } else if self.since >= charge.lasts {
            self.become_(Mood::Recovering);
        }
        None
    }

    /// What it does, where it is now.
    pub(super) fn did(&self, did: Did) -> Event {
        Event::Enemy {
            who: self.number,
            at: self.position,
            did,
        }
    }
}

wire!(struct Charge { from, to, speed, stride, wind_up, lasts, turns, damage, dazed, every });
