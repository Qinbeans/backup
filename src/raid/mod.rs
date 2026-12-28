//! Playing a raid on this machine: input goes to the rules, and what they answer is shown.

mod clock;
mod effects;
mod figure;
mod hurt;
mod input;
mod pain;
mod recoil;
mod scene;
mod script;
mod search;

pub use hurt::Hurt;
pub use scene::{Appears, NAME, Setup, Start, new};
pub use script::Script;
pub use search::ROOM;
