//! Whose turn it is among the songs, and how loud. It plays nothing itself.

/// Seconds to fade in or out, and of quiet between two songs.
const FADE: f32 = 1.5;
const REST: f32 = 3.0;

/// What the player of the songs has to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Nothing,
    Start(usize),
    Pause,
    Resume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Resting,
    Playing,
    Paused,
}

#[derive(Debug)]
pub struct Turns {
    songs: usize,
    now: usize,
    state: State,
    level: f32,
    rest: f32,
    /// Cut off, until somewhere without music has been reached.
    hushed: bool,
}

impl Turns {
    /// Any number for `first` will do.
    pub fn new(songs: usize, first: usize) -> Self {
        Self {
            songs,
            now: first % songs.max(1),
            state: State::Resting,
            level: 0.0,
            rest: 0.5,
            hushed: false,
        }
    }

    pub fn now(&self) -> usize {
        self.now
    }

    /// How far it is faded in, from 0 to 1.
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Let `delta` seconds pass. `wanted` is whether there is music here, and `over` whether
    /// the song has come to its end.
    pub fn update(&mut self, delta: f32, wanted: bool, over: bool) -> Do {
        self.hushed &= wanted;
        if self.songs == 0 || self.hushed {
            return Do::Nothing;
        }
        let change = if wanted { delta } else { -delta } / FADE;
        self.level = (self.level + change).clamp(0.0, 1.0);
        match self.state {
            State::Resting if wanted => {
                self.rest -= delta;
                if self.rest <= 0.0 {
                    self.state = State::Playing;
                    return Do::Start(self.now);
                }
            }
            State::Playing if over => {
                self.now = (self.now + 1) % self.songs;
                (self.state, self.rest) = (State::Resting, REST);
            }
            State::Playing if self.level == 0.0 => {
                self.state = State::Paused;
                return Do::Pause;
            }
            State::Paused if wanted => {
                self.state = State::Playing;
                return Do::Resume;
            }
            State::Resting | State::Playing | State::Paused => {}
        }
        Do::Nothing
    }

    /// Be quiet at once.
    pub fn hush(&mut self) -> Do {
        (self.hushed, self.level) = (true, 0.0);
        if self.state != State::Playing {
            return Do::Nothing;
        }
        self.state = State::Paused;
        Do::Pause
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Let seconds pass, and say what had to be done.
    fn pass(turns: &mut Turns, seconds: f32, wanted: bool) -> Vec<Do> {
        let steps = (seconds * 60.0) as u32;
        (0..steps)
            .map(|_| turns.update(1.0 / 60.0, wanted, false))
            .filter(|what| *what != Do::Nothing)
            .collect()
    }

    #[test]
    fn songs_take_turns() {
        let mut turns = Turns::new(2, 1);
        for song in [1, 0, 1, 0] {
            assert_eq!(pass(&mut turns, 4.0, true), [Do::Start(song)]);
            assert_eq!(turns.now(), song);
            assert_eq!(turns.update(0.01, true, true), Do::Nothing, "it is over");
        }
    }

    #[test]
    fn a_raid_interrupts_a_song_and_it_goes_on_afterwards() {
        let mut turns = Turns::new(2, 0);
        pass(&mut turns, 4.0, true);
        assert_eq!(turns.hush(), Do::Pause);
        assert_eq!(turns.level(), 0.0);
        assert_eq!(pass(&mut turns, 2.0, true), [], "still leaving the menu");
        assert_eq!(pass(&mut turns, 60.0, false), []);
        assert_eq!(pass(&mut turns, 4.0, true), [Do::Resume]);
        assert_eq!((turns.now(), turns.level()), (0, 1.0));
    }

    #[test]
    fn it_fades_out_and_no_songs_are_no_trouble() {
        let mut turns = Turns::new(1, 0);
        pass(&mut turns, 4.0, true);
        assert_eq!(pass(&mut turns, 1.0, false), []);
        assert_eq!(pass(&mut turns, 1.0, false), [Do::Pause]);
        let mut none = Turns::new(0, 7);
        assert_eq!(pass(&mut none, 9.0, true), []);
    }
}
