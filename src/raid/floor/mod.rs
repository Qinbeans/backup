//! What was put down during a raid: where it lies, and for how long.

mod spots;

use std::collections::BTreeMap;

use anyhow::Result;
use backup_sim::STEP_RATE;
use backup_sim::level::Level;
use backup_sim::stash::Id;
use backup_sim::utils::vec3::Vec3;

use crate::render::floor::{Lies, Look};
pub use spots::{Giver, Spot};

/// Metres within which one gets at what was put down.
pub const REACH: f32 = 2.0;
/// Metres from the player within which what they put down stays there.
pub const STAYS_WITHIN: f32 = 15.0;
/// Steps for which they can be further away before it is gone for good: three minutes.
pub const GONE_AFTER: u64 = 3 * 60 * STEP_RATE as u64;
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
    /// Whether anything is there. Without, it can be used for another place.
    is_empty: bool,
    /// The step since which the player has been too far away.
    left: Option<u64>,
    things: Vec<Lying>,
}

/// All places where things were put down, by their numbers.
#[derive(Default)]
pub struct Floors {
    all: Vec<Floor>,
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

    /// The nearest place with things within reach of somebody's feet, or else a new one there.
    pub fn at(&mut self, feet: Vec3) -> usize {
        let away = |floor: &Floor| (floor.at - feet).length();
        let filled = self.all.iter().enumerate();
        let filled = filled.filter(|(_, floor)| !floor.is_empty && away(floor) < REACH);
        let nearest = filled.min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)));
        if let Some((number, _)) = nearest {
            return number;
        }
        let new = Floor {
            at: feet,
            is_empty: true,
            left: None,
            things: Vec::new(),
        };
        match self.all.iter().position(|floor| floor.is_empty) {
            Some(number) => {
                self.all[number] = new;
                number
            }
            None => {
                self.all.push(new);
                self.all.len() - 1
            }
        }
    }

    /// The things of one have other numbers now. Whatever has none is gone.
    pub fn renumber(&mut self, floor: usize, now: &BTreeMap<Id, Id>, is_empty: bool) {
        let Some(floor) = self.all.get_mut(floor) else {
            return;
        };
        floor.is_empty = is_empty;
        let before = floor.things.len();
        floor.things.retain_mut(|thing| {
            let id = now.get(&thing.id);
            thing.id = id.copied().unwrap_or(thing.id);
            id.is_some()
        });
        self.has_changed |= before != floor.things.len();
    }

    /// These are the things there now. What is new gets a spot in front of `giver`, and whatever
    /// was there before stays where it is.
    pub fn lay(
        &mut self,
        floor: usize,
        level: &Level,
        giver: Giver,
        things: Vec<(Id, Look)>,
    ) -> Result<()> {
        let Some(place) = self.all.get(floor) else {
            return Ok(());
        };
        let at = place.at;
        let still = |thing: &Lying| things.iter().any(|(id, _)| *id == thing.id);
        let before = place.things.len();
        self.all[floor].things.retain(still);
        self.has_changed |= before != self.all[floor].things.len();
        for (id, look) in things {
            let mut there = self.all[floor].things.iter_mut();
            if let Some(thing) = there.find(|thing| thing.id == id) {
                if thing.look != look {
                    thing.look = look;
                    self.has_changed = true;
                }
                continue;
            }
            let size = self.size(&look)?;
            let others: Vec<Spot> = self.lying().filter_map(|thing| thing.spot).collect();
            let number = self.put_down;
            self.put_down += 1;
            let seed = self.chance ^ number.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let spot = spots::find(level, giver, at, size, &others, seed);
            self.all[floor].things.push(Lying {
                id,
                number,
                look,
                spot,
            });
            self.has_changed = true;
        }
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
        self.all.iter().flat_map(|floor| &floor.things)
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
    pub fn near(&self, feet: Vec3, eye: Vec3, ahead: Vec3) -> Option<(usize, f32, bool)> {
        let mut nearest: Option<(usize, f32, bool)> = None;
        for (number, floor) in self.all.iter().enumerate().filter(|(_, one)| !one.is_empty) {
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

    /// Count how long the player, whose feet are there at this step, has been away from each
    /// place. Returns those whose things are gone now, by their numbers.
    pub fn leave(&mut self, step: u64, feet: Vec3) -> Vec<usize> {
        let mut gone = Vec::new();
        for (number, floor) in self.all.iter_mut().enumerate() {
            if floor.is_empty || (floor.at - feet).length() <= STAYS_WITHIN {
                floor.left = None;
                continue;
            }
            let left = *floor.left.get_or_insert(step);
            if step.saturating_sub(left) >= GONE_AFTER {
                (floor.is_empty, floor.left) = (true, None);
                self.has_changed |= !floor.things.is_empty();
                floor.things.clear();
                gone.push(number);
            }
        }
        gone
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

    /// An empty place, and a pistol that was put down in the middle of it.
    fn put_down() -> (Level, Floors) {
        let mut level = Level::filled([80, 6, 24], Block::Air);
        level.fill([0, 0, 0], [80, 1, 24], Block::Floor);
        let mut floors = Floors::by_chance(3);
        put(&mut floors, &level, HERE);
        (level, floors)
    }

    fn put(floors: &mut Floors, level: &Level, feet: Vec3) -> usize {
        let number = floors.at(feet);
        let facing = Turn::from_degrees(90.0);
        let giver = Giver { feet, facing };
        let gun = placeholders::new_gun("weapons/g9").unwrap();
        let id = Id::default();
        let things = vec![(id, Look::Thing(gun, true))];
        floors.lay(number, level, giver, things).unwrap();
        floors.renumber(number, &BTreeMap::from([(id, id)]), false);
        number
    }

    fn away(metres: f32) -> Vec3 {
        HERE + Vec3::new(metres, 0.0, 0.0)
    }

    #[test]
    fn it_stays_for_the_whole_raid_while_the_player_is_near() {
        let (_, mut floors) = put_down();
        for step in 0..GONE_AFTER * 3 {
            assert!(floors.leave(step, away(STAYS_WITHIN - 0.1)).is_empty());
        }
        assert_eq!(floors.changed().unwrap().len(), 1);
    }

    #[test]
    fn it_is_gone_once_the_player_was_away_for_long_enough() {
        let (level, mut floors) = put_down();
        assert_eq!(floors.changed().unwrap().len(), 1);
        for step in 100..100 + GONE_AFTER {
            assert!(floors.leave(step, away(STAYS_WITHIN + 0.1)).is_empty());
        }
        assert_eq!(floors.changed(), None);
        let far = away(STAYS_WITHIN + 0.1);
        assert_eq!(floors.leave(100 + GONE_AFTER, far), [0]);
        assert_eq!(floors.changed(), Some(Vec::new()));
        assert_eq!(floors.near(HERE, HERE + UP, UP * -1.0), None);
        // Only once, and what is put down later has its own time.
        assert!(floors.leave(101 + GONE_AFTER, far).is_empty());
        put(&mut floors, &level, HERE);
        assert!(floors.leave(102 + GONE_AFTER, far).is_empty());
        assert_eq!(floors.changed().unwrap().len(), 1);
    }

    #[test]
    fn the_time_starts_anew_when_the_player_comes_back() {
        let (_, mut floors) = put_down();
        let far = away(STAYS_WITHIN + 5.0);
        for step in 0..GONE_AFTER * 2 {
            let is_back = step == GONE_AFTER - 1;
            let gone = floors.leave(step, if is_back { away(10.0) } else { far });
            assert!(gone.is_empty(), "{step}");
        }
        assert_eq!(floors.leave(GONE_AFTER * 2, far), [0]);
    }

    #[test]
    fn each_place_has_its_own_time() {
        let (level, mut floors) = put_down();
        let there = put(&mut floors, &level, away(25.0));
        assert_ne!(there, 0);
        for step in 0..GONE_AFTER {
            assert!(floors.leave(step, away(25.0)).is_empty());
        }
        assert_eq!(floors.leave(GONE_AFTER, away(25.0)), [0]);
        assert_eq!(floors.changed().unwrap().len(), 1);
    }

    #[test]
    fn whoever_looks_at_something_gets_at_that() {
        let (_, mut floors) = put_down();
        let spot = floors.changed().unwrap()[0].at;
        let eye = HERE + UP * 1.6;
        let at_it = (spot - eye).normalized();
        let looks = |ahead| floors.near(HERE, eye, ahead).unwrap().2;
        assert!(looks(at_it));
        assert!(!looks(at_it * -1.0) && !looks(UP));
        assert_eq!(floors.near(away(5.0), eye, at_it), None, "too far away");
    }
}
