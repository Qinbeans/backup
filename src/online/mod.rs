//! The one door to whatever is outside of this computer. Nothing behind it is needed to play:
//! it may be slow, say no, or not be there at all, and nobody waits for it.

pub mod account;
pub mod address;
pub mod book;
pub mod launcher;
pub mod messages;
#[cfg(feature = "window")]
mod post;
#[cfg(feature = "window")]
mod sender;
#[cfg(feature = "window")]
mod server;
pub mod things;
pub mod version;
#[cfg(feature = "window")]
mod waiting;

#[cfg(feature = "window")]
pub use post::{Going, Keeper, Online, Report, pack};
