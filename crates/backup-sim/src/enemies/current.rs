//! Current sent through a floor: all metal and all that is wet is live for a moment, wherever it is. Whoever stands
//! on something dry, or is in the air, does not feel it. It comes out of coils, and is over once those are broken.

use super::behaviour::{Around, Blow};
use super::hit_boxes::Serves;
use super::{Enemy, HitBox, Mood};
use crate::health::{Region, Side, Wound};
use crate::level::{Level, Surface};
use crate::protocol::{Did, Events, Harm};
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Current {
    /// How far away the floor is live, in metres.
    pub reach: f32,
    /// The warning, how long it lasts, and how long until it does this again.
    pub wind_up: u16,
    pub lasts: u16,
    pub every: u16,
    /// Whoever stands on it is hurt every so many steps, by so much each time.
    pub beats: u16,
    pub damage: u16,
}

/// So far below somebody's feet it is looked at what they stand on, in metres.
const UNDER: f32 = 0.12;

/// With its coils broken it takes so much longer to strike and to turn, in percent.
const TIRED: u32 = 140;

/// Whether what somebody stands on whose feet are here carries current.
pub fn is_live(level: &Level, feet: Vec3) -> bool {
    let under = level.surface(feet - Vec3::new(0.0, UNDER, 0.0));
    matches!(
        under,
        Surface::Metal | Surface::Grating | Surface::Wet | Surface::Water
    )
}

impl Enemy {
    /// Whether it still has the coils that its current comes from, if it ever had any.
    pub fn has_air(&self) -> bool {
        self.air > 0
    }

    /// Whether those are broken.
    pub fn leaks(&self) -> bool {
        self.kind.air > 0 && self.air == 0
    }

    pub(crate) fn break_coils(&mut self) {
        self.air = 0;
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
        if part.serves == Serves::Coils && self.has_air() && !self.is_dead() {
            self.air = self.air.saturating_sub(wound.damage);
            if self.leaks() && !self.health.is_dead() {
                events.push(self.did(Did::Leaked));
                self.become_(Mood::Recovering);
            }
        }
        wound
    }

    /// Whether to begin with it now: somebody stands on such a floor, whether it sees them or not.
    pub(super) fn sends_current(&self, around: &Around) -> bool {
        self.kind.attack.current.is_some_and(|current| {
            let mut all = around.players.iter().flatten();
            self.rests == 0
                && self.has_air()
                && self.knows > 0
                && all.any(|one| {
                    !one.is_dead
                        && (one.position - self.position).length() <= current.reach
                        && is_live(around.level, one.position)
                })
        })
    }

    /// One step of the warning, or of the floor being live.
    pub(super) fn send_current(
        &mut self,
        current: &Current,
        around: &mut Around,
        events: &mut Events,
    ) {
        if self.mood == Mood::Bracing {
            if self.since >= current.wind_up {
                events.push(self.did(Did::Quaked));
                self.rests = current.every;
                self.become_(Mood::Quaking);
            }
            return;
        }
        if self.since % current.beats.max(1) == 1 {
            self.shocks_all(current, around);
        }
        if self.since >= current.lasts {
            self.become_(Mood::Hunting);
        }
    }

    fn shocks_all(&self, current: &Current, around: &mut Around) {
        let level = around.level;
        let is_met =
            |at: Vec3| (at - self.position).length() <= current.reach && is_live(level, at);
        for one in around.players.iter().flatten() {
            if !one.is_dead && is_met(one.position) {
                let blow = Blow {
                    region: Region::Legs,
                    // One leg after the other.
                    chance: u32::from(self.since / current.beats.max(1)) * 50 % 100,
                    damage: current.damage,
                    penetration: self.kind.attack.penetration,
                    how: Harm::Quake,
                };
                around.friends.burnt.push((one.foe, blow));
            }
        }
        // Those who go with it wear rubber boots.
        for (who, other) in around.friends.all.iter().enumerate() {
            let is_other = |other: &&Self| {
                !other.is_dead()
                    && who != usize::from(self.number)
                    && !other.stalk.is_with(&self.stalk)
            };
            let Some(other) = other.as_ref().filter(is_other) else {
                continue;
            };
            if is_met(other.position) {
                let struck = self.shakes_legs(who, other, current.damage);
                around.friends.struck.push(struck);
            }
        }
    }
}

wire!(struct Current { reach, wind_up, lasts, every, beats, damage });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{BLOCK_SIZE, Block};

    #[test]
    fn metal_and_wet_floors_are_live_and_dry_ones_are_not() {
        for (block, live) in [
            (Block::Grating, true),
            (Block::Rust, true),
            (Block::WetFloor, true),
            (Block::Tile, false),
            (Block::Concrete, false),
            (Block::Crate, false),
        ] {
            let mut level = Level::filled([8, 8, 8], Block::Air);
            level.fill([0, 0, 0], [8, 2, 8], block);
            let feet = Vec3::new(2.0, 2.0 * BLOCK_SIZE, 2.0);
            assert_eq!(is_live(&level, feet), live, "{block:?}");
            let jumps = feet + Vec3::new(0.0, 0.3, 0.0);
            assert!(!is_live(&level, jumps), "{block:?}");
        }
    }
}
