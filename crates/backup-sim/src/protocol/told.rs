use super::{Command, Event};
use crate::party::MOST_PLAYERS;
use crate::wire::wire;

/// What everybody wants in one step, by their numbers. There is none for whoever is not there, and
/// none for somebody whose command has not arrived in time: they go on with the last one for a
/// moment ([`HOLDS_ON`](crate::party::HOLDS_ON) steps) and then only stand there, looking the same
/// way, until there is one again. A command that comes too late is not made up for.
pub type Commands = [Option<Command>; MOST_PLAYERS];

/// Something that happened, and the player who did it, or whom it happened to. If it was none of
/// them, it is for all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub who: Option<u8>,
    pub event: Event,
}

/// What has happened in a step so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Events {
    pub all: Vec<Told>,
}

impl Events {
    /// None of the players did it.
    pub fn push(&mut self, event: Event) {
        self.all.push(Told { who: None, event });
    }

    /// This player did it, or it happened to them.
    pub fn tell(&mut self, who: u8, event: Event) {
        let who = Some(who);
        self.all.push(Told { who, event });
    }

    /// What this player has done.
    pub fn of(&self, who: u8) -> impl Iterator<Item = &Event> {
        let all = self.all.iter().filter(move |told| told.who == Some(who));
        all.map(|told| &told.event)
    }
}

wire!(struct Told { who, event });
