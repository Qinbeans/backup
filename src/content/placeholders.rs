//! Stand-ins for the things that content packs will bring. Everything about them is in this
//! file, so that it can be deleted when they do. Their sizes come from docs/GAME.md, except
//! those of the backpack and what it holds.

mod dna;
mod eight_six;
mod explosives;
mod filled;
mod headgear;
mod k_rifles;
mod labels;
mod launchers;
mod long_rifles;
mod magazines;
mod night;
mod nine_by_39;
mod papers;
pub(super) mod places;
mod quiet;
mod rifles;
mod rounds;
mod scopes;
mod shotguns;
mod swung;
mod tracers;
mod versions;

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail, ensure};
use backup_sim::stash::{
    Catalogue, Denied, Grid, Id, Item, Kind, Mount, Place, Rounds, Size, Slot, Stash, Worn,
};

use super::kit::Gun;
use super::models::Shape;
use super::pack;
use crate::logging::events;

pub use explosives::{
    count as count_grenades, grenade, grenade_rules, grenades, grenades_of, is_heavy,
};
pub use launchers::{bursting, bursts_of};

/// The place for a magazine on every gun that takes any. It is not in the files of the guns, as
/// it follows from what feeds them.
pub const MAGAZINE: &str = "magazine";

/// The tiles everybody has at home at first. What is made at the workbench adds rows.
pub const STASH_SIZE: Size = Size::new(10, 13);
/// The most rows that anything can give.
pub const MOST_ROWS: u8 = 40;

struct Thing {
    id: &'static str,
    name: &'static str,
    /// For where the name does not fit.
    short: &'static str,
    color: [u8; 3],
    /// Its folder in the core pack, if it has been modelled.
    model: Option<&'static str>,
    /// What it weighs: guns without a magazine, and shells as many as lie on a tile.
    grams: u32,
    size: Size,
    worn: Option<Worn>,
    holds: Option<Size>,
    /// The kinds that feed it, the usual one first.
    fed_by: &'static [&'static str],
    /// Its id in the core pack, if guns are loaded with it.
    loads: Option<Loads>,
    /// Where each lies in a stash with everything.
    starts: &'static [(u8, u8)],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loads {
    /// The magazine, and the round that it is loaded with.
    Magazine(&'static str, &'static str),
    /// Loose ones.
    Rounds(&'static str),
}

const PLAIN: Thing = Thing {
    id: "",
    name: "",
    short: "",
    color: [0; 3],
    model: None,
    grams: 0,
    size: Size::new(1, 1),
    worn: None,
    holds: None,
    fed_by: &[],
    loads: None,
    starts: &[],
};

/// What feeds a shotgun.
const SHELLS: &[&str] = &[
    "placeholder:00_buck",
    "placeholder:no_4_buck",
    "placeholder:slug",
    "placeholder:flechette",
];

