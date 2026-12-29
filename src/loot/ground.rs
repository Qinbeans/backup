//! Places on the floor where things were put down, and for how long they stay there.

use backup_sim::STEP_RATE;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// Metres within which one gets at what was put down.
pub const REACH: f32 = 2.0;
/// Metres from a player within which what was put down stays there.
pub const STAYS_WITHIN: f32 = 15.0;
/// Steps for which all can be further away before it is gone for good: three minutes.
pub const GONE_AFTER: u64 = 3 * 60 * STEP_RATE as u64;

pub struct Ground {
    pub at: Vec3,
    /// Whether anything is there. Without, it can be used for another place.
    pub is_empty: bool,
    /// The step since which everybody has been too far away.
    left: Option<u64>,
    /// Where whoever put something down last stood, and which way they looked.
    pub giver: (Vec3, Turn),
    /// Whether it lay there before anybody came, and nobody has touched it. Then it stays.
    pub is_untouched: bool,
}

/// All of them, by their numbers.
#[derive(Default)]
pub struct Grounds(Vec<Ground>);

impl Grounds {
    pub fn get(&self, number: u16) -> Option<&Ground> {
        self.0.get(usize::from(number))
    }

    pub fn get_mut(&mut self, number: u16) -> Option<&mut Ground> {
        self.0.get_mut(usize::from(number))
    }

    /// The nearest place within reach of somebody's feet where there is something or that somebody
    /// `uses`, or else a new one there.
    pub fn at(&mut self, feet: Vec3, uses: impl Fn(u16) -> bool) -> u16 {
        let away = |ground: &Ground| (ground.at - feet).length();
        let all = || (0u16..).zip(&self.0);
        let there = all()
            .filter(|(number, ground)| (!ground.is_empty || uses(*number)) && away(ground) < REACH);
        let nearest = there.min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)));
        if let Some((number, _)) = nearest {
            return number;
        }
        let free = all().find(|(number, ground)| ground.is_empty && !uses(*number));
        let free = free.map(|(number, _)| number);
        let new = Ground {
            at: feet,
            is_empty: true,
            left: None,
            giver: (feet, Turn(0)),
            is_untouched: false,
        };
        if let Some((number, ground)) = free.and_then(|n| Some((n, self.get_mut(n)?))) {
            *ground = new;
            return number;
        }
        self.0.push(new);
        (self.0.len() - 1) as u16
    }

    /// Count how long everybody, whose feet are there at this step, has been away from each place.
    /// Returns the numbers of those whose things are gone now.
    pub fn leave(&mut self, step: u64, feet: &[Vec3]) -> Vec<u16> {
        let mut gone = Vec::new();
        for (number, ground) in (0u16..).zip(&mut self.0) {
            let is_near = |feet: &Vec3| (ground.at - *feet).length() <= STAYS_WITHIN;
            if ground.is_empty || ground.is_untouched || feet.iter().any(is_near) {
                ground.left = None;
                continue;
            }
            let left = *ground.left.get_or_insert(step);
            if step.saturating_sub(left) >= GONE_AFTER {
                (ground.is_empty, ground.left) = (true, None);
                gone.push(number);
            }
        }
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Vec3 = Vec3::new(6.0, 0.5, 6.0);

    /// With something at a place.
    fn put(grounds: &mut Grounds, feet: Vec3) -> u16 {
        let number = grounds.at(feet, |_| false);
        grounds.get_mut(number).unwrap().is_empty = false;
        number
    }

    fn put_down() -> Grounds {
        let mut grounds = Grounds::default();
        put(&mut grounds, HERE);
        grounds
    }

    fn away(metres: f32) -> Vec3 {
        HERE + Vec3::new(metres, 0.0, 0.0)
    }

    #[test]
    fn it_stays_for_the_whole_raid_while_anybody_is_near() {
        let mut grounds = put_down();
        for step in 0..GONE_AFTER * 3 {
            let feet = [away(50.0), away(STAYS_WITHIN - 0.1)];
            assert!(grounds.leave(step, &feet).is_empty());
        }
    }

    #[test]
    fn it_is_gone_once_all_were_away_for_long_enough() {
        let mut grounds = put_down();
        let far = [away(STAYS_WITHIN + 0.1), away(90.0)];
        for step in 100..100 + GONE_AFTER {
            assert!(grounds.leave(step, &far).is_empty());
        }
        assert_eq!(grounds.leave(100 + GONE_AFTER, &far), [0]);
        // Only once, and what is put down later has its own time.
        assert!(grounds.leave(101 + GONE_AFTER, &far).is_empty());
        assert_eq!(put(&mut grounds, away(30.0)), 0, "it is used again");
        assert!(grounds.leave(102 + GONE_AFTER, &[HERE]).is_empty());
    }

    #[test]
    fn what_nobody_has_touched_stays() {
        let mut grounds = put_down();
        grounds.get_mut(0).unwrap().is_untouched = true;
        for step in [0, GONE_AFTER, GONE_AFTER * 9] {
            assert!(grounds.leave(step, &[away(90.0)]).is_empty());
        }
    }

    #[test]
    fn the_time_starts_anew_when_somebody_comes_back() {
        let mut grounds = put_down();
        let far = away(STAYS_WITHIN + 5.0);
        for step in 0..GONE_AFTER * 2 {
            let is_back = step == GONE_AFTER - 1;
            let feet = if is_back { away(10.0) } else { far };
            assert!(grounds.leave(step, &[feet]).is_empty(), "{step}");
        }
        assert_eq!(grounds.leave(GONE_AFTER * 2, &[far]), [0]);
    }

    #[test]
    fn each_place_has_its_own_time() {
        let mut grounds = put_down();
        assert_eq!(put(&mut grounds, away(REACH - 0.1)), 0, "the same place");
        assert_eq!(put(&mut grounds, away(25.0)), 1);
        for step in 0..GONE_AFTER {
            assert!(grounds.leave(step, &[away(25.0)]).is_empty());
        }
        assert_eq!(grounds.leave(GONE_AFTER, &[away(25.0)]), [0]);
    }

    /// Nothing is there yet, and somebody else must not get another place on top of it.
    #[test]
    fn a_place_that_somebody_uses_is_theirs() {
        let mut grounds = Grounds::default();
        let first = grounds.at(HERE, |_| false);
        assert_eq!(grounds.at(away(1.0), |number| number == first), first);
        assert_ne!(grounds.at(away(9.0), |number| number == first), first);
        assert_eq!(grounds.at(away(9.0), |_| false), first, "nobody does");
    }
}
