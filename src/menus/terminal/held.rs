//! Up and down go on along a long list for as long as their key is held.

use crate::menus::input::Input;

/// How long a key is held before it goes on, and how long between two rows then, in seconds.
const WAIT: f32 = 0.35;
const EVERY: f32 = 0.06;

#[derive(Debug, Default)]
pub struct Held {
    /// The key that was pressed on the list, whether that is down, and how long until it counts
    /// once more. One that was pressed elsewhere has to be let go of first.
    key: Option<(bool, f32)>,
}

impl Held {
    /// Call every frame, before moving along the rows, and say whether they are a long list.
    pub fn update(&mut self, input: &mut Input, is_long: bool, delta: f32) {
        if !is_long || input.up_held == input.down_held {
            self.key = None;
            return;
        }
        let pressed = (input.up || input.down).then_some((input.down_held, WAIT));
        self.key = pressed.or(self.key.filter(|(down, _)| *down == input.down_held));
        let Some((down, left)) = self.key.as_mut().filter(|_| pressed.is_none()) else {
            return;
        };
        *left -= delta;
        if *left <= 0.0 {
            // Never more than one row in a frame, however long that took.
            *left = (*left + EVERY).max(0.0);
            (input.up, input.down) = (!*down, *down);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    /// Hold down for so many frames, and count the rows.
    fn hold(held: &mut Held, frames: usize, presses: bool, is_long: bool) -> usize {
        let rows = (0..frames).filter(|frame| {
            let mut input = Input {
                down: presses && *frame == 0,
                down_held: true,
                ..Input::default()
            };
            held.update(&mut input, is_long, FRAME);
            assert!(!input.up);
            input.down
        });
        rows.count()
    }

    #[test]
    fn a_held_key_goes_on_after_a_while() {
        let mut held = Held::default();
        assert_eq!(hold(&mut held, 20, true, true), 1, "a tap is one row");
        held.update(&mut Input::default(), true, FRAME);
        let rows = hold(&mut held, 120, true, true);
        assert!((26..=30).contains(&rows), "{rows} in two seconds");
        // Not where all rows are seen, and not with a key from before the list was opened.
        assert_eq!(hold(&mut held, 120, true, false), 1);
        assert_eq!(hold(&mut held, 120, false, true), 0);
    }

    #[test]
    fn both_keys_go_nowhere_and_a_slow_frame_is_one_row() {
        let mut held = Held::default();
        let mut both = Input {
            up_held: true,
            down_held: true,
            ..Input::default()
        };
        held.update(&mut both, true, 9.0);
        assert!(!both.up && !both.down);
        hold(&mut held, 1, true, true);
        for _ in 0..3 {
            let mut input = Input {
                down_held: true,
                ..Input::default()
            };
            held.update(&mut input, true, 0.5);
            assert!(input.down);
        }
    }
}
