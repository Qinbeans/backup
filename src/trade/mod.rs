//! Dealing with traders and all else that changes what somebody owns at home. Nothing here has a
//! window or a file: the game does it at once on what the player sees, and whoever keeps the
//! things of those who have signed in does exactly the same with what they really have.

mod deal;
pub mod market;
mod may;
mod moved;
mod why;

pub use deal::{Ask, Bought, Deal, buy, cheapest, cheapest_gun, price_of, sell};
pub use may::{Wants, may};
pub use moved::{Moved, moved};
pub use why::Why;

#[cfg(test)]
mod tests;
