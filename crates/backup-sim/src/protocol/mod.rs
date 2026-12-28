//! What crosses the border of the rules: commands in, snapshots and events out.

mod command;
mod event;
mod snapshot;

pub use command::Command;
pub use event::{Did, Event, Harm, Kick, Pace, Why};
pub use snapshot::{MOST_ENEMIES, Snapshot};
