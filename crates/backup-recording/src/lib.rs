//! Raids written down, to play them again exactly as they were.
//!
//! The same start, commands and calls give the same raid, so those are all that a recording
//! holds. What weapons and enemies are like is not in it, only their names: whoever plays it
//! again looks them up in a [`Book`] of their own. That only works with the same rules and the
//! same numbers, so it begins with a hash of both.
//!
//! A recording may come from anybody. Reading one never panics by itself, takes no more memory
//! than a raid does, and goes over it once, step by step.

#![forbid(unsafe_code)]

mod begin;
mod bytes;
mod play;
mod recorded;
mod replay;

pub use begin::{Begin, Gun};
pub use bytes::hash;
pub use play::Call;
pub use recorded::Recorded;
pub use replay::{Book, Happened, Replay};

use backup_sim::STEP_RATE;
use backup_sim::health::Limb;

/// Raised when what is written means something else.
pub const FORMAT: u8 = 9;

/// Tells these rules from all others.
pub const RULES: u64 = u64::from_le_bytes(*include_bytes!(concat!(env!("OUT_DIR"), "/rules")));

/// The most steps that a raid is recorded for: two hours of them.
pub const MOST_STEPS: u32 = STEP_RATE * 60 * 60 * 2;

/// The most bytes that a recording can have.
pub const MOST_BYTES: usize = 4 << 20;

/// How a raid came to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Through the way out.
    Escaped,
    Died,
    /// The player gave up.
    Left,
}

/// How it all ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ending {
    pub outcome: Outcome,
    pub steps: u32,
    pub kills: u16,
    /// What was left of each limb, in the order of `Limb::ALL`.
    pub health: [u16; Limb::COUNT],
    /// Comes from everything about the raid in each of its seconds.
    pub trail: u64,
}

/// Why a recording cannot be played again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// It is not one, or was damaged.
    Broken(&'static str),
    /// It is from other rules, or a pack with other numbers.
    OtherVersion,
    TooLong,
    /// It names something that there is not.
    Unknown(&'static str),
    /// The raid does not go as it says.
    Differs(&'static str),
}

impl std::fmt::Display for Wrong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Broken(what) => write!(f, "it is broken: {what}"),
            Self::OtherVersion => write!(f, "it is from another version"),
            Self::TooLong => write!(f, "it is too long"),
            Self::Unknown(what) => write!(f, "it names something unknown: {what}"),
            Self::Differs(what) => write!(f, "it goes another way: {what}"),
        }
    }
}

impl std::error::Error for Wrong {}
