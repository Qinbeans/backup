//! A raid: a level, who is in it, and time passing one step after another.

mod shooting;

use crate::level::Level;
use crate::player::{Loadout, Player};
use crate::protocol::{Command, Event, Snapshot};

#[derive(Clone, Debug)]
pub struct Raid {
    level: Level,
    seed: u64,
    state: Snapshot,
}

impl Raid {
    /// All chance in it comes from `seed`.
    pub fn new(level: Level, seed: u64, loadout: &Loadout) -> Self {
        let player = Player::new(&level, loadout);
        Self {
            level,
            seed,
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
        let player = &mut self.state.player;
        let shot = player.hands.step(command, &mut events);
        player.walk(&self.level, command, &mut events);
        player.lean(&self.level, command);
        if let Some(shot) = shot {
            let eye = player.eye();
            events.extend(shooting::fire(&self.level, self.seed, shot, eye, command));
        }
        events
    }
}
