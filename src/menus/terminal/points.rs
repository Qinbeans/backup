//! Spending the points of the character. That cannot be undone, so it is asked about once more,
//! like selling a gun.

use backup_sim::character::{Character, Stat, Stats};

/// The stat that has been chosen once, and waits to be chosen again.
#[derive(Debug, Default)]
pub struct Points {
    asked: Option<Stat>,
    /// Whether a point can go into the chosen one.
    can: bool,
}

/// Whether there is a point, and room for it.
fn can(stat: Stat, character: &Character) -> bool {
    character.points() > 0 && character.stats().get(stat) < Stats::MOST
}

impl Points {
    /// Which stat is chosen now, if they are shown. Going elsewhere takes back the first of two
    /// choices.
    pub fn at(&mut self, stat: Option<Stat>, character: &Character) {
        self.can = stat.is_some_and(|stat| can(stat, character));
        self.asked = self.asked.filter(|asked| Some(*asked) == stat);
    }

    /// Whether a point goes into this now: the second time that it is chosen, if there is a point
    /// and room for it.
    pub fn choose(&mut self, stat: Stat, character: &Character) -> bool {
        let can = can(stat, character);
        let again = self.asked == Some(stat);
        self.asked = (can && !again).then_some(stat);
        can && again
    }

    /// Whether a point can go into the chosen stat.
    pub fn can(&self) -> bool {
        self.can
    }

    /// Said while it waits.
    pub fn said(&self) -> Option<&'static str> {
        self.asked.map(|_| "AGAIN TO SPEND IT")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_is_asked_about_once_more() {
        let mut character = Character::default();
        let mut points = Points::default();
        assert!(!points.choose(Stat::Agility, &character), "there is none");
        assert_eq!(points.said(), None);
        character.earn(100);
        assert!(!points.choose(Stat::Agility, &character));
        assert_eq!(points.said(), Some("AGAIN TO SPEND IT"));
        // Another one, or looking elsewhere, begins anew.
        assert!(!points.choose(Stat::Stamina, &character));
        points.at(Some(Stat::Agility), &character);
        assert!(points.can());
        assert_eq!(points.said(), None);
        assert!(!points.choose(Stat::Stamina, &character));
        points.at(Some(Stat::Stamina), &character);
        assert!(points.choose(Stat::Stamina, &character));
        assert_eq!(points.said(), None);
        points.choose(Stat::Stamina, &character);
        points.at(None, &character);
        assert_eq!(points.said(), None, "the tab was left");
    }

    #[test]
    fn a_full_stat_is_not_asked_about() {
        let mut character = Character::default();
        character.earn(100_000);
        while character.spend(Stat::Strength) {}
        assert!(character.points() > 0);
        let mut points = Points::default();
        assert!(!points.choose(Stat::Strength, &character));
        assert_eq!(points.said(), None);
    }
}
