//! The rules of Backup. Commands go in, state and events come out, 60 steps a second.
//!
//! The same seed and commands give the same raid, bit for bit, on every machine, so that
//! any raid can be played again exactly as it was. So there is no clock
//! here, no randomness but [`utils::rng`], no engine and no logging. `clippy.toml` refuses
//! the parts of the standard library that would break this.

#![forbid(unsafe_code)]

pub mod character;
pub mod enemies;
pub mod explosives;
pub mod health;
pub mod injuries;
pub mod level;
pub mod party;
pub mod player;
pub mod protocol;
pub mod raid;
pub mod stash;
pub mod time;
pub mod utils;
pub mod wire;

/// Steps in a second.
pub const STEP_RATE: u32 = 60;

/// Seconds in a step.
pub const STEP: f32 = 1.0 / STEP_RATE as f32;
