//! A raid with others, which goes on at the server. The game says what its player wants, 60 times
//! a second, and hears what they know of the raid. Everything that counts is worked out there.
//!
//! A party that is ready is called. Each game then says what its player has, and once all have, the
//! server begins: [`Begins`] tells each of them everything that it takes to load the raid. After
//! that, [`Live`] plays it.

#[cfg(feature = "online")]
mod course;
pub mod messages;
#[cfg(feature = "online")]
mod open;
#[cfg(feature = "online")]
mod pace;
pub mod pack;

#[cfg(feature = "online")]
pub use course::{Live, Measured};

#[cfg(feature = "online")]
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(feature = "online")]
use super::connection::Connection;
use super::messages::Data;
use super::things::{Person, Thing};

/// Steps of the raid from one view to the next: 30 of them a second.
pub const VIEW_EVERY: u32 = 2;
/// Steps for which commands wait in the game, to go together.
pub const SAID_EVERY: usize = 2;
/// Commands count that are for one of so many steps to come.
pub const MOST_EARLY: u32 = 90;
/// So many letters of a look's name, and so many of them, are more than there are.
pub const MOST_LOOKS: usize = 16;

/// What a player has when they go with their party, and how they look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Join {
    pub data: Data,
    /// The names of their looks. Nothing depends on them.
    pub looks: Vec<String>,
}

/// One of those who go together, as the others see them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mate {
    pub name: String,
    pub looks: Vec<String>,
    /// What they wear and hold when it begins.
    pub worn: Vec<Thing>,
}

/// A raid that begins, or that has not ended for this player. It is told again after each
/// connection, so that a game which was closed finds back into it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Begins {
    pub raid: Uuid,
    pub map: String,
    /// What the level is made from.
    pub seed: u64,
    /// Who comes goes by this. What else happens by chance is only known to the server.
    pub chance: u64,
    /// The time of the day at which it begins, as `backup_sim::time::Time::steps` counts it.
    #[serde(default = "crate::online::messages::noon")]
    pub time: u32,
    /// The number of this player in the raid.
    pub me: u8,
    /// By their numbers.
    pub players: Vec<Mate>,
    /// What this one took along.
    pub things: Vec<Thing>,
    pub person: Person,
}

/// Everything that it takes to be in one.
#[cfg(feature = "online")]
#[derive(Clone)]
pub struct Together {
    pub connection: Connection,
    pub begins: Arc<Begins>,
}

#[cfg(feature = "online")]
impl std::fmt::Debug for Together {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.begins.fmt(to)
    }
}
