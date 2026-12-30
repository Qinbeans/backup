//! Ramming a drill into the ground, and what it runs on: air from a tank that can break. Whoever does it puts
//! aside what it hides behind, for as long as the warning, the shock and getting the drill out again take.

use super::behaviour::{Around, Blow};
use super::hit_boxes::Serves;
use super::{Enemy, HitBox, Mood, Whom};
use crate::STEP;
use crate::health::{Region, Side, Wound};
use crate::level::collision::Body;
use crate::level::{BLOCK_SIZE, Level};
use crate::protocol::{Did, Events, Harm};
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quake {
    /// How near somebody is for it to begin, and how far the shock runs, in metres.
    pub within: f32,
    pub reach: f32,
    /// How far to each side it spreads, as a cosine.
    pub wide: f32,
    /// How fast it runs, in metres a second.
    pub speed: f32,
    /// The warning, and how long it stands there from the shock on.
    pub wind_up: u16,
    pub lasts: u16,
    /// How long until it does this again.
    pub every: u16,
    pub damage: u16,
}

/// It turns after somebody for this part of the warning, in percent. Then one can get out of the way.
const FOLLOWS: u16 = 45;
/// Whoever is further round than this, as a cosine, is beside it.
const BESIDE: f32 = 0.5;
/// Whoever is as near as this cannot be beside it, in metres.
const UPON: f32 = 0.8;
/// The shock is what a small thing would meet that goes along the ground, so far at a time, in metres.
const FRONT: Body = Body {
    half_width: 0.1,
    height: 0.3,
};
const PART: f32 = 0.25;
/// Whoever has their feet further over the ground than this does not feel it, in metres.
const OFF: f32 = 0.2;
/// Without air it takes so much longer to strike and to turn, in percent.
const TIRED: u32 = 140;

/// Whether what runs along the ground gets from one place to another: over earth and rock as steep as one can walk
/// on, but neither up on anything that stands there nor down from a ledge.
fn runs_along(level: &Level, from: Vec3, to: Vec3) -> bool {
    let way = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let parts = (way.length() / PART).ceil().max(1.0);
    let mut at = from;
    for _ in 0..parts as u32 {
        let mut next = at + way * (1.0 / parts);
        if FRONT.is_stuck(level, next) {
            next.y = ((at.y / BLOCK_SIZE).floor() + 1.0) * BLOCK_SIZE;
            let under = next - Vec3::new(0.0, BLOCK_SIZE / 2.0, 0.0);
            if FRONT.is_stuck(level, next) || !level.block_at(under).is_sloped() {
                return false;
            }
        }
        let Some(ground) = FRONT.ground(level, next) else {
            return false;
        };
        at = ground;
    }
    (to.y - at.y).abs() <= OFF
}

impl Enemy {
    /// Whether it still has the air that its drill needs, if it ever had any.
    pub fn has_air(&self) -> bool {
        self.air > 0
    }

    /// Whether its tank is broken.
    pub fn leaks(&self) -> bool {
        self.kind.air > 0 && self.air == 0
    }

    pub(crate) fn break_tank(&mut self) {
        self.air = 0;
    }

    /// Whether it holds before it what it hides behind.
    pub fn is_covered(&self) -> bool {
        !matches!(
            self.mood,
            Mood::Bracing
                | Mood::Quaking
                | Mood::Rearing
                | Mood::Stamping
                | Mood::Recovering
                | Mood::Dazed
        )
    }

    /// How long something about its blows takes it now.
    pub(super) fn tired(&self, steps: u16) -> u16 {
        match self.leaks() {
            true => (u32::from(steps) * TIRED / 100) as u16,
            false => steps,
        }
    }

    /// How far it can turn in one step now.
    pub(super) fn turns(&self) -> u16 {
        match self.leaks() {
            true => (u32::from(self.kind.turns) * 100 / TIRED) as u16,
            false => self.kind.turns,
        }
    }

    /// A part of it is hit, by a shot or by something blunt that pierces nothing.
    pub(crate) fn is_hurt(
        &mut self,
        part: &HitBox,
        side: Side,
        damage: u16,
        penetration: Option<u8>,
        events: &mut Events,
    ) -> Wound {
        let wound = match penetration {
            Some(penetration) => part.hurt(&mut self.health, side, damage, penetration),
            None => part.club(&mut self.health, side, damage),
        };
        if part.serves == Serves::Tank && self.has_air() && !self.is_dead() {
            self.air = self.air.saturating_sub(wound.damage);
            if self.leaks() && !self.health.is_dead() {
                events.push(self.did(Did::Leaked));
                self.become_(Mood::Recovering);
            }
        }
        wound
    }

    /// Whether to begin with it now.
    pub(super) fn quakes(&self, around: &Around, whom: &Whom) -> bool {
        self.kind.attack.quake.is_some_and(|quake| {
            self.rests == 0
                && self.has_air()
                && (whom.position - self.position).length() <= quake.within
                && self.is_facing(whom.position)
                && runs_along(around.level, self.position, whom.position)
        })
    }

