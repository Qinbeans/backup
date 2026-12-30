//! The loose rounds of 9x39, 7.62x39, 5.45x39 and 8.6 BLK. What each weighs is from
//! docs/research/2026-12-28-new-rounds.md.

use super::{Loads, PLAIN, Thing};

pub(super) const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:9x39",
        name: "9x39 ball",
        short: "9x39",
        grams: 690,
        color: [128, 92, 48],
        loads: Some(Loads::Rounds("core:9x39")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:9x39_armour_piercing",
        name: "9x39 armour piercing",
        short: "AP",
        grams: 690,
        color: [132, 40, 40],
        loads: Some(Loads::Rounds("core:9x39_armour_piercing")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:7_62x39",
        name: "7.62x39 ball",
        short: "7.62",
        grams: 652,
        color: [150, 86, 48],
        loads: Some(Loads::Rounds("core:7_62x39")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:7_62x39_armour_piercing",
        name: "7.62x39 armour piercing",
        short: "AP",
        grams: 652,
        color: [132, 40, 40],
        loads: Some(Loads::Rounds("core:7_62x39_armour_piercing")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:5_45x39",
        name: "5.45x39 ball",
        short: "5.45",
        grams: 430,
        color: [140, 108, 52],
        loads: Some(Loads::Rounds("core:5_45x39")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:5_45x39_armour_piercing",
        name: "5.45x39 armour piercing",
        short: "AP",
        grams: 430,
        color: [132, 40, 40],
        loads: Some(Loads::Rounds("core:5_45x39_armour_piercing")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:8_6_blk_subsonic",
        name: "8.6 BLK subsonic",
        short: "Sub",
        grams: 600,
        color: [96, 70, 140],
        loads: Some(Loads::Rounds("core:8_6_blk_subsonic")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:8_6_blk_copper",
        name: "8.6 BLK copper",
        short: "Cppr",
        grams: 520,
        color: [170, 84, 60],
        loads: Some(Loads::Rounds("core:8_6_blk_copper")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:9x39_heavy",
        name: "9x39 heavy ball",
        short: "Hvy",
        grams: 730,
        color: [226, 104, 14],
        loads: Some(Loads::Rounds("core:9x39_heavy")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:9x39_sniper",
        name: "9x39 sniper",
        short: "Snp",
        grams: 690,
        color: [46, 128, 44],
        loads: Some(Loads::Rounds("core:9x39_sniper")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:9x39_hardened",
        name: "9x39 hardened",
        short: "Hard",
        grams: 690,
        color: [60, 84, 150],
        loads: Some(Loads::Rounds("core:9x39_hardened")),
        ..PLAIN
    },
];
