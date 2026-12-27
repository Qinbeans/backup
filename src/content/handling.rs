//! How each gun is held: the numbers to change when one sits wrong in the hand. Those of
//! guns that have a `weapon.json` are there.

use anyhow::{Context, Result};

use super::pack::{Handling, Weapon};

/// By their folders in the core pack.
const OTHERS: [(&str, Handling); 3] = [
    (
        "weapons/smg9",
        Handling {
            held: [0.121, -0.176, -0.328],
            eye: 0.15,
            raise_ms: 280,
        },
    ),
    (
        "weapons/bernard",
        Handling {
            held: [0.109, -0.157, -0.300],
            eye: 0.34,
            raise_ms: 330,
        },
    ),
    (
        "weapons/add",
        Handling {
            held: [0.100, -0.143, -0.300],
            eye: 0.18,
            raise_ms: 400,
        },
    ),
];

pub fn of(folder: &str) -> Result<Handling> {
    if let Some(weapon) = Weapon::load(folder)? {
        return Ok(weapon.handling);
    }
    let gun = OTHERS.iter().find(|(name, _)| *name == folder);
    gun.map(|(_, handling)| *handling)
        .with_context(|| format!("nobody can hold {folder}"))
}

/// The folder of the sight a gun comes with, if that is a model of its own.
pub fn own_sight(folder: &str) -> Option<&'static str> {
    (folder == "weapons/smg9").then_some("items/smg9_irons")
}
