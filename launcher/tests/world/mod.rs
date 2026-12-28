//! Everybody that the launcher talks to, on this computer.

#![allow(dead_code, reason = "not every test needs everybody")]

pub mod provider;
pub mod releases;
pub mod web;

use std::path::PathBuf;

/// A folder that is gone after the test.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        let name = format!("backup-launcher-{}", uuid::Uuid::new_v4());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
