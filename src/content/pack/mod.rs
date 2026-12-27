//! Data files of the core pack (docs/CONTENT.md). So far only what the G9 needs: a
//! weapon and its magazine. There is no registry yet, and nothing builds on anything else.

pub mod file;
mod magazine;
mod weapon;

pub use magazine::Magazine;
pub use weapon::{Handling, Weapon};
