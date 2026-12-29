//! What time of the day it is in a raid. The rules have no clock: whoever begins a raid says when
//! that is, and from there on it goes by its steps.

use crate::STEP_RATE;

/// How long a day takes, in steps: three and a half hours. The clock, the light and what is seen all
/// go by this one number.
pub const DAY: u32 = STEP_RATE * 60 * 210;

/// When the sun rises and sets, in hours. The moon is there for the rest of the time.
pub const RISES: f32 = 6.0;
pub const SETS: f32 = 20.0;

/// From when to when it gets dark, and light again.
const DUSK: [f32; 2] = [19.5, 21.0];
const DAWN: [f32; 2] = [5.0, 6.5];

/// So many steps after midnight, less than a [`DAY`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time(u32);

/// What there is in the sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Above {
    Sun,
    Moon,
}

/// Nothing is different from how it was before there were nights.
impl Default for Time {
    fn default() -> Self {
        Self::NOON
    }
}

impl Time {
    pub const NOON: Self = Self(DAY / 2);

    /// So many steps after a midnight. Days that are over do not count.
    pub const fn from_steps(steps: u32) -> Self {
        Self(steps % DAY)
    }

    /// As a clock shows it. It goes on from there if that is more than it can show.
    pub fn of_clock(hours: u32, minutes: u32) -> Self {
        let minutes = u64::from(hours) * 60 + u64::from(minutes);
        Self((minutes * u64::from(DAY) / (24 * 60) % u64::from(DAY)) as u32)
    }

    /// The time everywhere in the game so many milliseconds after the beginning of 1970 in UTC.
    pub fn after_1970(milliseconds: u64) -> Self {
        let day = u64::from(DAY) * 1000 / u64::from(STEP_RATE);
        Self((milliseconds % day * u64::from(STEP_RATE) / 1000) as u32)
    }

    pub const fn steps(self) -> u32 {
        self.0
    }

    /// The same so many steps later.
    pub fn later(self, steps: u64) -> Self {
        Self(((u64::from(self.0) + steps) % u64::from(DAY)) as u32)
    }

    /// How many steps it is from now until it is that time, less than a [`DAY`].
    pub fn until(self, then: Self) -> u32 {
        (then.0 + DAY - self.0) % DAY
    }

    /// From 0 to 24.
    pub fn hours(self) -> f32 {
        self.0 as f32 / DAY as f32 * 24.0
    }

    /// The hours and minutes that a clock shows.
    pub fn clock(self) -> (u32, u32) {
        let minutes = (u64::from(self.0) * 24 * 60 / u64::from(DAY)) as u32;
        (minutes / 60, minutes % 60)
    }

    /// What is in the sky, and how much of its way over it is done, from 0 to 1.
    pub fn above(self) -> (Above, f32) {
        let hours = self.hours();
        match hours {
            _ if hours < RISES => (Above::Moon, (hours + 24.0 - SETS) / (24.0 - SETS + RISES)),
            _ if hours < SETS => (Above::Sun, (hours - RISES) / (SETS - RISES)),
            _ => (Above::Moon, (hours - SETS) / (24.0 - SETS + RISES)),
        }
    }

    /// From 0, as bright as by day, to 1, night.
    pub fn dark(self) -> f32 {
        let hours = self.hours();
        let part = |[from, to]: [f32; 2]| ((hours - from) / (to - from)).clamp(0.0, 1.0);
        match hours < 12.0 {
            true => 1.0 - part(DAWN),
            false => part(DUSK),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_takes_three_and_a_half_hours() {
        let hour = 60 * 60 * 1000;
        assert_eq!(Time::after_1970(0).clock(), (0, 0));
        assert_eq!(Time::after_1970(hour * 7 / 4), Time::NOON);
        assert_eq!(Time::after_1970(hour * 7 / 2 * 1000), Time::from_steps(0));
        // Within the largest numbers there are.
        Time::after_1970(u64::MAX);
    }

    #[test]
    fn it_goes_on_by_steps_and_begins_again_at_midnight() {
        let late = Time::of_clock(23, 30);
        assert_eq!(late.clock(), (23, 30));
        assert_eq!(late.later(u64::from(DAY) / 24).clock(), (0, 30));
        assert_eq!(late.later(u64::from(DAY) * 5), late);
        for (hours, minutes) in (0..24).flat_map(|h| (0..60).map(move |m| (h, m))) {
            assert_eq!(Time::of_clock(hours, minutes).clock(), (hours, minutes));
        }
    }

    #[test]
    fn the_sun_or_the_moon_is_always_there() {
        for steps in (0..DAY).step_by(500) {
            let time = Time::from_steps(steps);
            let (above, way) = time.above();
            assert!((0.0..=1.0).contains(&way), "{time:?}");
            assert_eq!(above == Above::Sun, (RISES..SETS).contains(&time.hours()));
            // It is only dark while the sun is low or gone.
            let is_low = !(0.1..0.9).contains(&way);
            assert!(time.dark() == 0.0 || above == Above::Moon || is_low);
        }
        assert_eq!(Time::NOON.dark(), 0.0);
        assert_eq!(Time::of_clock(0, 0).dark(), 1.0);
    }
}
