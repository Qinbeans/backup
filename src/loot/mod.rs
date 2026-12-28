//! The things in a raid, each of which is there once for all: what the players have with them, and what
//! is on bodies, in containers and on the floor. Whoever is the first to take something has it.
//!
//! The [`Store`] has all of it, and belongs to whoever runs the raid: the game in a raid alone. What
//! a player does with things is a [`Deed`], which their game does at once on what it shows, and asks
//! the store for with an [`Ask`]. The store tells the rules what comes of it, and the players in an
//! [`Answer`] what is not as they see it.

mod carrier;
mod deed;
mod ground;
mod inside;
mod messages;
mod pile;
mod rules;
mod store;
#[cfg(test)]
pub(crate) mod tests;
mod written;

pub use deed::Deed;
pub use ground::REACH;
pub use messages::{Answer, Ask, Floor, Laid, read_answer, read_ask, write};
pub use pile::Where;
pub use rules::Rules;
pub use store::{Answers, OPENED_FROM, SEARCHED_FROM, Store};
pub use written::There;
