//! Playing a raid on this machine: input goes to the rules, and what they answer is shown.

mod clock;
mod effects;
mod input;
mod recoil;
mod scene;
mod script;

pub use scene::{NAME, Setup, Start, new};
pub use script::Script;
