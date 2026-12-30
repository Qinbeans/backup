//! Where the menu and the thread that talks to the server leave things for each other. The menu
//! does at once what the player does, and asks for it here; whatever the server says otherwise
//! is put right.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::messages::{Data, Home};
use crate::trade::Why;
use crate::trade::market::Market;

/// What the player has is this, and not what they saw.
#[derive(Clone, Debug, PartialEq)]
pub struct Right {
    pub home: Home,
    /// What they are told of it, if they did not expect it.
    pub says: Option<&'static str>,
}

/// What the server says of the market.
#[derive(Clone, Debug, PartialEq)]
pub struct News {
    /// What came of what the player wanted there, if this is the answer to that.
    pub came: Option<Result<(), Why>>,
    pub market: Market,
}

#[derive(Default)]
pub struct Inside {
    /// Whether the last question was answered.
    pub is_there: bool,
    /// Whether they are in a raid that was begun on another computer.
    pub is_away: bool,
    /// Whether the server and the player see the same, but for what waits.
    pub is_agreed: bool,
    /// What the player sees that they have. None while that is about to be another.
    pub sees: Option<Data>,
    /// How often the player saw something that has to be compared.
    pub looks: u32,
    /// Raised when all that was asked before counts for nothing.
    pub era: u32,
    /// How much was asked for that is not answered.
    pub waits: usize,
    pub right: Option<Right>,
    pub news: Option<News>,
}

/// Clones are the same one.
#[derive(Clone, Default)]
pub struct Desk(Arc<Mutex<Inside>>);

impl Desk {
    pub fn lock(&self) -> MutexGuard<'_, Inside> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whatever was asked for and not answered yet is let go, and this holds.
    pub fn put_right(&self, right: Right) {
        let mut inside = self.lock();
        inside.era += 1;
        (inside.sees, inside.waits) = (None, 0);
        // What was not read yet is still news.
        let said = inside.right.take().and_then(|before| before.says);
        inside.right = Some(Right {
            says: right.says.or(said),
            ..right
        });
    }
}
