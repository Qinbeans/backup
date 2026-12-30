//! What is carried like a gun, and only swung.

use backup_sim::stash::Size;

use super::{PLAIN, Thing, Worn};

pub const THINGS: &[Thing] = &[Thing {
    id: "placeholder:breakers_hammer",
    name: "Breaker's hammer",
    short: "Hammer",
    grams: 8_600,
    color: [84, 80, 76],
    model: Some("weapons/breakers_hammer"),
    size: Size::new(5, 2),
    worn: Some(Worn::Weapon),
    ..PLAIN
}];

pub fn is(kind: &str) -> bool {
    THINGS.iter().any(|thing| thing.id == kind)
}
