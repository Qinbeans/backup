//! A raid on its way between two places: what players want, what they know of it, and what happened, as
//! few bytes.
//!
//! Each message begins with [`VERSION`] and says [`What`] it is. It is meant for a connection on which
//! nothing gets lost or comes in another order while it is there. A view is only what has changed since
//! the last one that was sent, so a slow connection gets fewer of them: make bytes of the newest only when
//! they can be sent. Whoever comes back over another connection begins again with new [`Sends`] and
//! [`Hears`].
//!
//! Whatever arrives can be nonsense. Reading it never panics and needs no more memory than what it is
//! about: it gives nothing, and then the connection is of no more use.

mod bits;
mod differs;
mod view;

pub(crate) use bits::{Reader, Writer};
pub(crate) use differs::{Wire, put, rounded, take, wire};
pub use view::{Hears, Seen, Sends};

use crate::protocol::{Command, Told};
use crate::utils::angle::Turn;

/// Whoever writes other bytes for the same things has another number.
pub const VERSION: u8 = 1;

/// So many commands go into one message at most: those of a second.
pub const MOST_COMMANDS: usize = crate::STEP_RATE as usize;

/// No message is longer than this, in bytes. A view with as many enemies as there can be is not half as long.
pub const MOST_BYTES: usize = 1 << 16;

/// A quarter of a turn: straight up, or down.
const UP: i16 = 1 << 14;

/// What a message is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// [`write_commands`], from a player.
    Commands,
    /// [`Sends::view`], to a player.
    View,
    /// [`write_told`], to a player.
    Told,
}

/// What this message says it is. None if it is of another version, or none of these.
pub fn what(bytes: &[u8]) -> Option<What> {
    match *bytes {
        [VERSION, 1, ..] => Some(What::Commands),
        [VERSION, 2, ..] => Some(What::View),
        [VERSION, 3, ..] => Some(What::Told),
        _ => None,
    }
}

fn begin(what: What) -> Writer {
    let mut to = Writer::default();
    to.byte(VERSION);
    to.byte(match what {
        What::Commands => 1,
        What::View => 2,
        What::Told => 3,
    });
    to
}

fn open(bytes: &[u8], is: What) -> Option<Reader<'_>> {
    let is_it = what(bytes) == Some(is) && bytes.len() <= MOST_BYTES;
    is_it.then(|| Reader::new(&bytes[2..]))
}

/// What a player wants, for one step after the other. `first` is the number of the first of them, as
/// [`Ahead::steps`](crate::party::Ahead::steps) counts. Any beyond [`MOST_COMMANDS`] are left out.
///
/// None has to be sent twice, as none gets lost.
pub fn write_commands(first: u32, commands: &[Command]) -> Vec<u8> {
    let mut to = begin(What::Commands);
    first.write(None, &mut to);
    let mut before = Command::default();
    let commands = commands.iter().take(MOST_COMMANDS);
    to.number(commands.len() as u64);
    for command in commands {
        let command = possible(*command);
        put(&command, Some(&before), &mut to);
        before = command;
    }
    to.done()
}

/// The number of the first of them, and all of them. Each is one that a player could have given.
pub fn read_commands(bytes: &[u8]) -> Option<(u32, Vec<Command>)> {
    let mut from = open(bytes, What::Commands)?;
    let first = u32::read(None, &mut from)?;
    let count = usize::try_from(from.number()?).ok()?;
    let mut commands = Vec::new();
    let mut before = Command::default();
    for _ in 0..Some(count).filter(|count| *count <= MOST_COMMANDS)? {
        before = possible(take(Some(&before), &mut from)?);
        commands.push(before);
    }
    from.is_done().then_some((first, commands))
}

/// Nobody can look further up than straight up, or go faster by wanting it more.
fn possible(command: Command) -> Command {
    Command {
        forward: command.forward.signum(),
        right: command.right.signum(),
        pitch: Turn((command.pitch.0 as i16).clamp(-UP, UP) as u16),
        lean: command.lean.signum(),
        turn: command.turn.signum(),
        elevate: command.elevate.signum(),
        weapon: command.weapon.min(1),
        ..command
    }
}

/// What has happened up to this step, of what [`Raid::is_for`](crate::raid::Raid::is_for) says that
/// this player gets to know. Never leave out one of these messages.
pub fn write_told(step: u64, told: &[Told]) -> Vec<u8> {
    let mut to = begin(What::Told);
    step.write(None, &mut to);
    for told in told {
        to.bit(true);
        put(told, None, &mut to);
    }
    to.bit(false);
    to.done()
}

pub fn read_told(bytes: &[u8]) -> Option<(u64, Vec<Told>)> {
    let mut from = open(bytes, What::Told)?;
    let step = u64::read(None, &mut from)?;
    let mut all = Vec::new();
    while from.bit()? {
        all.push(take(None, &mut from)?);
    }
    from.is_done().then_some((step, all))
}
