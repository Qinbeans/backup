use crate::menus::input::Input;
use crate::menus::screens::Screen;

/// How long the camera takes to get to the glass, in seconds. Text waits for it.
const ARRIVAL: f32 = 0.7;
/// Between two lines of the start-up.
const LINE_EVERY: f32 = 0.16;
/// Letters that appear in a second.
const LETTERS: f32 = 420.0;

pub const START_UP: [&str; 9] = [
    "PUMPCTL 2.11   640K OK",
    "LINE 1 ........ DEAD",
    "LINE 2 ........ DEAD",
    "LINE 3 ........ CARRIER",
    "",
    "LOGIN: maintenance",
    "PASSWORD: ********",
    "LAST LOGIN 4021 DAYS AGO",
    "ACCESS GRANTED",
];

/// How far along the computer is with what it shows.
#[derive(Debug, Default)]
pub struct Session {
    /// It starts up only the first time.
    started: bool,
    screen: Option<Screen>,
    /// Seconds since the screen was opened, or since text could start.
    time: f32,
}

impl Session {
    /// Call every frame, before moving between screens. Takes away the key that skips the
    /// start-up, so that it does nothing else.
    pub fn update(&mut self, screen: Screen, input: Input, delta: f32) -> Input {
        if !screen.in_terminal() {
            self.screen = None;
            return input;
        }
        match self.screen.replace(screen) {
            None => self.time = -ARRIVAL,
            Some(before) if before != screen => self.time = 0.0,
            Some(_) => self.time += delta,
        }
        if self.started {
            return input;
        }
        let done = self.time > LINE_EVERY * (START_UP.len() + 2) as f32;
        let skipped = input.any && !input.back;
        if done || skipped {
            self.started = true;
            self.time = self.time.min(0.0);
        }
        if skipped {
            return Input {
                pointer: input.pointer,
                ..Input::default()
            };
        }
        input
    }

    /// Whether anything is shown yet.
    pub fn here(&self) -> bool {
        self.time >= 0.0
    }

    /// How many lines of the start-up are there, while it lasts.
    pub fn starting(&self) -> Option<usize> {
        let lines = (self.time.max(0.0) / LINE_EVERY) as usize;
        (!self.started).then_some(lines.min(START_UP.len()))
    }

    /// Seconds since the screen was opened.
    pub fn time(&self) -> f32 {
        self.time.max(0.0)
    }

    /// How many letters of the screen have been typed.
    pub fn typed(&self) -> usize {
        (self.time() * LETTERS) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::screens::Tab;

    const TRADERS: Screen = Screen::Terminal(Tab::Traders);

    #[test]
    fn starts_up_once() {
        let mut session = Session::default();
        for _ in 0..400 {
            session.update(TRADERS, Input::default(), 0.01);
        }
        assert_eq!(session.starting(), None);
        session.update(Screen::Main, Input::default(), 0.01);
        session.update(TRADERS, Input::default(), 0.01);
        assert_eq!(session.starting(), None);
        assert!(!session.here(), "waits for the camera");
    }

    #[test]
    fn any_key_skips_the_start_and_does_nothing_else() {
        let mut session = Session::default();
        let key = Input {
            any: true,
            choose: true,
            ..Input::default()
        };
        session.update(TRADERS, Input::default(), 0.01);
        assert!(session.starting().is_some());
        assert_eq!(session.update(TRADERS, key, 0.01), Input::default());
        assert_eq!(session.starting(), None);
        assert_eq!(session.update(TRADERS, key, 0.01), key);
    }

    #[test]
    fn escape_leaves_at_once() {
        let mut session = Session::default();
        let escape = Input {
            any: true,
            back: true,
            ..Input::default()
        };
        assert_eq!(session.update(TRADERS, escape, 0.01), escape);
    }
}
