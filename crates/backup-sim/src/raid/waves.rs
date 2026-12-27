//! Who comes when. One wave follows another, with a way out between them, until the last,
//! which does not end.

use crate::STEP_RATE;
use crate::enemies::Kind;

/// Enemies that belong together.
#[derive(Clone, Debug, PartialEq)]
pub struct Wave {
    pub who: Vec<Kind>,
    /// So many are there at once, and then one more after each so many steps.
    pub together: usize,
    pub every: u32,
    /// After so many steps it is over, whoever is still alive.
    pub lasts: u32,
}

/// Those that come for whoever is still there after all the waves. They know where to go, and
/// there are always more of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flood {
    /// The kinds that come, in turns.
    pub who: Vec<Kind>,
    /// Steps from one to the next.
    pub every: u32,
}

/// How many of the flood there can be at once.
pub(super) const MOST_OF_FLOOD: usize = 8;

impl Wave {
    /// All of them at once, for as long as it takes.
    pub fn at_once(who: Vec<Kind>) -> Self {
        Self {
            together: who.len(),
            who,
            every: STEP_RATE,
            lasts: u32::MAX,
        }
    }

    /// How many of them are there after so many steps.
    pub(super) fn come(&self, since: u32) -> usize {
        let more = since / self.every.max(1);
        (self.together + more as usize).min(self.who.len())
    }
}
