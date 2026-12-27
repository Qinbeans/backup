//! How each gun is held: the numbers to change when one sits wrong in the hand. They will
//! come from its `weapon.json` (docs/CONTENT.md).

/// Lengths are in metres and seen from the eye: to the right, up, and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handling {
    /// The gun's folder in the core pack.
    pub model: &'static str,
    /// Where its grip is while it is not aimed.
    pub held: [f32; 3],
    /// From the eye to the gun's `aim` point while it is. Nearer makes the rear sight larger.
    pub eye: f32,
    /// Seconds from the one to the other.
    pub raise: f32,
    /// The folder of the sight it comes with, if that is a model of its own.
    pub sight: Option<&'static str>,
}

pub const GUNS: [Handling; 4] = [
    Handling {
        model: "weapons/pistol",
        held: [0.098, -0.140, -0.300],
        eye: 0.21,
        raise: 0.20,
        sight: None,
    },
    Handling {
        model: "weapons/smg",
        held: [0.121, -0.176, -0.328],
        eye: 0.15,
        raise: 0.28,
        sight: Some("items/smg_irons"),
    },
    Handling {
        model: "weapons/shotgun_m",
        held: [0.109, -0.157, -0.300],
        eye: 0.34,
        raise: 0.33,
        sight: None,
    },
    Handling {
        model: "weapons/shotgun_s",
        held: [0.100, -0.143, -0.300],
        eye: 0.18,
        raise: 0.40,
        sight: None,
    },
];

pub fn of(model: &str) -> Option<&'static Handling> {
    GUNS.iter().find(|gun| gun.model == model)
}
