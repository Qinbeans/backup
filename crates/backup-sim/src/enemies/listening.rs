//! What somebody makes of what they hear: about where a noise came from, that somebody close by has their
//! hands full, and that one of their own has begun to shoot.

use super::behaviour::Around;
use super::tactics::Tactics;
use super::{Enemy, Mood, Role, Whom};
use crate::protocol::Events;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How many times as far off the place is if the shot was muffled.
const MUFFLED: f32 = 3.0;
/// Somebody who loads a gun or treats a wound is heard this much further off than somebody who walks.
const BUSY: f32 = 1.6;
/// The shots of a friend say less about where the one is whom they are for, as a part of how far away that is.
const THEIRS: f32 = 0.2;
/// Whoever goes there from the side keeps so far off, in metres.
const BESIDE: f32 = 9.0;
/// They go quietly from here on, in metres, if they only have heard somebody.
const QUIET: f32 = 13.0;

impl Tactics {
    /// How far off the place is where they believe a noise to come from, as a part of how far away it was.
    fn unsure(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Clumsy => 0.22,
            Self::Trained => 0.12,
            Self::Drilled => 0.08,
            Self::Expert => 0.05,
        }
    }

    /// How many of a hundred times they go to where a friend shoots.
    fn joins(self) -> u32 {
        match self {
            Self::None | Self::Clumsy => 0,
            Self::Trained => 25,
            Self::Drilled => 60,
            Self::Expert => 80,
        }
    }
}

impl Enemy {
    /// A place about so far from there, as a part of how far away it is.
    fn about(&self, around: &Around, at: Vec3, part: f32, rng: &mut Rng) -> Vec3 {
        let off = (at - self.position).length() * part;
        let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
        let about = at + Vec3::new(aside(), 0.0, aside());
        around.paths.stands(about, 4.0).unwrap_or(at)
    }

    /// Where it goes for somebody whom it has just heard and does not see. While that is not far from where
    /// it goes already, it does not change its mind.
    pub(super) fn by_ear(
        &self,
        around: &Around,
        whom: &Whom,
        events: &Events,
        rng: &mut Rng,
    ) -> Vec3 {
        let shot = self.hears_shot(whom, events);
        let is_muffled = shot.is_some_and(|(_, is_muffled)| is_muffled);
        let part = self.tactics().unsure() * if is_muffled { MUFFLED } else { 1.0 };
        let off = (whom.position - self.position).length() * part;
        let is_on_the_way = self.mood == Mood::Hunting && self.drill.by_ear;
        if is_on_the_way && (self.goal - whom.position).length() <= off * 1.5 {
            return self.goal;
        }
        self.about(around, whom.position, part, rng)
    }

    /// Whether it hears that somebody has their hands full, and knows what to do about that. Of those
    /// who have learnt less every other one does.
    pub(super) fn hears_busy(&self, whom: &Whom) -> bool {
        let away = (whom.position - self.position).length();
        let knows_how = match self.tactics() {
            Tactics::None | Tactics::Clumsy => false,
            Tactics::Trained => self.number % 2 == 0,
            Tactics::Drilled | Tactics::Expert => true,
        };
        knows_how && whom.is_busy && !whom.is_dead && away <= self.kind.hears * BUSY
    }

    /// Whether it goes quietly now, as it is near somebody whom it has only heard.
    pub(super) fn creeps(&self, sees: bool, whom: &Whom) -> bool {
        let away = (whom.position - self.position).length();
        !sees && self.drill.by_ear && away < QUIET && self.tactics() > Tactics::Clumsy
    }

    /// Where to go if one of its own has begun to shoot at somebody, and it has nobody itself. Whoever knows
    /// how goes there from the side.
    pub(super) fn joins(&self, around: &Around, rng: &mut Rng) -> Option<Vec3> {
        let share = self.tactics().joins();
        if share == 0 || self.is_flood {
            return None;
        }
        let mut others = around.friends.all.iter().flatten();
        let friend = others.find(|one| {
            let away = (one.position - self.position).length();
            let is_own = self.kind.faction.is_some() && one.kind.faction == self.kind.faction;
            one.number != self.number
                && !one.is_dead()
                && (one.since_shot, one.fired) == (0, 1)
                && (is_own || one.stalk.is_with(&self.stalk))
                && away <= f32::from(one.kind.attack.noise)
        })?;
        if rng.below(100) >= share {
            return None;
        }
        let at = friend.whom(around).position;
        let at = self.about(around, at, THEIRS, rng);
        if self.tactics() < Tactics::Drilled {
            return Some(at);
        }
        let way = at - friend.position;
        let way = Vec3::new(way.x, 0.0, way.z).normalized();
        let side = if self.number % 2 == 0 {
            BESIDE
        } else {
            -BESIDE
        };
        let beside = at + Vec3::new(-way.z, 0.0, way.x) * side;
        Some(around.paths.stands(beside, 4.0).unwrap_or(at))
    }

    /// Whether it goes there from now on.
    pub(super) fn is_called_by_shots(&mut self, around: &Around, rng: &mut Rng) -> bool {
        let Some(place) = self.joins(around, rng) else {
            return false;
        };
        self.goal = self.within_reach_of_home(place);
        self.become_(Mood::Hunting);
        true
    }

    /// The same for an elite who hunts by a plan: they learn of it.
    pub(super) fn hears_friends(&mut self, around: &Around, rng: &mut Rng) {
        let is_elite = (self.kind.stalks).is_some_and(|stalks| stalks.role == Role::Elite);
        let is_calm = matches!(self.mood, Mood::Standing | Mood::Roaming | Mood::Searching);
        if !is_elite || !is_calm || self.stalk.is_fresh(5) {
            return;
        }
        if let Some(at) = self.joins(around, rng) {
            self.stalk.wonder(at);
            self.goal = at;
            self.become_(Mood::Hunting);
        }
    }
}
