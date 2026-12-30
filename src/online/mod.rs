//! The one door to whatever is outside of this computer. Nothing behind it is needed to play:
//! it may be slow, say no, or not be there at all, and nobody waits for it.

pub mod account;
pub mod address;
pub mod book;
#[cfg(feature = "online")]
pub mod connection;
#[cfg(feature = "online")]
pub mod desk;
pub mod launcher;
pub mod live;
pub mod messages;
pub mod people;
#[cfg(feature = "online")]
mod post;
#[cfg(feature = "online")]
mod sender;
#[cfg(feature = "online")]
pub mod server;
pub mod things;
pub mod version;
#[cfg(feature = "online")]
mod waiting;

#[cfg(feature = "online")]
pub use desk::Right;
#[cfg(feature = "online")]
pub use post::{Going, Keeper, Online, Report, pack};
#[cfg(feature = "online")]
pub use sender::AWAY;
