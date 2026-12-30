//! Playing a raid on this machine: input goes to the rules, and what they answer is shown.

mod blasts;
mod clock;
pub mod compass;
mod effects;
mod figure;
mod floor;
mod friends;
mod hurt;
mod input;
mod killer;
mod loading;
mod pain;
mod recoil;
mod scene;
mod script;
mod search;
mod shell;
mod sight_hint;
mod underway;

pub use friends::Acting;
pub use hurt::Hurt;
pub use loading::Loading;
pub use scene::{Appears, NAME, Setup, Start};
pub use script::Script;
pub use search::ROOM;
