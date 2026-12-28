//! What was put down during a raid, as it is seen: where exactly each thing lies.

mod spots;

use std::collections::BTreeMap;

use anyhow::Result;
use backup_sim::level::Level;
use backup_sim::stash::Id;
use backup_sim::utils::vec3::Vec3;

use crate::loot::REACH;
use crate::render::floor::{Lies, Look};
pub use spots::{Giver, Spot};

/// How far beside a thing one can look to still look at it, in metres.
const BESIDE: f32 = 0.15;

/// Something that lies there.
struct Lying {
    id: Id,
    /// How many were put down before it.
    number: u64,
    look: Look,
    /// None if there was no room for it to be seen. It is there all the same.
    spot: Option<Spot>,
}

/// A place where things were put down.
struct Floor {
    at: Vec3,
    things: Vec<Lying>,
}

/// All places where there is something, by their numbers.
#[derive(Default)]
pub struct Floors {
    all: BTreeMap<u16, Floor>,
    /// Where exactly things lie goes by this.
    chance: u64,
    put_down: u64,
    /// How large things are that look like this.
    sizes: Vec<(Look, [f32; 3])>,
    has_changed: bool,
}

impl Floors {
    pub fn by_chance(chance: u64) -> Self {
        Self {
            chance,
            ..Self::default()
        }
    }

    /// Nothing is left at a place.
    pub fn clear(&mut self, number: u16) {
        let gone = self.all.remove(&number);
        self.has_changed |= gone.is_some_and(|floor| !floor.things.is_empty());
    }

    /// These are the things at a place now. What is new gets a spot in front of `giver`, and
    /// whatever was there before stays where it is.
    pub fn lay(
        &mut self,
        (number, at): (u16, Vec3),
        level: &Level,
        giver: Giver,
        things: Vec<(Id, Look)>,
    ) -> Result<()> {
        let floor = self.all.remove(&number);
        let mut lying = floor.map_or_else(Vec::new, |floor| floor.things);
        let before = lying.len();
        lying.retain(|thing| things.iter().any(|(id, _)| *id == thing.id));
        self.has_changed |= before != lying.len();
        for (id, look) in things {
            if let Some(thing) = lying.iter_mut().find(|thing| thing.id == id) {
                if thing.look != look {
                    thing.look = look;
                    self.has_changed = true;
                }
                continue;
            }
            let size = self.size(&look)?;
            let others = self.lying().chain(&lying).filter_map(|thing| thing.spot);
            let others: Vec<Spot> = others.collect();
            let count = self.put_down;
            self.put_down += 1;
            let seed = self.chance ^ count.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let spot = spots::find(level, giver, at, size, &others, seed);
            lying.push(Lying {
                id,
                number: count,
                look,
                spot,
            });
            self.has_changed = true;
        }
        let things = lying;
        self.all.insert(number, Floor { at, things });
        Ok(())
    }

    fn size(&mut self, look: &Look) -> Result<[f32; 3]> {
        if let Some((_, size)) = self.sizes.iter().find(|(known, _)| known == look) {
            return Ok(*size);
        }
        let size = look.size()?;
        self.sizes.push((look.clone(), size));
        Ok(size)
    }

    fn lying(&self) -> impl Iterator<Item = &Lying> {
        self.all.values().flat_map(|floor| &floor.things)
    }

    /// Everything that is to be seen, if that has changed since this was last asked.
    pub fn changed(&mut self) -> Option<Vec<Lies>> {
        let has_changed = std::mem::take(&mut self.has_changed);
        has_changed.then(|| {
            let seen = self.lying().filter_map(|thing| {
                let Spot { at, turn, .. } = thing.spot?;
                Some(Lies {
                    number: thing.number,
                    look: thing.look.clone(),
                    at,
                    turn,
                    reach: thing.spot?.reach(),
                })
            });
            seen.collect()
        })
    }

    /// The place that somebody could get at, how far away it is, and whether they look at
    /// something there. `ahead` is where they look from `eye`, one long.
    pub fn near(&self, feet: Vec3, eye: Vec3, ahead: Vec3) -> Option<(u16, f32, bool)> {
        let mut nearest: Option<(u16, f32, bool)> = None;
        for (&number, floor) in &self.all {
            let mut best = ((floor.at - feet).length(), false);
            for spot in floor.things.iter().filter_map(|thing| thing.spot) {
                let away = (spot.at - feet).length();
                let to = spot.at - eye;
                let along = to.dot(ahead);
                let beside = (to - ahead * along).length();
                let looks = along > 0.0 && beside < spot.reach() + BESIDE && away < REACH;
                if (!looks, away) < (!best.1, best.0) {
                    best = (away, looks);
                }
            }
            let (away, looks) = best;
            let is_first = nearest.is_none_or(|(_, least, seen)| (!looks, away) < (!seen, least));
            if away < REACH && is_first {
                nearest = Some((number, away, looks));
            }
        }
        nearest
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Block;
    use backup_sim::utils::angle::Turn;

    use super::*;
    use crate::content::placeholders;

    const HERE: Vec3 = Vec3::new(6.0, 0.5, 6.0);
    const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

    #[test]
    fn whoever_looks_at_something_gets_at_that() {
        let mut level = Level::filled([80, 6, 24], Block::Air);
        level.fill([0, 0, 0], [80, 1, 24], Block::Floor);
        let mut floors = Floors::by_chance(3);
        let facing = Turn::from_degrees(90.0);
        let giver = Giver { feet: HERE, facing };
        let gun = placeholders::new_gun("weapons/g9").unwrap();
        let things = vec![(Id::default(), Look::Thing(gun, true))];
        floors.lay((0, HERE), &level, giver, things).unwrap();
        let spot = floors.changed().unwrap()[0].at;
        let eye = HERE + UP * 1.6;
        let at_it = (spot - eye).normalized();
        let looks = |ahead| floors.near(HERE, eye, ahead).unwrap().2;
        assert!(looks(at_it));
        assert!(!looks(at_it * -1.0) && !looks(UP));
        let far = HERE + Vec3::new(5.0, 0.0, 0.0);
        assert_eq!(floors.near(far, eye, at_it), None, "too far away");
        floors.clear(0);
        assert_eq!(floors.changed(), Some(Vec::new()));
        assert_eq!(floors.near(HERE, HERE + UP, UP * -1.0), None);
    }
}
