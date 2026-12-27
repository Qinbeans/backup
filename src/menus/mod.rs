//! The menus: what is on each screen, moving between them, and the booth behind them.

mod booth;
mod boxes;
pub mod input;
pub mod pages;
mod radar;
pub mod scene;
pub mod screens;
pub mod shop;
pub mod stash;
mod terminal;
mod writing;

pub use boxes::{Area, Boxes};
pub use writing::Writing;
