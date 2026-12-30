//! The Jukebox and the XRC, magazines with 8.6 BLK for both, and every part that is made for them. Weights are from
//! docs/research/2026-12-28-jukebox-and-xrc.md.

use super::rifles::{part, rifle};
use super::{Loads, PLAIN, Size, Thing};

const SILVER: [u8; 3] = [132, 135, 137];
const GREEN: [u8; 3] = [76, 90, 66];
const BLACK: [u8; 3] = [54, 56, 60];
const GREY: [u8; 3] = [88, 92, 98];
const VIOLET: [u8; 3] = [96, 70, 140];
const COPPER: [u8; 3] = [170, 84, 60];

/// What feeds each of them: its own magazine and that of the Mk7, with what the barrels fire. `magazines.rs` makes
/// those of its own.
const JUKEBOX_MAGAZINES: &[&str] = &[
    "placeholder:jukebox_magazine_8_6_blk_subsonic",
    "placeholder:jukebox_magazine_8_6_blk_copper",
    "placeholder:mk7_magazine_8_6_blk_subsonic",
    "placeholder:mk7_magazine_8_6_blk_copper",
];
const XRC_MAGAZINES: &[&str] = &[
    "placeholder:xrc_magazine_8_6_blk_subsonic",
    "placeholder:xrc_magazine_8_6_blk_copper",
    "placeholder:xrc_magazine_7_62",
    "placeholder:xrc_magazine_7_62_match",
    "placeholder:xrc_magazine_7_62_armour_piercing",
    "placeholder:xrc_magazine_7_62_subsonic",
    "placeholder:xrc_magazine_7_62_tracer",
    "placeholder:mk7_magazine_8_6_blk_subsonic",
    "placeholder:mk7_magazine_8_6_blk_copper",
    "placeholder:mk7_magazine_7_62",
    "placeholder:mk7_magazine_7_62_match",
    "placeholder:mk7_magazine_7_62_armour_piercing",
    "placeholder:mk7_magazine_7_62_subsonic",
    "placeholder:mk7_magazine_7_62_tracer",
];

pub(super) const THINGS: &[Thing] = &[
    Thing {
        size: Size::new(4, 2),
        fed_by: JUKEBOX_MAGAZINES,
        ..rifle(
            "placeholder:jukebox",
            "Jukebox",
            1355,
            SILVER,
            "weapons/jukebox",
        )
    },
    Thing {
        fed_by: XRC_MAGAZINES,
        ..rifle("placeholder:xrc", "XRC", 2130, GREEN, "weapons/xrc")
    },
    Thing {
        id: "placeholder:mk7_magazine_8_6_blk_subsonic",
        name: "Mk7 magazine, 8.6 BLK subsonic",
        short: "8.6",
        grams: 790,
        color: VIOLET,
        model: Some("magazines/mk7_magazine"),
        size: Size::new(1, 2),
        loads: Some(Loads::Magazine(
            "core:mk7_magazine",
            "core:8_6_blk_subsonic",
        )),
        ..PLAIN
    },
    Thing {
        id: "placeholder:mk7_magazine_8_6_blk_copper",
        name: "Mk7 magazine, 8.6 BLK copper",
        short: "Cppr",
        grams: 710,
        color: COPPER,
        model: Some("magazines/mk7_magazine"),
        size: Size::new(1, 2),
        loads: Some(Loads::Magazine("core:mk7_magazine", "core:8_6_blk_copper")),
        ..PLAIN
    },
    part(
        "placeholder:jukebox_barrel",
        ["Jukebox barrel", "8.6"],
        700,
        SILVER,
        3,
        "items/jukebox_barrel",
    ),
    part(
        "placeholder:jukebox_long_barrel",
        ["Jukebox long barrel", "8.6"],
        860,
        SILVER,
        4,
        "items/jukebox_long_barrel",
    ),
    part(
        "placeholder:jukebox_stock",
        ["Jukebox stock", "Stck"],
        260,
        BLACK,
        2,
        "items/jukebox_stock",
    ),
    part(
        "placeholder:reptile_grip",
        ["Reptile grip", "Grip"],
        90,
        BLACK,
        1,
        "items/reptile_grip",
    ),
    part(
        "placeholder:sherry_bomb",
        ["Sherry bomb", "Brk"],
        90,
        SILVER,
        1,
        "items/sherry_bomb",
    ),
    part(
        "placeholder:sherry_bomb_xrc",
        ["Sherry bomb XRC", "Brk"],
        90,
        GREY,
        1,
        "items/sherry_bomb_xrc",
    ),
    part(
        "placeholder:pork_shop",
        ["Pork shop", "Can"],
        340,
        BLACK,
        2,
        "items/pork_shop",
    ),
    part(
        "placeholder:xrc_barrel",
        ["XRC barrel", "8.6"],
        1300,
        BLACK,
        4,
        "items/xrc_barrel",
    ),
    part(
        "placeholder:xrc_stub",
        ["XRC stub", "8.6"],
        900,
        BLACK,
        2,
        "items/xrc_stub",
    ),
    part(
        "placeholder:xrc_7_62_barrel",
        ["XRC 7.62 NATO barrel", "7.62"],
        1320,
        GREY,
        4,
        "items/xrc_7_62_barrel",
    ),
    part(
        "placeholder:xrc_7_62_long_barrel",
        ["XRC 7.62 NATO long barrel", "7.62"],
        1500,
        GREY,
        5,
        "items/xrc_7_62_long_barrel",
    ),
    part(
        "placeholder:xrc_stock",
        ["XRC stock", "Stck"],
        480,
        BLACK,
        3,
        "items/xrc_stock",
    ),
    part(
        "placeholder:xrc_trigger",
        ["XRC trigger", "Trg"],
        90,
        BLACK,
        1,
        "items/xrc_trigger",
    ),
    part(
        "placeholder:straight_answer",
        ["Straight answer", "Trg"],
        90,
        GREY,
        1,
        "items/straight_answer",
    ),
];
