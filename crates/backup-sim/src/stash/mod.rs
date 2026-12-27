//! What a player owns, and where it is packed. Everything takes up tiles, and packing well
//! is part of the game.

mod catalogue;
mod packing;
mod place;

pub use catalogue::{Catalogue, Item, Kind, Size};
pub use packing::{Id, Packed, Refusal, Stash};
pub use place::{Grid, Place, Slot, Worn};
