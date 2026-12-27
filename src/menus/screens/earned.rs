use backup_sim::character::Character;

/// What a raid made of the player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Earned {
    experience: u32,
    /// The level they had before it.
    level: u32,
}

impl Earned {
    /// At the beginning of a raid.
    pub fn new(before: &Character) -> Self {
        Self {
            experience: 0,
            level: before.level(),
        }
    }

    pub fn add(&mut self, experience: u32) {
        self.experience += experience;
    }

    /// What is said about it at the end.
    pub fn lines(self, now: &Character) -> Vec<String> {
        if self.experience == 0 {
            return Vec::new();
        }
        let mut lines = vec![format!("+{} experience", self.experience)];
        if now.level() > self.level {
            let points = match now.points() {
                1 => "a point".into(),
                points => format!("{points} points"),
            };
            let level = now.level();
            lines.push(format!("Level {level}: {points} to spend, in the terminal"));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_a_raid_was_good_for() {
        let mut character = Character::default();
        let mut earned = Earned::new(&character);
        let mut kill = |experience| {
            character.earn(experience);
            earned.add(experience);
            earned.lines(&character)
        };
        assert!(kill(0).is_empty());
        assert_eq!(kill(80), ["+80 experience"]);
        let level = "Level 2: a point to spend, in the terminal";
        assert_eq!(kill(35), ["+115 experience", level]);
        let level = "Level 3: 2 points to spend, in the terminal";
        assert_eq!(kill(200), ["+315 experience", level]);
    }
}