const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:bandage",
        name: "Bandage",
        short: "Bnd",
        grams: 60,
        model: Some("items/bandage"),
        color: [150, 140, 116],
        starts: &[(0, 7), (1, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_magazine",
        name: "G9 magazine, ball",
        short: "Mag",
        grams: 260,
        color: [92, 98, 110],
        model: Some("magazines/g9_magazine"),
        loads: Some(Loads::Magazine("core:g9_magazine", "core:9mm")),
        starts: &[(2, 7), (3, 7), (4, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_magazine",
        name: "SMG9 magazine, ball",
        short: "Mag",
        grams: 500,
        color: [80, 92, 104],
        model: Some("magazines/smg9_magazine"),
        loads: Some(Loads::Magazine("core:smg9_magazine", "core:9mm")),
        size: Size::new(1, 2),
        starts: &[(8, 0), (9, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_magazine",
        name: "Saba magazine, 00 buck",
        short: "Mag",
        grams: 630,
        color: [88, 70, 58],
        model: Some("magazines/saba_magazine"),
        loads: Some(Loads::Magazine("core:saba_magazine", "core:00_buck")),
        size: Size::new(1, 2),
        starts: &[(8, 4), (9, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:00_buck",
        name: "00 buck",
        short: "00",
        grams: 950,
        color: [146, 52, 36],
        loads: Some(Loads::Rounds("core:00_buck")),
        starts: &[(5, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:medkit",
        name: "Medkit",
        short: "Med",
        grams: 800,
        model: Some("items/medkit"),
        color: [58, 112, 78],
        size: Size::new(2, 2),
        starts: &[(3, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:helmet",
        name: "Helmet",
        short: "Helm",
        grams: 1_300,
        color: [86, 96, 66],
        model: Some("items/helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        starts: &[(5, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:vest",
        name: "Vest",
        short: "Vest",
        grams: 3_500,
        color: [142, 64, 28],
        model: Some("items/vest"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        // Only found on others.
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:scrap",
        name: "Scrap",
        short: "Scr",
        grams: 600,
        color: [112, 74, 48],
        model: Some("items/scrap"),
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:wrench",
        name: "Wrench",
        short: "Wr",
        grams: 900,
        color: [96, 98, 100],
        model: Some("items/wrench"),
        size: Size::new(2, 1),
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:wiring",
        name: "Wiring",
        short: "Wire",
        grams: 300,
        color: [120, 84, 34],
        model: Some("items/wiring"),
        size: Size::new(2, 1),
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:nuts_and_bolts",
        name: "Nuts and bolts",
        short: "Nuts",
        grams: 450,
        color: [112, 110, 98],
        model: Some("items/nuts_and_bolts"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:welding_rods",
        name: "Welding rods",
        short: "Rods",
        grams: 1_000,
        color: [130, 116, 92],
        model: Some("items/welding_rods"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:cordless_drill",
        name: "Cordless drill",
        short: "Drl",
        grams: 1_700,
        color: [140, 72, 32],
        model: Some("items/cordless_drill"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:car_battery",
        name: "Car battery",
        short: "Batt",
        grams: 5_000,
        color: [104, 88, 40],
        model: Some("items/car_battery"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:antenna",
        name: "Antenna",
        short: "Ant",
        grams: 700,
        color: [112, 104, 92],
        model: Some("items/antenna"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:venison",
        name: "Venison",
        short: "Ven",
        grams: 4_000,
        color: [128, 40, 36],
        model: Some("items/venison"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:pickles",
        name: "Jar of pickles",
        short: "Jar",
        grams: 2_300,
        color: [88, 122, 40],
        model: Some("items/pickles"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9",
        name: "G9",
        short: "G9",
        grams: 280,
        color: [98, 92, 86],
        model: Some("weapons/g9"),
        size: Size::new(2, 1),
        worn: Some(Worn::Weapon),
        fed_by: &[
            "placeholder:g9_magazine",
            "placeholder:g9_magazine_hollow_point",
            "placeholder:g9_magazine_armour_piercing",
            "placeholder:g9_magazine_subsonic",
            "placeholder:g9_magazine_wl",
            "placeholder:g9_magazine_solenya",
            "placeholder:g9_magazine_solenya_light",
        ],
        starts: &[(5, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9",
        name: "SMG9",
        short: "SMG9",
        grams: 1_320,
        color: [70, 80, 88],
        model: Some("weapons/smg9"),
        size: Size::new(4, 2),
        worn: Some(Worn::Weapon),
        fed_by: &[
            "placeholder:smg9_magazine",
            "placeholder:smg9_magazine_hollow_point",
            "placeholder:smg9_magazine_armour_piercing",
            "placeholder:smg9_magazine_subsonic",
            "placeholder:smg9_magazine_wl",
            "placeholder:smg9_magazine_solenya",
            "placeholder:smg9_magazine_solenya_light",
        ],
        starts: &[(0, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard",
        name: "Bernard",
        short: "Bern",
        grams: 1_480,
        color: [116, 78, 46],
        model: Some("weapons/bernard"),
        size: Size::new(5, 2),
        worn: Some(Worn::Weapon),
        fed_by: SHELLS,
        starts: &[(0, 2)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:add",
        name: "ADD",
        short: "ADD",
        grams: 1_740,
        color: [116, 78, 46],
        model: Some("weapons/add"),
        size: Size::new(5, 2),
        worn: Some(Worn::Weapon),
        fed_by: SHELLS,
        starts: &[(0, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba",
        name: "Saba",
        short: "Saba",
        grams: 2_010,
        color: [84, 66, 56],
        model: Some("weapons/saba"),
        size: Size::new(5, 2),
        worn: Some(Worn::Weapon),
        fed_by: &[
            "placeholder:saba_magazine",
            "placeholder:saba_magazine_no_4_buck",
            "placeholder:saba_magazine_slug",
            "placeholder:saba_magazine_flechette",
        ],
        starts: &[(5, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:backpack",
        name: "Backpack",
        short: "Pack",
        grams: 1_200,
        color: [104, 88, 54],
        model: Some("items/backpack"),
        size: Size::new(3, 3),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(4, 5)),
        starts: &[(0, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:red_dot",
        name: "Red dot",
        short: "Dot",
        grams: 110,
        color: [120, 36, 32],
        model: Some("items/red_dot"),
        starts: &[(6, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:shell_holder",
        name: "Shell holder",
        short: "Hold",
        grams: 120,
        color: [96, 60, 44],
        model: Some("items/shell_holder"),
        size: Size::new(2, 1),
        starts: &[(7, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_irons",
        name: "Folding irons",
        short: "Iron",
        grams: 60,
        color: [70, 76, 80],
        model: Some("items/smg9_irons"),
        size: Size::new(2, 1),
        // They come with their gun.
        starts: &[],
        ..PLAIN
    },
    // What guns come with, cut from their own models.
    Thing {
        id: "placeholder:smg9_barrel",
        name: "SMG9 barrel",
        short: "Brl",
        grams: 350,
        color: [58, 60, 62],
        model: Some("items/smg9_barrel"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_handguard",
        name: "SMG9 handguard",
        short: "Grd",
        grams: 150,
        color: [58, 60, 62],
        model: Some("items/smg9_handguard"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_grip",
        name: "SMG9 grip",
        short: "Grip",
        grams: 100,
        color: [58, 60, 62],
        model: Some("items/smg9_grip"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_stock",
        name: "SMG9 stock",
        short: "Stck",
        grams: 300,
        color: [58, 60, 62],
        model: Some("items/smg9_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_trigger",
        name: "SMG9 trigger",
        short: "Trg",
        grams: 80,
        color: [58, 60, 62],
        model: Some("items/smg9_trigger"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_slide",
        name: "G9 slide",
        short: "Sld",
        grams: 300,
        color: [58, 60, 62],
        model: Some("items/g9_slide"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_barrel",
        name: "G9 barrel",
        short: "Brl",
        grams: 100,
        color: [58, 60, 62],
        model: Some("items/g9_barrel"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_trigger",
        name: "G9 trigger",
        short: "Trg",
        grams: 20,
        color: [58, 60, 62],
        model: Some("items/g9_trigger"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_barrel",
        name: "Saba barrel",
        short: "Brl",
        grams: 700,
        color: [58, 60, 62],
        model: Some("items/saba_barrel"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_handguard",
        name: "Saba handguard",
        short: "Grd",
        grams: 250,
        color: [58, 60, 62],
        model: Some("items/saba_handguard"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_grip",
        name: "Saba grip",
        short: "Grip",
        grams: 110,
        color: [58, 60, 62],
        model: Some("items/saba_grip"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_stock",
        name: "Saba stock",
        short: "Stck",
        grams: 450,
        color: [58, 60, 62],
        model: Some("items/saba_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_trigger",
        name: "Saba trigger",
        short: "Trg",
        grams: 80,
        color: [58, 60, 62],
        model: Some("items/saba_trigger"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_barrel",
        name: "Bernard barrel",
        short: "Brl",
        grams: 900,
        color: [58, 60, 62],
        model: Some("items/bernard_barrel"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_pump",
        name: "Bernard pump",
        short: "Pump",
        grams: 220,
        color: [58, 60, 62],
        model: Some("items/bernard_pump"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_grip",
        name: "Bernard grip",
        short: "Grip",
        grams: 130,
        color: [58, 60, 62],
        model: Some("items/bernard_grip"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_stock",
        name: "Bernard stock",
        short: "Stck",
        grams: 480,
        color: [58, 60, 62],
        model: Some("items/bernard_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_sight",
        name: "Bernard sight",
        short: "Sght",
        grams: 30,
        color: [58, 60, 62],
        model: Some("items/bernard_sight"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_trigger",
        name: "Bernard trigger",
        short: "Trg",
        grams: 60,
        color: [58, 60, 62],
        model: Some("items/bernard_trigger"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_barrel",
        name: "ADD barrel",
        short: "Brl",
        grams: 950,
        color: [58, 60, 62],
        model: Some("items/add_barrel"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_shield",
        name: "ADD shield",
        short: "Shld",
        grams: 180,
        color: [58, 60, 62],
        model: Some("items/add_shield"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_pump",
        name: "ADD pump",
        short: "Pump",
        grams: 350,
        color: [58, 60, 62],
        model: Some("items/add_pump"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_grip",
        name: "ADD grip",
        short: "Grip",
        grams: 400,
        color: [58, 60, 62],
        model: Some("items/add_grip"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_stock",
        name: "ADD stock",
        short: "Stck",
        grams: 520,
        color: [58, 60, 62],
        model: Some("items/add_stock"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_trigger",
        name: "ADD trigger",
        short: "Trg",
        grams: 60,
        color: [58, 60, 62],
        model: Some("items/add_trigger"),
        size: Size::new(1, 1),
        ..PLAIN
    },
    // Only found on raiders.
    Thing {
        id: "placeholder:long_shroud",
        name: "Long shroud",
        short: "Shrd",
        grams: 250,
        color: [58, 60, 62],
        model: Some("items/long_shroud"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:short_shroud",
        name: "Short shroud",
        short: "Shrd",
        grams: 150,
        color: [58, 60, 62],
        model: Some("items/short_shroud"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:long_pipe",
        name: "Long pipe",
        short: "Pipe",
        grams: 450,
        color: [66, 66, 70],
        model: Some("items/long_pipe"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:stub_pipe",
        name: "Stub pipe",
        short: "Pipe",
        grams: 200,
        color: [66, 66, 70],
        model: Some("items/stub_pipe"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hush_can",
        name: "Hush can",
        short: "Hush",
        grams: 450,
        color: [48, 48, 50],
        model: Some("items/hush_can"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:cheeky_stock",
        name: "Cheeky stock",
        short: "Stck",
        grams: 350,
        color: [74, 72, 60],
        model: Some("items/cheeky_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:trombone_stock",
        name: "Trombone stock",
        short: "Stck",
        grams: 280,
        color: [62, 64, 66],
        model: Some("items/trombone_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoagie_grip",
        name: "Hoagie grip",
        short: "Grip",
        grams: 90,
        color: [60, 58, 54],
        model: Some("items/hoagie_grip"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:skinny_grip",
        name: "Skinny grip",
        short: "Grip",
        grams: 70,
        color: [60, 58, 54],
        model: Some("items/skinny_grip"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:timmy_trigger",
        name: "Timmy trigger",
        short: "Trig",
        grams: 30,
        color: [150, 120, 50],
        model: Some("items/timmy_trigger"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:big_mouth_funnel",
        name: "Big mouth funnel",
        short: "Funl",
        grams: 60,
        color: [70, 70, 74],
        model: Some("items/big_mouth_funnel"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:em_lock_short_rail",
        name: "Em-lock short rail",
        short: "EmS",
        grams: 35,
        color: [44, 44, 48],
        model: Some("items/em_lock_short_rail"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:em_lock_long_rail",
        name: "Em-lock long rail",
        short: "EmL",
        grams: 64,
        color: [44, 44, 48],
        model: Some("items/em_lock_long_rail"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:keymood_short_rail",
        name: "Keymood short rail",
        short: "KyS",
        grams: 26,
        color: [44, 44, 48],
        model: Some("items/keymood_short_rail"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:keymood_long_rail",
        name: "Keymood long rail",
        short: "KyL",
        grams: 48,
        color: [44, 44, 48],
        model: Some("items/keymood_long_rail"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:slanted_foregrip",
        name: "Slanted foregrip",
        short: "Fore",
        grams: 80,
        color: [60, 62, 60],
        model: Some("items/slanted_foregrip"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:finger_stop",
        name: "Finger stop",
        short: "Stop",
        grams: 30,
        color: [60, 62, 60],
        model: Some("items/finger_stop"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:leaning_tower",
        name: "Leaning tower",
        short: "Lean",
        grams: 170,
        color: [42, 43, 45],
        model: Some("items/leaning_tower"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:crooked_stub",
        name: "Crooked stub",
        short: "Stub",
        grams: 110,
        color: [106, 90, 74],
        model: Some("items/crooked_stub"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:side_eye",
        name: "Side eye",
        short: "Side",
        grams: 85,
        color: [42, 43, 45],
        model: Some("items/side_eye"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:eyeotek_g30",
        name: "Eyeotek G30",
        short: "G30",
        grams: 320,
        color: [48, 50, 52],
        model: Some("items/eyeotek_g30"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:apollo_micro_d3x",
        name: "Apollo Micro-D3X",
        short: "D3X",
        grams: 240,
        color: [42, 43, 45],
        model: Some("items/apollo_micro_d3x"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:plan_b_irons",
        name: "Plan B irons",
        short: "PlnB",
        grams: 80,
        color: [42, 43, 45],
        model: Some("items/plan_b_irons"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:shurfire_torch",
        name: "Shurfire torch",
        short: "Trch",
        grams: 130,
        color: [90, 90, 80],
        model: Some("items/shurfire_torch"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:lazer_box",
        name: "Lazer box",
        short: "Lazr",
        grams: 200,
        color: [110, 60, 50],
        model: Some("items/lazer_box"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:eyeotek_holo",
        name: "Eyeotek holo",
        short: "Holo",
        grams: 300,
        color: [80, 78, 66],
        model: Some("items/eyeotek_holo"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:maelstrom_sparq",
        name: "Maelstrom sparq",
        short: "Sprq",
        grams: 170,
        color: [60, 60, 64],
        model: Some("items/maelstrom_sparq"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:maelstrom_venim",
        name: "Maelstrom venim",
        short: "Venm",
        grams: 45,
        color: [58, 60, 62],
        model: Some("items/maelstrom_venim"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:maelstrom_hughie",
        name: "Maelstrom hughie",
        short: "Hugh",
        grams: 330,
        color: [70, 70, 66],
        model: Some("items/maelstrom_hughie"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_brake",
        name: "Saba brake",
        short: "Brk",
        grams: 150,
        color: [52, 52, 56],
        model: Some("items/saba_brake"),
        starts: &[(7, 6)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_pipe",
        name: "Saba long pipe",
        short: "Pipe",
        grams: 1_100,
        color: [66, 66, 70],
        model: Some("items/saba_pipe"),
        size: Size::new(3, 1),
        starts: &[(0, 12)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_rail_guard",
        name: "Saba rail guard",
        short: "Rail",
        grams: 350,
        color: [58, 60, 62],
        model: Some("items/saba_rail_guard"),
        size: Size::new(2, 1),
        starts: &[(3, 12)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:plate_carrier",
        name: "Plate carrier",
        short: "Plat",
        grams: 1_800,
        color: [84, 82, 62],
        model: Some("items/plate_carrier"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        holds: Some(Size::new(2, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:slick_carrier",
        name: "Slick carrier",
        short: "Slik",
        grams: 800,
        color: [64, 68, 70],
        model: Some("items/slick_carrier"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        holds: Some(Size::new(2, 1)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:assault_carrier",
        name: "Assault carrier",
        short: "Aslt",
        grams: 4_500,
        color: [92, 96, 66],
        model: Some("items/assault_carrier"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        holds: Some(Size::new(3, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:solenya_vest",
        name: "Solenya vest",
        short: "SAV",
        grams: 7_500,
        color: [74, 82, 58],
        model: Some("items/solenya_vest"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        holds: Some(Size::new(3, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:small_vest",
        name: "Small vest",
        short: "Vest",
        grams: 300,
        color: [104, 98, 78],
        model: Some("items/small_vest"),
        size: Size::new(2, 2),
        worn: Some(Worn::Vest),
        holds: Some(Size::new(2, 1)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:chest_rig",
        name: "Chest rig",
        short: "Rig",
        grams: 700,
        color: [118, 102, 68],
        model: Some("items/chest_rig"),
        size: Size::new(2, 2),
        worn: Some(Worn::Vest),
        holds: Some(Size::new(3, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:soft_sleeves",
        name: "Soft sleeves",
        short: "SSlv",
        grams: 800,
        color: [78, 82, 66],
        model: Some("items/soft_sleeves"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:heavy_sleeves",
        name: "Heavy sleeves",
        short: "HSlv",
        grams: 2_200,
        color: [66, 70, 58],
        model: Some("items/heavy_sleeves"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:soft_skirt",
        name: "Soft skirt",
        short: "SSkt",
        grams: 1_000,
        color: [78, 82, 66],
        model: Some("items/soft_skirt"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:heavy_skirt",
        name: "Heavy skirt",
        short: "HSkt",
        grams: 2_800,
        color: [66, 70, 58],
        model: Some("items/heavy_skirt"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:level_ii_insert",
        name: "Level II insert",
        short: "II",
        grams: 450,
        color: [92, 104, 128],
        model: Some("items/level_ii_insert"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:level_iiia_insert",
        name: "Level IIIA insert",
        short: "IIIA",
        grams: 600,
        color: [66, 74, 96],
        model: Some("items/level_iiia_insert"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:level_iii_plate",
        name: "Level III plate",
        short: "III",
        grams: 2_500,
        color: [104, 100, 82],
        model: Some("items/level_iii_plate"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:level_iii_plus_plate",
        name: "Level III+ plate",
        short: "III+",
        grams: 2_900,
        color: [92, 72, 54],
        model: Some("items/level_iii_plus_plate"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:level_iv_plate",
        name: "Level IV plate",
        short: "IV",
        grams: 3_200,
        color: [56, 58, 54],
        model: Some("items/level_iv_plate"),
        size: Size::new(2, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:sling_bag",
        name: "Sling bag",
        short: "Slng",
        grams: 500,
        color: [74, 80, 88],
        model: Some("items/sling_bag"),
        size: Size::new(2, 2),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(3, 3)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:day_pack",
        name: "Day pack",
        short: "Day",
        grams: 800,
        color: [120, 62, 40],
        model: Some("items/day_pack"),
        size: Size::new(2, 3),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(4, 4)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hiking_pack",
        name: "Hiking pack",
        short: "Hike",
        grams: 2_100,
        color: [52, 92, 96],
        model: Some("items/hiking_pack"),
        size: Size::new(3, 4),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(5, 5)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:rucksack",
        name: "Rucksack",
        short: "Ruck",
        grams: 3_000,
        color: [84, 92, 60],
        model: Some("items/rucksack"),
        size: Size::new(3, 4),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(5, 6)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:expedition_pack",
        name: "Expedition pack",
        short: "Expd",
        grams: 3_750,
        color: [112, 86, 40],
        model: Some("items/expedition_pack"),
        size: Size::new(4, 5),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(5, 10)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:tin",
        name: "Tin",
        short: "Tin",
        grams: 200,
        color: [150, 52, 44],
        model: Some("items/tin"),
        size: Size::new(1, 2),
        worn: Some(Worn::Container),
        holds: Some(Size::new(1, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:lockbox",
        name: "Lockbox",
        short: "Lock",
        grams: 1_400,
        color: [70, 92, 120],
        model: Some("items/lockbox"),
        size: Size::new(2, 2),
        worn: Some(Worn::Container),
        holds: Some(Size::new(2, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:strongbox",
        name: "Strongbox",
        short: "Strg",
        grams: 3_200,
        color: [92, 98, 92],
        model: Some("items/strongbox"),
        size: Size::new(3, 2),
        worn: Some(Worn::Container),
        holds: Some(Size::new(3, 2)),
        ..PLAIN
    },
    Thing {
        id: "placeholder:combat_helmet",
        name: "Combat helmet",
        short: "Helm",
        grams: 1_500,
        color: [80, 82, 64],
        model: Some("items/combat_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hard_hat",
        name: "Hard hat",
        short: "Hat",
        grams: 400,
        color: [190, 150, 50],
        model: Some("items/hard_hat"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:work_gloves",
        name: "Work gloves",
        short: "Glov",
        grams: 180,
        color: [104, 84, 54],
        model: Some("items/work_gloves"),
        size: Size::new(2, 2),
        worn: Some(Worn::Gloves),
        ..PLAIN
    },
    Thing {
        id: "placeholder:dark_gloves",
        name: "Dark gloves",
        short: "Glov",
        grams: 140,
        color: [56, 58, 62],
        model: Some("items/dark_gloves"),
        size: Size::new(2, 2),
        worn: Some(Worn::Gloves),
        ..PLAIN
    },
    Thing {
        id: "placeholder:heavy_helmet",
        name: "Heavy helmet",
        short: "Helm",
        grams: 3_600,
        color: [70, 76, 72],
        model: Some("items/heavy_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:padded_jacket",
        name: "Padded jacket",
        short: "Jckt",
        grams: 1_800,
        color: [92, 72, 52],
        model: Some("items/padded_jacket"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:soft_vest",
        name: "Soft vest",
        short: "Vest",
        grams: 2_700,
        color: [70, 90, 130],
        model: Some("items/soft_vest"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:heavy_suit",
        name: "Heavy suit",
        short: "Suit",
        grams: 16_000,
        color: [62, 70, 48],
        model: Some("items/heavy_suit"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:breaker_plate",
        name: "Breaker plate",
        short: "BrPl",
        grams: 9_500,
        color: [108, 110, 108],
        model: Some("items/breaker_plate"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:gunner_coat",
        name: "Gunner coat",
        short: "Coat",
        grams: 7_500,
        color: [82, 88, 64],
        model: Some("items/gunner_coat"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:gunner_helmet",
        name: "Gunner helmet",
        short: "Pot",
        grams: 3_900,
        color: [92, 98, 84],
        model: Some("items/gunner_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:steel_apron",
        name: "Steel apron",
        short: "Aprn",
        grams: 12_000,
        color: [88, 96, 100],
        model: Some("items/steel_apron"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:fur_hat",
        name: "Fur hat",
        short: "Fur",
        grams: 450,
        color: [62, 50, 40],
        model: Some("items/fur_hat"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:leather_apron",
        name: "Leather apron",
        short: "Lthr",
        grams: 5_200,
        color: [112, 76, 48],
        model: Some("items/leather_apron"),
        size: Size::new(3, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:welding_mask",
        name: "Welding mask",
        short: "Mask",
        grams: 1_600,
        color: [92, 96, 98],
        model: Some("items/welding_mask"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_magazine_hollow_point",
        name: "G9 magazine, hollow point",
        short: "HP",
        grams: 260,
        color: [152, 100, 56],
        model: Some("magazines/g9_magazine"),
        loads: Some(Loads::Magazine("core:g9_magazine", "core:9mm_hollow_point")),
        starts: &[(0, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_magazine_armour_piercing",
        name: "G9 magazine, armour piercing",
        short: "AP",
        grams: 260,
        color: [132, 40, 40],
        model: Some("magazines/g9_magazine"),
        loads: Some(Loads::Magazine(
            "core:g9_magazine",
            "core:9mm_armour_piercing",
        )),
        starts: &[(1, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_magazine_subsonic",
        name: "G9 magazine, subsonic",
        short: "Sub",
        grams: 290,
        color: [92, 66, 124],
        model: Some("magazines/g9_magazine"),
        loads: Some(Loads::Magazine("core:g9_magazine", "core:9mm_subsonic")),
        starts: &[(2, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_magazine_hollow_point",
        name: "SMG9 magazine, hollow point",
        short: "HP",
        grams: 500,
        color: [152, 100, 56],
        model: Some("magazines/smg9_magazine"),
        loads: Some(Loads::Magazine(
            "core:smg9_magazine",
            "core:9mm_hollow_point",
        )),
        size: Size::new(1, 2),
        starts: &[(3, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_magazine_armour_piercing",
        name: "SMG9 magazine, armour piercing",
        short: "AP",
        grams: 500,
        color: [132, 40, 40],
        model: Some("magazines/smg9_magazine"),
        loads: Some(Loads::Magazine(
            "core:smg9_magazine",
            "core:9mm_armour_piercing",
        )),
        size: Size::new(1, 2),
        starts: &[(4, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_magazine_subsonic",
        name: "SMG9 magazine, subsonic",
        short: "Sub",
        grams: 560,
        color: [92, 66, 124],
        model: Some("magazines/smg9_magazine"),
        loads: Some(Loads::Magazine("core:smg9_magazine", "core:9mm_subsonic")),
        size: Size::new(1, 2),
        starts: &[(9, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:9mm",
        name: "9 mm ball",
        short: "9mm",
        grams: 600,
        color: [92, 98, 110],
        loads: Some(Loads::Rounds("core:9mm")),
        starts: &[(5, 9)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:9mm_hollow_point",
        name: "9 mm hollow point",
        short: "HP",
        grams: 600,
        color: [152, 100, 56],
        loads: Some(Loads::Rounds("core:9mm_hollow_point")),
        starts: &[(6, 9)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:9mm_armour_piercing",
        name: "9 mm armour piercing",
        short: "AP",
        grams: 600,
        color: [132, 40, 40],
        loads: Some(Loads::Rounds("core:9mm_armour_piercing")),
        starts: &[(7, 9)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:9mm_subsonic",
        name: "9 mm subsonic",
        short: "Sub",
        grams: 700,
        color: [92, 66, 124],
        loads: Some(Loads::Rounds("core:9mm_subsonic")),
        starts: &[(8, 9)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:no_4_buck",
        name: "No. 4 buck",
        short: "#4",
        grams: 950,
        color: [62, 108, 60],
        loads: Some(Loads::Rounds("core:no_4_buck")),
        starts: &[(5, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:slug",
        name: "Slug",
        short: "Slug",
        grams: 850,
        color: [156, 132, 48],
        loads: Some(Loads::Rounds("core:slug")),
        starts: &[(6, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:flechette",
        name: "Flechette",
        short: "Flch",
        grams: 750,
        color: [56, 76, 140],
        loads: Some(Loads::Rounds("core:flechette")),
        starts: &[(7, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_magazine_no_4_buck",
        name: "Saba magazine, No. 4 buck",
        short: "#4",
        grams: 630,
        color: [62, 108, 60],
        model: Some("magazines/saba_magazine"),
        loads: Some(Loads::Magazine("core:saba_magazine", "core:no_4_buck")),
        size: Size::new(1, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_magazine_slug",
        name: "Saba magazine, slug",
        short: "Slug",
        grams: 590,
        color: [156, 132, 48],
        model: Some("magazines/saba_magazine"),
        loads: Some(Loads::Magazine("core:saba_magazine", "core:slug")),
        size: Size::new(1, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_magazine_flechette",
        name: "Saba magazine, flechette",
        short: "Flch",
        grams: 550,
        color: [56, 76, 140],
        model: Some("magazines/saba_magazine"),
        loads: Some(Loads::Magazine("core:saba_magazine", "core:flechette")),
        size: Size::new(1, 2),
        ..PLAIN
    },
    Thing {
        id: "placeholder:5_56",
        name: "5.56 ball",
        short: "5.56",
        grams: 470,
        color: [92, 98, 110],
        loads: Some(Loads::Rounds("core:5_56")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:5_56_green_tip",
        name: "5.56 green tip",
        short: "Grn",
        grams: 490,
        color: [62, 108, 60],
        loads: Some(Loads::Rounds("core:5_56_green_tip")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:5_56_armour_piercing",
        name: "5.56 armour piercing",
        short: "AP",
        grams: 470,
        color: [132, 40, 40],
        loads: Some(Loads::Rounds("core:5_56_armour_piercing")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:5_56_open_tip",
        name: "5.56 open tip",
        short: "OT",
        grams: 530,
        color: [152, 100, 56],
        loads: Some(Loads::Rounds("core:5_56_open_tip")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:300_blk",
        name: "300 BLK ball",
        short: "300",
        grams: 620,
        color: [120, 84, 58],
        loads: Some(Loads::Rounds("core:300_blk")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:300_blk_copper",
        name: "300 BLK copper",
        short: "Cop",
        grams: 580,
        color: [150, 78, 58],
        loads: Some(Loads::Rounds("core:300_blk_copper")),
        ..PLAIN
    },
    Thing {
        id: "placeholder:300_blk_subsonic",
        name: "300 BLK subsonic",
        short: "Sub",
        grams: 850,
        color: [96, 70, 140],
        loads: Some(Loads::Rounds("core:300_blk_subsonic")),
        ..PLAIN
    },
];

fn things() -> impl Iterator<Item = &'static Thing> {
    base().chain(magazines::things())
}

/// All that are written down one by one.
fn base() -> impl Iterator<Item = &'static Thing> {
    let packs = [
        THINGS,
        rifles::THINGS,
        dna::THINGS,
        eight_six::THINGS,
        explosives::THINGS,
        launchers::THINGS,
        swung::THINGS,
        long_rifles::THINGS,
        nine_by_39::THINGS,
        night::THINGS,
        headgear::THINGS,
        k_rifles::THINGS,
        rounds::THINGS,
        filled::THINGS,
        quiet::THINGS,
        shotguns::THINGS,
        tracers::THINGS,
        scopes::THINGS,
        versions::THINGS,
        papers::THINGS,
    ];
    packs.into_iter().flatten()
}

/// What feeds a gun: first what it names, and then the same rounds in larger and smaller magazines.
fn feeds(gun: &Thing) -> Vec<&'static str> {
    let others = gun.fed_by.iter().copied().flat_map(magazines::sizes_of);
    let others = others.filter(|other| !gun.fed_by.contains(other));
    gun.fed_by.iter().copied().chain(others).collect()
}

/// What a gun without anything on it weighs, or something that goes on one, by its folder in the
/// core pack.
pub fn grams(model: &str) -> u32 {
    let mut things = things();
    let found = things.find(|thing| thing.model == Some(model));
    found.map_or(0, |thing| thing.grams)
}

fn thing(kind: &str) -> Option<&'static Thing> {
    things().find(|thing| thing.id == kind)
}

/// The kind of what the core pack calls `core:<name>`, for things that are fitted to guns.
fn fitted_kind(id: &str) -> Result<&'static str> {
    let folder = pack::Item::folder(id)?;
    let thing = things().find(|thing| thing.model == Some(&folder));
    Ok(thing.with_context(|| format!("nobody can own {id}"))?.id)
}

/// The kind of what the core pack calls `core:<name>`.
pub fn kind(id: &str) -> Result<&'static str> {
    let name = id.strip_prefix("core:").unwrap_or(id);
    let thing = things().find(|thing| thing.id.strip_prefix("placeholder:") == Some(name));
    Ok(thing.with_context(|| format!("nobody can own {id}"))?.id)
}

/// A gun with what it comes with.
pub fn new_gun(folder: &'static str) -> Result<Gun> {
    let own = pack::Weapon::load(folder)?.comes_with;
    own.iter().try_fold(Gun::bare(folder), |gun, (place, id)| {
        let model = looks(fitted_kind(id)?).model;
        Ok(gun.with(place, model.context("it has no model")?))
    })
}

/// What the core pack calls `core:<name>`, if it is a gun: as it comes, but with these things
/// where it says.
pub fn gun(id: &str, fitted: &BTreeMap<String, String>) -> Result<Option<Gun>> {
    let own = thing(kind(id)?).filter(|thing| thing.worn == Some(Worn::Weapon));
    let Some(folder) = own.and_then(|thing| thing.model) else {
        ensure!(fitted.is_empty(), "nothing can be on {id}");
        return Ok(None);
    };
    let places = pack::Weapon::load(folder)?.places;
    let mut gun = new_gun(folder)?;
    for (place, on) in fitted {
        let takes = places.get(place).is_some_and(|takes| takes.contains(on));
        ensure!(takes, "{on} does not go on {place} of {id}");
        let model = looks(fitted_kind(on)?).model;
        gun = gun.with(place, model.context("it has no model")?);
    }
    Ok(Some(gun))
}

/// The folder of everything that is worn on the back.
#[cfg(test)]
pub fn bags() -> std::collections::BTreeSet<&'static str> {
    let worn = things().filter(|thing| thing.worn == Some(Worn::Backpack));
    worn.filter_map(|thing| thing.model).collect()
}

/// What the core pack calls by this folder, if somebody can own it.
pub fn folder(name: &str) -> Option<&'static str> {
    things()
        .filter_map(|thing| thing.model)
        .find(|model| *model == name)
}

/// The gun in this folder with these on it, by theirs. What does not go there is left out. None if there
/// is no such gun.
pub fn gun_with<'a>(
    name: &str,
    fitted: impl Iterator<Item = (&'a str, &'a str)>,
    flipped: bool,
) -> Option<Gun> {
    let is_gun = |thing: &&Thing| thing.worn == Some(Worn::Weapon) && thing.model == Some(name);
    let own = things().find(is_gun)?.model?;
    let places = pack::Weapon::load(own).ok()?.places;
    let mut gun = Gun::bare(own);
    for (place, on) in fitted {
        let takes = places.get(place).into_iter().flatten();
        let goes = takes.into_iter().find(|id| {
            let folder = pack::Item::folder(id);
            folder.is_ok_and(|folder| folder == on)
        });
        if let Some(on) = goes.and_then(|_| folder(on)) {
            gun = gun.with(place, on);
        }
    }
    Some(Gun { flipped, ..gun })
}

/// The file of a weapon.
fn weapon(thing: &Thing) -> Result<Option<pack::Weapon>> {
    let folder = thing.model.filter(|_| thing.worn == Some(Worn::Weapon));
    folder.map(pack::Weapon::load).transpose()
}

/// The file of something that can be fitted to a weapon, or worn.
fn part(thing: &Thing) -> Result<Option<pack::Item>> {
    let folder = thing.model.filter(|folder| folder.starts_with("items/"));
    folder.map(pack::Item::load).transpose()
}

/// The only calibres that it goes with: a magazine with that of the rounds in it.
fn suits(thing: &Thing) -> Result<Vec<String>> {
    Ok(match thing.loads {
        Some(Loads::Magazine(id, round)) => {
            let calibre = pack::Ammo::load(round)?.calibre;
            let fits = pack::Magazine::load(id)?.calibres.contains(&calibre);
            ensure!(fits, "{round} does not go into {id}");
            vec![calibre]
        }
        Some(Loads::Rounds(_)) => Vec::new(),
        None => part(thing)?.map_or_else(Vec::new, |part| part.calibres),
    })
}

/// How many rounds it is or holds comes from the core pack.
fn rounds(thing: &Thing) -> Result<Option<Rounds>> {
    let stack = |id| Ok::<_, anyhow::Error>(pack::Ammo::load(id)?.stack);
    Ok(match thing.loads {
        None => None,
        Some(Loads::Rounds(id)) => Some(Rounds::Loose { most: stack(id)? }),
        Some(Loads::Magazine(id, round)) => {
            let of = kind(round)?;
            let holds = u16::from(pack::Magazine::load(id)?.holds);
            // What is left of its weight without them.
            let each = things().find(|t| t.id == of).map_or(0, |t| t.grams);
            let all = each * u32::from(holds) / u32::from(stack(round)?);
            Some(Rounds::Magazine {
                holds,
                of: of.into(),
                family: id.into(),
                empty: thing.grams.saturating_sub(all),
            })
        }
    })
}

/// What the pack says of a thing: what a new one costs, and its tags.
fn sheet(thing: &Thing) -> Result<(u32, Vec<String>)> {
    let of = |price, tags| Ok((price, tags));
    match (thing.loads, thing.model) {
        (Some(Loads::Magazine(id, _)), _) => {
            let magazine = pack::Magazine::load(id)?;
            of(magazine.price, magazine.tags)
        }
        (Some(Loads::Rounds(id)), _) => {
            let ammo = pack::Ammo::load(id)?;
            of(ammo.price, ammo.tags)
        }
        (None, Some(folder)) if thing.worn == Some(Worn::Weapon) => {
            let weapon = pack::Weapon::load(folder)?;
            of(weapon.price, weapon.tags)
        }
        // Loot without a model has its file under its own name.
        (None, folder) => {
            let name = thing.id.trim_start_matches("placeholder:");
            let folder = folder.map_or_else(|| format!("items/{name}"), str::to_owned);
            let item = pack::Item::load(&folder)?;
            of(item.price, item.tags)
        }
    }
}

/// Every kind that there is, with its tags.
pub fn tagged() -> Result<Vec<(&'static str, Vec<String>)>> {
    let all = things().map(|thing| Ok((thing.id, sheet(thing)?.1)));
    all.collect()
}

/// The places on guns, and what goes there, come from the core pack.
pub fn catalogue() -> Result<Catalogue> {
    let mut sheets = places::Sheets::default();
    let kinds = things().map(|thing| {
        let weapon = weapon(thing)?;
        let shape = weapon.as_ref().and(thing.model).map(Shape::load);
        let shape = shape.transpose()?;
        let calibre = match &weapon {
            Some(weapon) => weapon.swing.is_none().then(|| weapon.calibre.clone()),
            None => {
                let muzzle = part(thing)?.and_then(|part| part.muzzle);
                muzzle.map(|muzzle| muzzle.calibre()).transpose()?
            }
        };
        let sheet_of = part(thing)?.filter(|_| weapon.is_none());
        let lasts = sheet_of
            .as_ref()
            .and_then(|part| Some(part.armour?.holds()));
        let (places, needs, parts) = match weapon {
            Some(weapon) => (weapon.places, weapon.needs, weapon.parts),
            None => {
                let places = sheet_of.map(|part| part.places).unwrap_or_default();
                (places, Vec::new(), BTreeMap::new())
            }
        };
        let rails = shape
            .as_ref()
            .map(|shape| places::Sheets::rails(&places, shape));
        let rails = rails.transpose();
        let rails = rails.with_context(|| format!("the rails of {} are broken", thing.id))?;
        let on_rails = rails.as_ref().map_or(&[][..], |rails| &rails.all);
        let mounts = sheets.mounts(&places, shape.as_ref(), on_rails, &needs, &parts);
        let mounts = mounts.with_context(|| format!("{} is broken", thing.id))?;
        // First, so that it is there on the narrowest screen too.
        let magazine = usual_magazine(thing.id).map(|_| {
            let takes = feeds(thing).into_iter().map(Into::into);
            Mount::new(MAGAZINE, takes.collect())
        });
        let mounts: Vec<_> = magazine.into_iter().chain(mounts).collect();
        let kind = Kind {
            size: thing.size,
            flipped: flipped(thing, &mounts)?,
            folds: part(thing)?.is_some_and(|part| part.folds.is_some()),
            longer: part(thing)?.map_or(0, |part| part.longer),
            grams: thing.grams,
            price: sheet(thing)?.0,
            rounds: rounds(thing)?,
            lasts,
            worn: thing.worn,
            holds: thing.holds,
            fed_by: feeds(thing).into_iter().map(Into::into).collect(),
            shells: tube(thing)?,
            calibre,
            suits: suits(thing)?,
            mounts,
            rails: rails.unwrap_or_default().all,
            reach: match thing.model.filter(|folder| folder.starts_with("items/")) {
                Some(folder) => match super::models::bolted::reach(folder)? {
                    Some(holes) => Some(holes),
                    None => super::models::rails::reach(folder)?,
                },
                None => None,
            },
        };
        Ok((thing.id.into(), kind))
    });
    Ok(Catalogue::new(kinds.collect::<Result<Vec<_>>>()?))
}

/// How big a gun is with a stock on it that is set the other way, if one of them folds.
fn flipped(gun: &Thing, mounts: &[Mount]) -> Result<Option<Size>> {
    for kind in mounts.iter().flat_map(|mount| &mount.takes) {
        let part = thing(kind).map(part).transpose()?.flatten();
        if let Some(folds) = part.and_then(|part| part.folds) {
            let wide = gun.size.wide.saturating_add_signed(folds.longer);
            return Ok(Some(Size::new(wide, gun.size.high)));
        }
    }
    Ok(None)
}

/// The magazine that a gun comes with, if it takes any.
pub fn usual_magazine(gun: &str) -> Option<&'static str> {
    let first = thing(gun)?.fed_by.first()?;
    matches!(loads(first), Some(Loads::Magazine(..))).then_some(first)
}

/// The shells that a gun with a tube comes with.
pub fn usual_shell(gun: &str) -> Option<&'static str> {
    let first = thing(gun)?.fed_by.first()?;
    matches!(loads(first), Some(Loads::Rounds(_))).then_some(first)
}

/// What everybody starts with, and gets again when there is nothing left: a pistol, loaded, a
/// second magazine, a vest to carry it in, and a tin for what is not to be lost.
const FREE_KIT: [&str; 4] = [
    "placeholder:small_vest",
    "placeholder:g9",
    "placeholder:g9_magazine",
    "placeholder:tin",
];

/// Whether everybody gets one of these for nothing.
pub fn is_given_away(kind: &str) -> bool {
    FREE_KIT.contains(&kind)
}

pub fn first_stash(catalogue: &Catalogue) -> Result<Stash> {
    let mut stash = Stash::new(STASH_SIZE);
    hand_out(&mut stash, catalogue)?;
    Ok(stash)
}

/// Give the free kit to somebody. It is worn and in the pockets if there is room, or else in the
/// stash.
pub fn hand_out(stash: &mut Stash, catalogue: &Catalogue) -> Result<()> {
    for kind in FREE_KIT {
        // One is enough, and one that is worn may be better.
        let is_worn = [Slot::Vest, Slot::Container].into_iter().any(|slot| {
            let goes = thing(kind).is_some_and(|thing| thing.worn == Some(slot.takes()));
            goes && stash.worn(slot).is_some()
        });
        if is_worn {
            continue;
        }
        let with = comes_with(kind)?;
        let parts: Vec<_> = with.iter().map(|(at, on)| (at.as_str(), *on)).collect();
        let before: Vec<Id> = stash.things().map(|(id, _)| id).collect();
        match stash.buy(&mut 0, kind, &parts, 0, catalogue) {
            Ok(_) => {}
            // Whoever has that much can sell some of it.
            Err(Denied::NoRoom) => continue,
            Err(why) => anyhow::bail!("{kind} cannot be given away: {why:?}"),
        }
        let lies = |place| matches!(place, Place::Tiles { .. });
        let things = stash.things().filter(|(_, packed)| lies(packed.place));
        let new = things.map(|(id, _)| id).find(|id| !before.contains(id));
        if let Some(id) = new {
            // It stays in the stash if it cannot be put on or into a pocket.
            let _ = stash.quick_move(id, catalogue);
        }
    }
    Ok(())
}

/// What a kind has on it when it is new: the names of the places, and the kinds there. A
/// magazine is one of them.
pub fn comes_with(kind: &str) -> Result<BTreeMap<String, &'static str>> {
    let with = match thing(kind) {
        Some(thing) => match weapon(thing)? {
            Some(weapon) => weapon.comes_with,
            None => part(thing)?.map(|part| part.comes_with).unwrap_or_default(),
        },
        None => BTreeMap::new(),
    };
    let with = with
        .into_iter()
        .map(|(place, id)| Ok((place, fitted_kind(&id)?)));
    let magazine = usual_magazine(kind).map(|magazine| Ok((MAGAZINE.into(), magazine)));
    with.chain(magazine).collect()
}

/// Whether it is a gun.
pub fn is_gun(kind: &str) -> bool {
    thing(kind).is_some_and(|thing| thing.worn == Some(Worn::Weapon)) && !swung::is(kind)
}

/// What it does if it is carried like a gun but only swung.
pub fn swing(kind: &str) -> Option<pack::Swing> {
    let folder = thing(kind).filter(|_| swung::is(kind))?.model?;
    pack::Weapon::load(folder).ok()?.swing
}

/// Whether it is what a gun comes with, as a piece of its own model.
pub fn is_own_part(kind: &str) -> bool {
    let item = looks(kind).model.map(pack::Item::load);
    item.is_some_and(|item| item.is_ok_and(|item| item.part_of.is_some()))
}

/// Put something new on a thing, at the place of that name.
pub fn fit(stash: &mut Stash, to: Id, name: &str, kind: &str, catalogue: &Catalogue) -> Result<()> {
    let new = [(name, catalogue.new_item(kind))];
    fit_all(stash, to, new, catalogue)
}

/// Put things on another, at the places of these names, in whatever order they have what they need.
pub fn fit_all<'a>(
    stash: &mut Stash,
    to: Id,
    parts: impl IntoIterator<Item = (&'a str, Item)>,
    catalogue: &Catalogue,
) -> Result<()> {
    let host = stash.get(to).and_then(|p| catalogue.kind(&p.item));
    let mounts = host.map_or(&[][..], |kind| &kind.mounts);
    let parts = parts.into_iter().map(|(name, item)| {
        let at = mounts.iter().position(|mount| mount.name == name);
        let at = at.with_context(|| format!("there is no place {name} for {}", item.kind))?;
        Ok((at as u8, item))
    });
    let parts = parts.collect::<Result<Vec<_>>>()?;
    stash.fit_all(to, parts, catalogue).map_err(|(item, why)| {
        let on = stash.get(to).map_or("nothing", |host| &host.item.kind);
        anyhow::anyhow!("{} cannot be on {on}: {why:?}", item.kind)
    })
}

/// Put on a thing what it comes with.
pub fn fit_usual(stash: &mut Stash, to: Id, catalogue: &Catalogue) -> Result<()> {
    let kind = stash.get(to).context("there is no such thing")?;
    let usual = comes_with(&kind.item.kind)?;
    let usual = usual.iter();
    let usual = usual.map(|(name, kind)| (name.as_str(), catalogue.new_item(kind)));
    fit_all(stash, to, usual, catalogue)
}

/// Something of everything, for trying things out.
pub fn everything(catalogue: &Catalogue) -> Result<Stash> {
    let mut stash = Stash::new(STASH_SIZE);
    for thing in things() {
        for &start in thing.starts {
            let anywhere =
                (0..STASH_SIZE.high).flat_map(|y| (0..STASH_SIZE.wide).map(move |x| (x, y)));
            let added = std::iter::once(start).chain(anywhere).find_map(|(x, y)| {
                let place = Place::Tiles {
                    grid: Grid::Stash,
                    x,
                    y,
                    turned: false,
                };
                stash
                    .add(catalogue.new_item(thing.id), place, catalogue)
                    .ok()
            });
            let Some(id) = added else {
                tracing::warn!(event = events::NO_ROOM, kind = thing.id);
                continue;
            };
            fit_usual(&mut stash, id, catalogue)?;
        }
    }
    Ok(stash)
}

/// Everything that can be worn as such, by its id.
#[cfg(test)]
pub fn worn_as(what: Worn) -> impl Iterator<Item = &'static str> {
    let worn = things().filter(move |thing| thing.worn == Some(what));
    worn.map(|thing| thing.id)
}

/// The kinds of guns. What is only swung is worn like them and is none: see [`swing`].
pub fn weapons() -> impl Iterator<Item = &'static str> {
    let guns = things().filter(|thing| is_gun(thing.id));
    guns.map(|thing| thing.id)
}

/// What it does for somebody who is hurt, if that is what it is for.
pub fn medicine(kind: &str) -> Option<pack::Medicine> {
    let folder = thing(kind).filter(|thing| thing.worn.is_none())?.model?;
    pack::Item::load(folder).ok()?.medicine
}

/// How it protects whoever wears it, if that is what it is for.
pub fn armour(kind: &str) -> Option<pack::Armour> {
    let folder = thing(kind)?
        .model
        .filter(|folder| folder.starts_with("items/"))?;
    pack::Item::load(folder).ok()?.armour
}

/// What somebody sees in the dark with this before their eyes, by its folder, if it is for that.
pub fn night(folder: &str) -> Option<pack::Night> {
    pack::Item::load(folder).ok()?.night
}

/// What guns are loaded with, if that is what it is.
pub fn loads(kind: &str) -> Option<Loads> {
    thing(kind)?.loads
}

/// The number that the rules know loose rounds of this kind by.
pub fn round(kind: &str) -> Result<u8> {
    let Some(Loads::Rounds(round)) = loads(kind) else {
        bail!("{kind} is no loose round");
    };
    pack::number("ammo", round)
}

/// How many shells go into the tube of a gun as it comes, or how many more with this part on it.
pub fn shells(kind: &str) -> Result<u16> {
    thing(kind).map_or(Ok(0), tube)
}

fn tube(thing: &Thing) -> Result<u16> {
    Ok(match weapon(thing)? {
        Some(weapon) => weapon.tube.map_or(0, |tube| tube.holds.into()),
        None => part(thing)?.map_or(0, |part| part.more_shells.into()),
    })
}

/// The kinds that guns are loaded with, and what each is.
pub fn loading() -> impl Iterator<Item = (&'static str, Loads)> {
    things().filter_map(|t| Some((t.id, t.loads?)))
}

/// How many tiles one takes up as it comes.
pub fn size(kind: &str) -> Size {
    thing(kind).map_or(PLAIN.size, |thing| thing.size)
}

/// How a kind is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Looks {
    pub name: &'static str,
    pub short: &'static str,
    pub color: [u8; 3],
    /// Its folder in the core pack, if it has been modelled.
    pub model: Option<&'static str>,
}

pub use labels::label;

pub fn looks(kind: &str) -> Looks {
    let unknown = Looks {
        name: "?",
        short: "?",
        color: [90, 0, 90],
        model: None,
    };
    thing(kind).map_or(unknown, |thing| Looks {
        name: thing.name,
        short: thing.short,
        color: thing.color,
        model: thing.model,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::paths;
    use crate::content::models::Shape;
    use crate::content::models::bolted;
    use crate::content::pack::{Ammo, Item, Magazine};

    #[test]
    fn a_stock_that_folds_has_a_clip_for_it_on_every_gun_it_fits() {
        let catalogue = catalogue().unwrap();
        let folds = |id: &&str| {
            let item = catalogue.new_item(id);
            catalogue.kind(&item).is_some_and(|kind| kind.folds)
        };
        let stocks: Vec<_> = things().map(|thing| thing.id).filter(folds).collect();
        assert!(stocks.len() >= 4, "{stocks:?}");
        let mut seen = Vec::new();
        for kind in weapons() {
            for stock in &stocks {
                let mut stash = Stash::new(STASH_SIZE);
                let item = catalogue.new_item(kind);
                let id = stash.add_anywhere(&item, Grid::Stash, &catalogue).unwrap();
                if fit(&mut stash, id, "stock", stock, &catalogue).is_ok() {
                    let shape = Shape::load(thing(kind).unwrap().model.unwrap()).unwrap();
                    assert!(
                        shape.clip(crate::content::models::FOLD).is_ok(),
                        "{stock} on {kind}"
                    );
                    seen.push(*stock);
                }
            }
        }
        assert!(stocks.iter().all(|stock| seen.contains(stock)), "{seen:?}");
    }

    #[test]
    fn magazines_weigh_something_without_rounds() {
        let catalogue = catalogue().unwrap();
        for (kind, _) in loading() {
            let mut item = catalogue.new_item(kind);
            let full = catalogue.grams(&item);
            item.count = 0;
            let empty = catalogue.grams(&item);
            assert_eq!(full, thing(kind).unwrap().grams, "{kind}");
            let is_magazine = kind.contains("magazine");
            assert_eq!(is_magazine, (60..=1100).contains(&empty), "{kind}: {empty}");
        }
    }

    /// Every gun takes all that its file names, with every round, and those hold more or fewer.
    #[test]
    fn every_size_of_a_magazine_feeds_its_guns() {
        for gun in weapons() {
            let weapon = weapon(thing(gun).unwrap()).unwrap().unwrap();
            let Some(own) = weapon.magazines.first() else {
                continue;
            };
            let family = Magazine::load(own).unwrap().family().unwrap();
            let mut holds = Vec::new();
            for id in &weapon.magazines {
                let magazine = Magazine::load(id).unwrap();
                assert_eq!(magazine.family().unwrap(), family, "{id} in {gun}");
                assert!(!holds.contains(&magazine.holds), "{id} in {gun}");
                holds.push(magazine.holds);
            }
            let mut fed_by = BTreeMap::<_, Vec<_>>::new();
            for kind in feeds(thing(gun).unwrap()) {
                let Some(Loads::Magazine(id, round)) = loads(kind) else {
                    panic!("{kind} feeds {gun}");
                };
                fed_by.entry(id.to_owned()).or_default().push(round);
            }
            let own = &fed_by[own];
            assert!(fed_by.values().all(|rounds| rounds == own), "{gun}");
            assert!(fed_by.keys().all(|id| weapon.magazines.contains(id)));
            assert_eq!(fed_by.len(), weapon.magazines.len(), "{gun}: {fed_by:?}");
        }
    }

    #[test]
    fn things_are_called_the_same_in_the_pack() {
        for thing in things() {
            if let Some(weapon) = weapon(thing).unwrap() {
                assert_eq!(weapon.name, thing.name);
            }
            if let Some(folder) = thing.model.filter(|folder| folder.starts_with("items/")) {
                assert_eq!(Item::load(folder).unwrap().name, thing.name);
            }
            let name = match thing.loads {
                Some(Loads::Magazine(id, round)) => {
                    let round = Ammo::load(round).unwrap().name;
                    let magazine = Magazine::load(id).unwrap();
                    // One that takes several calibres says it if it is not the first, and that of another gun always.
                    let calibre = pack::calibre_name(&magazine.calibres[0]);
                    let usual = round.strip_prefix(calibre);
                    let kind = usual.filter(|_| !magazines::is_of_a_gun(id));
                    let kind = kind.unwrap_or(&round);
                    format!("{}, {}", magazine.name, kind.trim())
                }
                Some(Loads::Rounds(id)) => Ammo::load(id).unwrap().name,
                None => continue,
            };
            assert!(name.eq_ignore_ascii_case(thing.name), "{name}");
        }
    }

    /// Or it could be bought and found, but never fired.
    #[test]
    fn every_round_goes_into_every_magazine_of_its_calibre() {
        let folder = |name: &str| paths::core_pack().unwrap().join(name).read_dir().unwrap();
        let ids = |name: &str| -> Vec<String> {
            let names = folder(name).map(|entry| entry.unwrap().file_name());
            names
                .map(|name| format!("core:{}", name.into_string().unwrap()))
                .collect()
        };
        let there: Vec<_> = things().filter_map(|thing| thing.loads).collect();
        for magazine in ids("magazines") {
            let takes = Magazine::load(&magazine).unwrap().calibres;
            for round in ids("ammo") {
                let is_there = there.iter().any(|loads| {
                    matches!(loads, Loads::Magazine(of, with) if *of == magazine && *with == round)
                });
                let goes = takes.contains(&Ammo::load(&round).unwrap().calibre);
                assert_eq!(is_there, goes, "{round} in {magazine}");
            }
        }
    }

    #[test]
    fn everything_weighs_something() {
        for thing in things() {
            // A sheet of paper is the lightest.
            assert!((5..20_000).contains(&thing.grams), "{}", thing.id);
        }
    }

    /// A point on a part makes a place, and only while that part is there.
    #[test]
    fn some_places_are_only_there_with_the_right_part() {
        let catalogue = catalogue().unwrap();
        let mounts = |gun: &str| {
            let gun = catalogue.new_item(&format!("placeholder:{gun}"));
            catalogue.kind(&gun).unwrap().mounts.clone()
        };
        let place = |gun: &str, place: &str| {
            let mut mounts = mounts(gun).into_iter();
            mounts.find(|mount| mount.name == place).unwrap()
        };
        let brought = |gun: &str, name: &str| {
            let needs = place(gun, name).terms.needs;
            let name = |kind: &String| kind.replace("placeholder:", "");
            let by: Vec<_> = needs.iter().flatten().map(name).collect();
            by.join(" ")
        };
        assert_eq!(brought("bernard", "choke"), "bernard_choke_barrel");
        assert_eq!(brought("bernard", "left"), "tony_slots");
        assert_eq!(brought("bernard", "tube"), "");
        assert_eq!(brought("add", "choke"), "add_choke_adapter");
        assert_eq!(brought("add", "under"), "swiss_pump");
        assert_eq!(brought("add", "sight"), "bee_square_rail tall_order_rail");
        assert_eq!(brought("saba", "sight"), "hind_leg_rail side_saddle_mount");
        assert_eq!(brought("g9", "sight"), "zebra_slide");
        // Its own sight is on the barrel, and only others need a rail.
        assert_eq!(brought("bernard", "sight"), "");
        assert_eq!(brought("mk4", "silencer"), "shurfire_prong jaymack_brake");
        let mounts = "scalawag_leap bodger_mount nosebleed_mount spurr_mount";
        for gun in [
            "add", "smg9", "saba", "bernard", "k47", "k74", "k74u", "k9", "mkgl", "mk4",
            "novacain", "hyna", "canis", "mk7", "huntx", "jukebox", "xrc",
        ] {
            assert_eq!(brought(gun, "scope"), mounts, "{gun}");
        }
        // On any barrel.
        let muzzle = place("smg9", "muzzle").terms.needs;
        assert_eq!(muzzle, [place("smg9", "barrel").takes]);
    }

    #[test]
    fn a_new_gun_has_on_it_what_it_comes_with() {
        let catalogue = catalogue().unwrap();
        for kind in weapons() {
            let mut stash = Stash::new(STASH_SIZE);
            let item = catalogue.new_item(kind);
            let id = stash.add_anywhere(&item, Grid::Stash, &catalogue).unwrap();
            fit_usual(&mut stash, id, &catalogue).unwrap();
            assert_eq!(stash.is_sound(id, &catalogue), Ok(()));
            let fitted = stash.fitted(id).map(|(_, _, p)| p.item.kind.as_str());
            let expected = comes_with(kind).unwrap();
            assert!(fitted.eq(expected.values().copied()), "{kind}");
            let mounts = &catalogue.kind(&stash.get(id).unwrap().item).unwrap().mounts;
            let places = match kind {
                "placeholder:smg9" => 16,
                "placeholder:mk4" | "placeholder:mk16" => 17,
                "placeholder:novacain" | "placeholder:giselle" => 17,
                "placeholder:hyna" | "placeholder:canis" => 16,
                "placeholder:mk7" => 16,
                "placeholder:huntx" => 15,
                "placeholder:k47" => 16,
                "placeholder:k74" => 15,
                "placeholder:k74u" => 14,
                "placeholder:k9" => 16,
                "placeholder:shaft" | "placeholder:threadcutter" => 11,
                "placeholder:thunderstorm" => 3,
                "placeholder:jukebox" => 13,
                "placeholder:xrc" => 14,
                "placeholder:saba" => 12,
                "placeholder:bernard" => 16,
                "placeholder:add" => 18,
                "placeholder:g9" => 5,
                "placeholder:mkgl" => 10,
                "placeholder:c11" => 2,
                "placeholder:mn40gl" => 1,
                _ => 0,
            };
            let (more, own): (Vec<_>, Vec<_>) = mounts
                .iter()
                .map(|mount| mount.name.as_str())
                .partition(|name| places::first_of(name).is_some());
            let (holes, own): (Vec<_>, Vec<_>) = own
                .into_iter()
                .partition(|name| bolted::carries(name).is_some());
            assert_eq!(own.len(), places, "{kind}");
            let drilled = "mk4 mk16 novacain giselle mk7 hyna canis huntx jukebox xrc k47 k74 k74u";
            let name = kind.strip_prefix("placeholder:").unwrap();
            let sides = 3 * usize::from(drilled.split(' ').any(|gun| gun == name));
            assert_eq!(holes.len(), sides, "{kind}");
            // Where there is a rail, there is room for a second thing.
            let more_places: &[&str] = match kind {
                "placeholder:mk4" => &["left_2", "right_2", "top_2", "under_2"],
                "placeholder:g9" | "placeholder:c11" | "placeholder:saba" => &[],
                _ => continue,
            };
            assert_eq!(more, more_places, "{kind}");
        }
        assert_eq!(comes_with("placeholder:smg9").unwrap().len(), 7);
        assert_eq!(comes_with("placeholder:add").unwrap().len(), 6);
    }
}
