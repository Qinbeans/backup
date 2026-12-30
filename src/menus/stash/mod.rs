//! The stash screen: packing by dragging things between tiles and worn places,
//! and onto guns.

mod bag;
mod contents;
mod context;
mod details;
pub mod digits;
mod drag;
mod flat;
mod inspect;
mod layer;
pub mod layout;
pub mod letters;
mod lines;
mod making;
mod panel;
mod paper;
mod parts;
mod pictures;
mod swap;
mod view;
mod work;

pub use details::{Details, Number, Tone};
pub use drag::Drag;
pub use inspect::{EDGES, FAINT, HOW, LINE, NAME, PLAIN, frame, panel};
pub use lines::lines;
pub use pictures::{Pictures, SPARE, Shown};
pub use view::{SAID, View, Words};
