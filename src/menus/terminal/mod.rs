//! The booth's old computer, seen from close by: its glass, its start-up and its text.

mod character;
mod closely;
pub mod desk;
mod faces;
mod foot;
mod held;
mod known;
pub mod layout;
mod market;
mod pen;
mod people;
mod pictures;
mod points;
mod session;
mod view;

pub use character::{Mirror, Panel};
pub use closely::Closely;
pub use held::Held;
pub use pictures::Pictures;
pub use points::Points;
pub use session::Session;
pub use view::{Seen, View, clicks};
