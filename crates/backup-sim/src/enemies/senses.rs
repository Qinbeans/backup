//! What an enemy sees and hears.

use super::behaviour::{Around, REMEMBERS};
use super::foes::KEEPS;
use super::{Enemy, Foe, Mood, Whom};
use crate::level::Level;
use crate::player::EYE_HEIGHT;
use crate::protocol::{Did, Event, Events, Harm, Pace};
use crate::utils::vec3::Vec3;

/// The cosine of how far to the side it sees: 70 degrees.
const WIDE: f32 = 0.34;
/// Nobody gets this close unnoticed, in metres.
const FELT: f32 = 1.2;

/// How much further off somebody is heard who runs, or lands, and who sneaks.
const RUNNING: f32 = 1.7;
const SNEAKING: f32 = 0.35;
/// The same for whoever grunts at that step.
const LIMPING: f32 = 1.5;

impl Enemy {
    pub(super) fn eye(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.kind.eyes * self.height(), 0.0)
    }

    /// The direction it faces.
    pub fn ahead(&self) -> Vec3 {
        let (sin, cos) = self.facing.sin_cos();
        Vec3::new(sin, 0.0, -cos)
    }

    /// Whether somebody is in front of it, as it is turned now.
    pub(super) fn is_facing(&self, at: Vec3) -> bool {
        let mut away = at - self.position;
        away.y = 0.0;
        away.normalized().dot(self.ahead()) > WIDE
    }

    pub(super) fn sees(&self, around: &Around, whom: &Whom) -> bool {
        let away = (whom.position - self.position).length();
        let bright = self.kind.sees * whom.shows * whom.seen;
        !whom.is_dead
            && away <= bright
            && (away < FELT || self.is_facing(whom.position))
            // Looking for a lamp takes longer than all of that.
            && (self.kind.sees_in_dark
                || away <= bright * around.night.sees()
                || around.night.shows(around.level, whom))
            && around.level.is_seen_by_enemies(self.eye(), whom.eye)
    }

    /// How far off somebody is whose shot in this step it hears, and whether it is hard to say from
    /// where that came.
    pub(super) fn hears_shot(&self, whom: &Whom, events: &Events) -> Option<(f32, bool)> {
        let stalks = self.kind.stalks.map(|stalks| stalks.hears_shots);
        let more = stalks.or(self.kind.flees.map(|flees| flees.hears_shots));
        let more = more.unwrap_or(100);
        let away = (whom.position - self.position).length();
        let is_heard = |noise: u8| away <= f32::from(noise) * f32::from(more) / 100.0;
        let mut fired = whom.fired;
        if let Foe::Player(who) = whom.foe {
            fired = events.of(who).find_map(|event| match event {
                Event::Fired { noise, muffled, .. } => Some((*noise, *muffled)),
                _ => None,
            });
        }
        fired
            .filter(|(noise, _)| is_heard(*noise))
            .map(|(_, is_muffled)| (away, is_muffled))
    }

    /// Whether something that glows on this line is as near as this to it, in metres, and in sight. It is
    /// so bright that it need not look that way.
    pub(crate) fn is_near_line(&self, level: &Level, [from, to]: [Vec3; 2], near: f32) -> bool {
        let (eye, way) = (self.eye(), to - from);
        let long = way.dot(way).max(f32::EPSILON);
        let part = ((eye - from).dot(way) / long).clamp(0.0, 1.0);
        let at = from + way * part;
        !self.is_dead() && (at - eye).length() <= near && level.is_seen(eye, at)
    }

    /// It has seen a tracer of this player's, and that it came from there. Whoever is busy with somebody
    /// else keeps to them.
    pub(crate) fn learns_from_line(&mut self, by: u8, from: Vec3, events: &mut Events) {
        let feet = from - Vec3::new(0.0, EYE_HEIGHT, 0.0);
        let is_idle = matches!(self.mood, Mood::Standing | Mood::Roaming);
        if self.foe != Foe::Player(by) {
            if !is_idle || self.knows > 0 || self.stalk.is_fresh(KEEPS) {
                return;
            }
            self.foe = Foe::Player(by);
            self.stalk.forget();
        }
        if self.kind.stalks.is_some() {
            self.stalk.sees_line(feet);
        } else if self.kind.flees.is_none() {
            self.knows = REMEMBERS;
            if is_idle {
                self.goal = feet;
                let (who, at, did) = (self.number, self.position, Did::Noticed);
                events.push(Event::Enemy { who, at, did });
                self.become_(Mood::Startled);
            }
        }
    }

    /// Whether it hears any of what somebody did in this step.
    pub(super) fn hears(&self, whom: &Whom, events: &Events) -> bool {
        let away = (whom.position - self.position).length();
        let Foe::Player(who) = whom.foe else {
            let further = match whom.velocity.length() {
                speed if speed < 0.3 => 0.0,
                speed if speed > 2.5 => RUNNING,
                _ => 1.0,
            };
            return self.hears_shot(whom, events).is_some() || away <= self.kind.hears * further;
        };
        events.of(who).any(|event| match event {
            Event::Fired { noise, .. } => away <= f32::from(*noise),
            Event::Footstep { pace, .. } => {
                let further = match pace {
                    Pace::Sneaks => SNEAKING,
                    Pace::Walks => 1.0,
                    Pace::Runs => RUNNING,
                };
                let grunts = if whom.grunts { LIMPING } else { 1.0 };
                away <= self.kind.hears * further * grunts
            }
            Event::Landed { .. } => away <= self.kind.hears * RUNNING,
            Event::Bumped { .. } => away <= self.kind.hears,
            Event::Swung => away <= self.kind.hears * SNEAKING,
            Event::Knocked { .. }
            | Event::Wounded {
                how: Harm::Blow, ..
            } => away <= self.kind.hears * RUNNING,
            _ => false,
        })
    }
}
