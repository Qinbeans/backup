//! What goes off: grenades that are thrown, rounds that burst, and what that does to whoever is near.

mod blast;
mod carried;
mod danger;
mod launched;
mod live;
mod step;

pub use blast::{Burst, Splinters, open};
pub(crate) use carried::Hand;
pub use carried::{Cooking, GRENADES, Grenade, Grenades, PULLS, THROWS, Throwing};
pub(crate) use danger::Danger;
pub use launched::Bursting;
pub(crate) use launched::lifted;
pub(crate) use live::put;
pub use live::{Explosive, Live, MOST_LIVE};
pub(crate) use step::step;
