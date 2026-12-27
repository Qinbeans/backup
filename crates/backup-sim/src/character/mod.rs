//! Who somebody is between raids: what they are good at, and what they have done.

mod stats;

pub use stats::{Stat, Stats};

/// Grows with what somebody does in raids, and is never lost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Character {
    stats: Stats,
    experience: u32,
    pub record: Record,
}

/// What somebody has done in all their raids.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    pub raids: u32,
    /// Raids that they came back from.
    pub escapes: u32,
    pub deaths: u32,
    pub kills: u32,
    /// Things that they did not have when they went in.
    pub looted: u32,
    pub metres: f64,
    pub seconds: f64,
}

/// The experience that is needed for a level in all: 0, 100, 300, 600, 1000 and so on.
const fn needed(level: u32) -> u32 {
    50 * level * (level - 1)
}

impl Character {
    /// The last level that still gives a point: by then every stat is as high as it gets.
    pub const LAST_LEVEL: u32 = 1 + Stat::ALL.len() as u32 * (Stats::MOST - Stats::FIRST) as u32;

    /// As they were saved. None if they have more points than their experience gives.
    pub fn restore(stats: Stats, experience: u32, record: Record) -> Option<Self> {
        let character = Self {
            stats,
            experience,
            record,
        };
        (stats.spent() < character.level()).then_some(character)
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    pub fn experience(&self) -> u32 {
        self.experience
    }

    /// The first is 1.
    pub fn level(&self) -> u32 {
        let reached = |level: &u32| needed(*level) <= self.experience;
        (1..=Self::LAST_LEVEL)
            .take_while(reached)
            .last()
            .unwrap_or(1)
    }

    /// How much experience they have towards the next level, and how much that takes. None
    /// if there is no next one.
    pub fn towards_next(&self) -> Option<(u32, u32)> {
        let level = self.level();
        let from = needed(level);
        (level < Self::LAST_LEVEL).then(|| (self.experience - from, needed(level + 1) - from))
    }

    /// Points that have not been spent. Every level after the first gives one.
    pub fn points(&self) -> u32 {
        self.level() - 1 - self.stats.spent()
    }

    pub fn earn(&mut self, experience: u32) {
        self.experience = self.experience.saturating_add(experience);
    }

    /// Put a point into something. Returns whether there was one, and room for it.
    pub fn spend(&mut self, stat: Stat) -> bool {
        self.points() > 0 && self.stats.raise(stat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_takes_more_than_the_last_and_gives_a_point() {
        let mut character = Character::default();
        assert_eq!((character.level(), character.points()), (1, 0));
        assert!(!character.spend(Stat::Strength));
        character.earn(99);
        assert_eq!(character.level(), 1);
        assert_eq!(character.towards_next(), Some((99, 100)));
        character.earn(1);
        assert_eq!((character.level(), character.points()), (2, 1));
        assert_eq!(character.towards_next(), Some((0, 200)));
        assert!(character.spend(Stat::Strength));
        assert!(!character.spend(Stat::Strength), "just one");
        assert_eq!(character.stats().get(Stat::Strength), Stats::FIRST + 1);
        character.earn(500);
        assert_eq!((character.level(), character.points()), (4, 2));
    }

    #[test]
    fn it_ends_with_everything_at_its_most() {
        let mut character = Character::default();
        character.earn(u32::MAX);
        character.earn(1);
        assert_eq!(character.level(), Character::LAST_LEVEL);
        assert_eq!(character.towards_next(), None);
        for stat in Stat::ALL {
            while character.spend(stat) {}
            assert_eq!(character.stats().get(stat), Stats::MOST);
        }
        assert_eq!(character.points(), 0);
    }

    #[test]
    fn nobody_has_more_than_they_earned() {
        let strong = Stats::new([Stats::FIRST + 2, Stats::FIRST, Stats::FIRST, Stats::FIRST]);
        let strong = strong.unwrap();
        let restored = |experience| Character::restore(strong, experience, Record::default());
        assert_eq!(restored(299), None);
        assert_eq!(restored(300).unwrap().points(), 0);
        assert_eq!(restored(600).unwrap().points(), 1);
    }
}
