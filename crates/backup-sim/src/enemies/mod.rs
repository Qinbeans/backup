//! Whoever is in a raid beside the players: what they notice, and what they do about it.

mod behaviour;
mod hit_boxes;
mod kind;
mod senses;

pub use behaviour::Mood;
pub(crate) use behaviour::{Around, Blow};
pub use hit_boxes::{HitBox, HitBoxes};
pub use kind::{Attack, Kind};

use crate::health::{Health, Wound};
use crate::level::{Level, Paths};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// As much damage in one step makes one stagger, whatever they were about to do.
const STAGGERS: u16 = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enemy {
    kind: Kind,
    /// Its place among the others.
    number: u8,
    /// It always knows where to go.
    is_flood: bool,
    /// Between the feet, in metres.
    pub position: Vec3,
    pub facing: Turn,
    /// Footsteps it has made in all, and how much of the next.
    pub steps: f32,
    pub health: Health,
    pub mood: Mood,
    /// Steps since it came into this mood.
    pub since: u16,
    /// Where it wants to be, and where it walks straight to on the way there.
    goal: Vec3,
    next: Vec3,
    /// Steps for which it still knows where somebody is who can no longer be seen.
    knows: u16,
    /// Steps for which it stands still after a hit.
    flinching: u16,
    /// How many of its shots it has fired, of those that belong together, and the steps since
    /// the last one.
    pub(crate) fired: u8,
    pub since_shot: u16,
}

impl Enemy {
    pub fn new(kind: Kind, position: Vec3, facing: Turn) -> Self {
        Self {
            kind,
            number: 0,
            is_flood: false,
            position,
            facing,
            steps: 0.0,
            health: kind.health,
            mood: Mood::Standing,
            since: 0,
            goal: position,
            next: position,
            knows: 0,
            flinching: 0,
            fired: 0,
            since_shot: u16::MAX,
        }
    }

    /// The same, as one of several.
    pub(crate) fn numbered(self, number: u8) -> Self {
        Self { number, ..self }
    }

    /// The same, but it comes straight for the player, wherever they are.
    pub(crate) fn of_flood(self) -> Self {
        let mood = Mood::Hunting;
        Self {
            is_flood: true,
            mood,
            ..self
        }
    }

    /// Somewhere out of sight from `seen_from`, where a player stands, or else as far
    /// away as it can be.
    pub fn somewhere(
        kind: Kind,
        level: &Level,
        paths: &Paths,
        seen_from: Vec3,
        seed: u64,
    ) -> Option<Self> {
        let eye = |at: Vec3| at + Vec3::new(0.0, kind.eyes, 0.0);
        let far = |at: &Vec3| (*at - seen_from).length();
        let hidden: Vec<Vec3> = paths
            .places()
            .filter(|at| far(at) > 5.0 && !level.is_open(eye(seen_from), eye(*at)))
            .collect();
        let mut rng = Rng::new(seed ^ 0x57_4f52_4b45);
        let place = match hidden.len() {
            0 => paths.places().max_by(|a, b| far(a).total_cmp(&far(b)))?,
            count => hidden[rng.below(count as u32) as usize],
        };
        let facing = Turn(rng.below(1 << 16) as u16);
        Some(Self::new(kind, place, facing))
    }

    pub fn kind(&self) -> &Kind {
        &self.kind
    }

    pub fn is_dead(&self) -> bool {
        self.mood == Mood::Dead
    }

    /// The middle of its body.
    pub fn middle(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.kind.body.height * 0.6, 0.0)
    }

    pub fn is_flinching(&self) -> bool {
        self.flinching > 0
    }

    /// How far away what flies along `direction` hits it, and where. The dead are in nobody's
    /// way.
    pub(crate) fn first_hit(
        &self,
        from: Vec3,
        direction: Vec3,
    ) -> Option<(f32, crate::health::Limb)> {
        if self.is_dead() {
            return None;
        }
        self.kind
            .boxes
            .first_hit(self.position, self.facing, from, direction)
    }

    /// Step out of another one.
    pub(crate) fn keep_apart(&mut self, level: &Level, other: &Self) {
        let mut away = self.position - other.position;
        away.y = 0.0;
        let apart = self.kind.body.half_width + other.kind.body.half_width;
        let inside = apart - away.length();
        if inside <= 0.0 || self.is_dead() || other.is_dead() {
            return;
        }
        // Slowly, as they push and do not jump.
        let out = away.normalized() * inside.min(0.03);
        for axis in [0, 2] {
            let body = self.kind.body;
            (self.position, _) = body.slide(level, self.position, axis, out[axis]);
        }
    }

    /// Take in the wounds of one step.
    pub(crate) fn feel(&mut self, wounds: &[Wound]) {
        let damage: u16 = wounds.iter().map(|wound| wound.damage).sum();
        if self.is_dead() || wounds.is_empty() {
            return;
        }
        self.knows = behaviour::REMEMBERS;
        if self.health.is_dead() {
            self.become_(Mood::Dead);
        } else if damage >= STAGGERS {
            self.become_(Mood::Recovering);
        } else {
            self.flinching = 8;
        }
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self {
            kind: _,
            number: _,
            is_flood: _,
            position,
            facing,
            steps,
            health,
            mood,
            since,
            goal,
            next,
            knows,
            flinching,
            fired,
            since_shot,
        } = self;
        let floats = [position, goal, next].into_iter();
        let floats = floats.flat_map(|v| [v.x, v.y, v.z]).chain([*steps]);
        let small = [facing.0, *mood as u16, *since, *knows, *flinching];
        let small = small.into_iter().chain([u16::from(*fired), *since_shot]);
        floats
            .map(f32::to_bits)
            .chain(small.map(u32::from))
            .chain(health.numbers())
    }
}
