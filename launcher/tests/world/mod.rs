//! Everybody that the launcher talks to, on this computer.

#![allow(dead_code, reason = "not every test needs everybody")]

pub mod provider;
pub mod releases;
pub mod web;

use std::path::{Path, PathBuf};
use std::process::Command;

/// What the program of the game is called.
pub const PROGRAM: &str = if cfg!(windows) {
    "backup.exe"
} else {
    "backup"
};

/// `game.rs` beside this, built for this computer. In `folder`, where it also stays.
pub fn game(folder: &Path, crashes: bool) -> Vec<u8> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/world/game.rs");
    let program = folder.join(if crashes { "crashes.exe" } else { "game.exe" });
    let mut rustc = Command::new("rustc");
    rustc.args([
        "--edition=2024",
        "-Cstrip=symbols",
        "--check-cfg=cfg(crashes)",
    ]);
    if crashes {
        rustc.arg("--cfg=crashes");
    }
    let done = rustc.arg("-o").arg(&program).arg(source).status().unwrap();
    assert!(done.success());
    std::fs::read(program).unwrap()
}

/// A folder that is gone after the test. Its name is as awkward as that of some people's homes.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        let name = format!("Jörg Müller’s launcher {}", uuid::Uuid::new_v4());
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
