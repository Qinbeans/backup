use backup_sim::{STEP, STEP_RATE};

/// Most steps to catch up on in one frame. After a longer pause the raid just goes on
/// from where it was, or catching up would itself take too long.
const MOST: u32 = STEP_RATE / 4;

/// Turns frames of any length into steps of a fixed one.
#[derive(Debug, Default)]
pub struct Clock {
    /// Seconds that have passed but are not yet a whole step.
    left: f32,
}

impl Clock {
    /// Let `delta` seconds pass, and return how many steps are due.
    pub fn advance(&mut self, delta: f32) -> u32 {
        self.left += delta.max(0.0);
        let due = (self.left / STEP) as u32;
        if due > MOST {
            self.left = 0.0;
            return MOST;
        }
        self.left = (self.left - due as f32 * STEP).max(0.0);
        due
    }

    /// How far into the next step it is, from 0 to 1.
    pub fn part(&self) -> f32 {
        (self.left / STEP).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_do_not_depend_on_the_frame_rate() {
        for rate in [24, 60, 120, 144, 1000] {
            let mut clock = Clock::default();
            let steps: u32 = (0..rate * 10)
                .map(|_| clock.advance(1.0 / rate as f32))
                .sum();
            assert!(
                (599..=600).contains(&steps),
                "{steps} steps at {rate} frames a second"
            );
        }
    }

    #[test]
    fn a_long_pause_is_not_caught_up_on() {
        let mut clock = Clock::default();
        assert_eq!(clock.advance(60.0), MOST);
        assert_eq!(clock.advance(0.0), 0);
    }
}