    /// Whether to stamp now. It feels somebody beside or behind it, and does not need air for that.
    pub(super) fn stamps(&self, around: &Around, whom: &Whom) -> bool {
        self.kind.attack.stamp.is_some_and(|stamp| {
            let away = whom.position - self.position;
            let flat = Vec3::new(away.x, 0.0, away.z);
            self.rests == 0
                && !whom.is_dead
                && flat.length() <= stamp.within
                && flat.normalized().dot(self.ahead()) < BESIDE
                && runs_along(around.level, self.position, whom.position)
        })
    }

    /// One step of the warning, or of the shock and what comes after it.
    pub(super) fn quake(
        &mut self,
        quake: &Quake,
        around: &mut Around,
        whom: &Whom,
        events: &mut Events,
    ) {
        if matches!(self.mood, Mood::Bracing | Mood::Rearing) {
            if self.since * 100 <= quake.wind_up * FOLLOWS {
                self.turn_to(whom.position);
            }
            if self.since >= quake.wind_up {
                let (did, mood) = match self.mood {
                    Mood::Rearing => (Did::Stamped, Mood::Stamping),
                    _ => (Did::Quaked, Mood::Quaking),
                };
                events.push(self.did(did));
                self.rests = quake.every;
                self.become_(mood);
            }
            return;
        }
        let front = f32::from(self.since) * quake.speed * STEP;
        let before = front - quake.speed * STEP;
        if before <= quake.reach {
            self.shakes_all(quake, [before, front.min(quake.reach)], around);
        }
        if self.since >= quake.lasts {
            self.become_(Mood::Hunting);
        }
    }

    /// Hit everybody whom the shock gets to between these two distances. Whoever runs into it is met only once.
    fn shakes_all(&self, quake: &Quake, [before, front]: [f32; 2], around: &mut Around) {
        let level = around.level;
        // Those who go with it know when to lift their feet.
        let is_own = |other: &Self| other.stalk.is_with(&self.stalk);
        let is_met = |at: Vec3, velocity: Vec3| {
            let flat = |at: Vec3| {
                let away = at - self.position;
                Vec3::new(away.x, 0.0, away.z)
            };
            let away = flat(at);
            let far = away.length();
            let was = flat(at - velocity * STEP).length();
            far <= front
                && (was > before || self.since <= 1)
                && (far < UPON || away.normalized().dot(self.ahead()) >= quake.wide)
                && runs_along(level, self.position, at)
        };
        for one in around.players.iter().flatten() {
            if !one.is_dead && is_met(one.position, one.velocity) {
                let blow = Blow {
                    region: Region::Legs,
                    // The nearer leg, or either from right ahead.
                    chance: u32::from(self.since) * 37 % 100,
                    damage: quake.damage,
                    penetration: self.kind.attack.penetration,
                    how: Harm::Quake,
                };
                around.friends.burnt.push((one.foe, blow));
            }
        }
        for (who, other) in around.friends.all.iter().enumerate() {
            let other = other
                .as_ref()
                .filter(|other| !other.is_dead() && !is_own(other));
            let Some(other) = other else { continue };
            if is_met(other.position, other.velocity) {
                let struck = self.shakes_legs(who, other, quake.damage);
                around.friends.struck.push(struck);
            }
        }
    }
}

wire!(struct Quake { within, reach, wide, speed, wind_up, lasts, every, damage });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Block;

    fn floor() -> Level {
        let mut level = Level::filled([40, 12, 40], Block::Air);
        level.fill([0, 0, 0], [40, 2, 40], Block::Rock);
        level
    }

    fn gets_to(level: &Level, x: f32, y: f32) -> bool {
        runs_along(level, Vec3::new(3.0, 1.0, 10.0), Vec3::new(x, y, 10.0))
    }

    #[test]
    fn it_runs_over_the_ground_and_not_to_whoever_is_off_it() {
        let level = floor();
        assert!(gets_to(&level, 9.0, 1.0));
        assert!(!gets_to(&level, 9.0, 1.4), "they jumped");
    }

    #[test]
    fn it_goes_up_a_slope_but_not_up_on_a_crate_or_past_a_wall() {
        let mut level = floor();
        level.fill([12, 2, 0], [40, 3, 40], Block::Rock);
        level.fill([15, 3, 0], [40, 4, 40], Block::Rock);
        assert!(gets_to(&level, 9.0, 2.0));
        for (high, from, block) in [(3, 16, Block::Crate), (4, 12, Block::Concrete)] {
            let mut level = floor();
            level.fill([from, 2, 0], [20, high, 40], block);
            let on_it = 1.0 + (high - 2) as f32 * BLOCK_SIZE;
            assert!(!gets_to(&level, 9.0, on_it), "{block:?}");
            assert!(!gets_to(&level, 12.0, 1.0), "behind {block:?}");
        }
    }

    #[test]
    fn it_does_not_go_down_from_a_ledge() {
        let mut level = floor();
        level.fill([0, 2, 0], [12, 4, 40], Block::Rock);
        let from = Vec3::new(3.0, 2.0, 10.0);
        assert!(!runs_along(&level, from, Vec3::new(9.0, 1.0, 10.0)));
    }
}
