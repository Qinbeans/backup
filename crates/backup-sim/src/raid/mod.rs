//! A raid: a level, who is in it, and time passing one step after another.

use crate::level::Level;
use crate::player::{Player, Weapon};
use crate::protocol::{Command, Event, Snapshot};

#[derive(Clone, Debug)]
pub struct Raid {
    level: Level,
    state: Snapshot,
}

impl Raid {
    /// With these weapons to carry.
    pub fn new(level: Level, weapons: [Option<Weapon>; 2]) -> Self {
        let player = Player::new(&level, weapons);
        Self {
            level,
            state: Snapshot { step: 0, player },
        }
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    pub fn snapshot(&self) -> Snapshot {
        self.state
    }

    /// Let one step pass, and return what happened in it.
    pub fn step(&mut self, command: &Command) -> Vec<Event> {
        let mut events = Vec::new();
        self.state.step += 1;
        self.state.player.hands.step(command);
        self.state.player.walk(&self.level, command, &mut events);
        events
    }
}
