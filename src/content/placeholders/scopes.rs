//! Scopes, and the mounts that hold them on a gun.

use backup_sim::stash::Size;

use super::{PLAIN, Thing};

pub(super) const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:scalawag_leap",
        name: "Scalawag leap",
        short: "Mnt",
        grams: 150,
        color: [52, 54, 58],
        model: Some("items/scalawag_leap"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bodger_mount",
        name: "Bodger mount",
        short: "Mnt",
        grams: 200,
        color: [138, 115, 80],
        model: Some("items/bodger_mount"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:nosebleed_mount",
        name: "Nosebleed mount",
        short: "Mnt",
        grams: 180,
        color: [48, 50, 54],
        model: Some("items/nosebleed_mount"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:maelstrom_hit_eagle",
        name: "Maelstrom hit eagle",
        short: "1-6x",
        grams: 370,
        color: [48, 50, 54],
        model: Some("items/maelstrom_hit_eagle"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:maelstrom_rasor",
        name: "Maelstrom rasor",
        short: "1-6x",
        grams: 610,
        color: [92, 64, 41],
        model: Some("items/maelstrom_rasor"),
        size: Size::new(2, 1),
        ..PLAIN
    },
];
