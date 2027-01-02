//! The second half of a double click is not for what the first one has opened.

use super::input::Input;
use super::pages::Asks;

/// For so many seconds after something else has come, a click where the last one was does nothing, and
/// neither does the key that chooses, wherever.
const LASTS: f32 = 0.4;
/// How far a hand strays in a double click, in pixels of the small picture.
const STRAYS: f32 = 6.0;

/// What there is in the menu to be clicked. Each by itself: the terminal has not started before one goes
/// there, whatever else changes meanwhile.
#[derive(Debug, PartialEq)]
pub struct There {
    pub page: Asks,
    /// Whether the next click throws something away.
    pub throws_away: bool,
    /// Whether the terminal has yet to start, or does so now.
    pub starts: bool,
    pub bench: (bool, bool),
}

/// Knows what is there to be clicked, and when it came.
#[derive(Debug)]
pub struct Settling<T> {
    there: Option<T>,
    /// How long it has been there, in seconds.
    since: f32,
    /// Where the last click was.
    clicked: Option<(f32, f32)>,
}

impl<T> Default for Settling<T> {
    fn default() -> Self {
        Self {
            there: None,
            since: LASTS,
            clicked: None,
        }
    }
}

impl<T: PartialEq> Settling<T> {
    /// All of it has just come, and the pointer was put on it by the game.
    pub fn begin(&mut self, pointer: (f32, f32)) {
        (self.there, self.since) = (None, 0.0);
        self.clicked = Some(pointer);
    }

    /// Take out of the input what was not meant for what is `there` now.
    pub fn update(&mut self, there: T, input: &mut Input, delta: f32) {
        self.since += delta;
        if self.there.as_ref().is_some_and(|last| *last != there) {
            self.since = 0.0;
        }
        self.there = Some(there);
        let is_new = self.since < LASTS;
        if input.click {
            let (x, y) = input.pointer;
            let is_same = self
                .clicked
                .is_some_and(|(last, down)| (x - last).abs().max((y - down).abs()) <= STRAYS);
            if is_new && is_same {
                (input.click, input.pressed) = (false, None);
            } else {
                self.clicked = Some(input.pointer);
                // Whoever has aimed at something on it has seen it.
                self.since = LASTS;
            }
        }
        if input.choose {
            if is_new {
                (input.choose, input.pressed) = (false, None);
            } else {
                self.since = LASTS;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pages::Pages;
    use super::super::screens::Screen;
    use super::*;

    fn click(x: f32) -> Input {
        Input {
            click: true,
            pointer: (x, 50.0),
            ..Input::default()
        }
    }

    fn clicks(settling: &mut Settling<u8>, there: u8, x: f32, delta: f32) -> bool {
        let mut input = click(x);
        settling.update(there, &mut input, delta);
        input.click
    }

    #[test]
    fn a_double_click_only_opens_one_thing() {
        let mut settling = Settling::default();
        assert!(clicks(&mut settling, 1, 50.0, 0.1));
        // The next page is there, with something else in the same place.
        assert!(!clicks(&mut settling, 2, 52.0, 0.15));
        assert!(clicks(&mut settling, 2, 120.0, 0.1), "that was aimed at");
        assert!(clicks(&mut settling, 2, 120.0, 0.05), "it is the same page");
        assert!(!clicks(&mut settling, 3, 120.0, 0.1));
        assert!(clicks(&mut settling, 3, 120.0, LASTS), "after a while");
    }

    #[test]
    fn a_double_click_throws_nothing_away() {
        let mut settling = Settling::default();
        let mut clicks = |throws_away, delta| {
            let mut input = click(50.0);
            // Nobody has been at the terminal yet.
            let there = There {
                page: Pages::new(&[Screen::Stash]).asks(),
                throws_away,
                starts: true,
                bench: (false, false),
            };
            settling.update(there, &mut input, delta);
            input.click
        };
        assert!(clicks(false, 1.0), "it asks");
        assert!(!clicks(true, 0.2));
        assert!(clicks(true, LASTS), "that was meant");
    }

    #[test]
    fn a_key_that_is_pressed_twice_only_chooses_once() {
        let mut settling = Settling::default();
        let mut choose = |there, delta| {
            let mut input = Input {
                choose: true,
                ..Input::default()
            };
            settling.update(there, &mut input, delta);
            input.choose
        };
        assert!(choose(1, 0.1));
        assert!(!choose(2, 0.1));
        assert!(choose(2, LASTS));
    }

    #[test]
    fn nothing_is_chosen_where_the_game_has_put_the_pointer_until_one_has_seen_it() {
        let mut settling = Settling::default();
        settling.begin((50.0, 50.0));
        assert!(!clicks(&mut settling, 1, 50.0, 0.1));
        assert!(clicks(&mut settling, 1, 50.0, LASTS));
    }

    #[test]
    fn going_back_is_never_held_up() {
        let mut settling = Settling::default();
        for there in 0..4 {
            let mut input = Input {
                back: true,
                ..Input::default()
            };
            settling.update(there, &mut input, 0.02);
            assert!(input.back);
        }
    }
}
