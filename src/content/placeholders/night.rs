//! What helps to see in the dark.

use backup_sim::stash::Size;

use super::{PLAIN, Thing};

pub(super) const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:hoot_15",
        name: "Hoot 15 goggles",
        short: "NV",
        grams: 726,
        color: [44, 72, 46],
        model: Some("items/hoot_15"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoot_31",
        name: "Hoot 31 goggles",
        short: "NV",
        grams: 450,
        color: [96, 88, 70],
        model: Some("items/hoot_31"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoot_14",
        name: "Hoot 14 goggles",
        short: "NV",
        grams: 350,
        color: [58, 62, 58],
        model: Some("items/hoot_14"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoot_18",
        name: "Hoot 18 goggles",
        short: "NV",
        grams: 765,
        color: [62, 66, 74],
        model: Some("items/hoot_18"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoot_20",
        name: "Hoot 20 goggles",
        short: "Heat",
        grams: 900,
        color: [92, 70, 112],
        model: Some("items/hoot_20"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoot_42",
        name: "Hoot 42 goggles",
        short: "NV",
        grams: 1100,
        color: [104, 72, 50],
        model: Some("items/hoot_42"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:tripecon_reaper",
        name: "Tripecon reaper",
        short: "Heat",
        grams: 799,
        color: [52, 50, 54],
        model: Some("items/tripecon_reaper"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:peck_15",
        name: "Peck 15",
        short: "IR",
        grams: 213,
        color: [128, 108, 78],
        model: Some("items/peck_15"),
        ..PLAIN
    },
];
