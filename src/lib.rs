//! Backup: shows the rules in `backup-sim` through the beam engine, and feeds them input.
//!
//! Without the feature `window`, only what needs no engine is there: what is in the game, and
//! how it is kept.

#[cfg(feature = "window")]
pub mod audio;
#[cfg(feature = "window")]
pub mod cli;
pub mod config;
pub mod content;
pub mod logging;
pub mod loot;
#[cfg(feature = "window")]
pub mod menus;
pub mod online;
#[cfg(feature = "window")]
pub mod raid;
#[cfg(feature = "window")]
pub mod range;
pub mod render;
#[cfg(feature = "window")]
pub mod splash;
#[cfg(feature = "window")]
pub mod stage;
pub mod storage;
pub mod trade;
pub mod utils;
