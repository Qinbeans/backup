//! What is kept on disk between two starts.

pub mod character;
pub(crate) mod file;
#[cfg(feature = "window")]
pub mod settings;
pub mod stash;
