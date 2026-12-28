//! What is kept on disk between two starts.

pub mod character;
pub mod file;
mod scopes;
#[cfg(feature = "window")]
pub mod settings;
pub mod stash;
