//! The launchers, what goes on them, and what they fire. What each weighs is from
//! docs/research/2026-12-30-explosives.md.

use std::sync::OnceLock;

use anyhow::Result;
use backup_sim::explosives::Burst;
use backup_sim::stash::Size;

use super::rifles::part;
use super::{Loads, PLAIN, Thing, Worn};
use crate::content::pack;

const ROUNDS: &[&str] = &[
    "placeholder:40mm_he",
    "placeholder:40mm_dual",
    "placeholder:40mm_buckshot",
];
const MAGAZINES: &[&str] = &[
    "placeholder:c11_drum_magazine",
    "placeholder:c11_drum_magazine_armour_piercing",
    "placeholder:c11_drum_magazine_splinter",
];

const fn launcher(
    id: &'static str,
    name: &'static str,
    grams: u32,
    wide: u8,
    model: &'static str,
    fed_by: &'static [&'static str],
) -> Thing {
    Thing {
        id,
        name,
        short: name,
        grams,
        color: [58, 62, 54],
        model: Some(model),
        size: Size::new(wide, 2),
        worn: Some(Worn::Weapon),
        fed_by,
        ..PLAIN
    }
}

const fn round(
    id: &'static str,
    [name, short]: [&'static str; 2],
    grams: u32,
    color: [u8; 3],
    ammo: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        grams,
        color,
        loads: Some(Loads::Rounds(ammo)),
        ..PLAIN
    }
}

const fn magazine(
    id: &'static str,
    [name, short]: [&'static str; 2],
    color: [u8; 3],
    ammo: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        grams: 1200,
        color,
        model: Some("magazines/c11_drum_magazine"),
        size: Size::new(2, 2),
        loads: Some(Loads::Magazine("core:c11_drum_magazine", ammo)),
        ..PLAIN
    }
}

pub(super) const THINGS: &[Thing] = &[
    launcher("placeholder:mkgl", "MkGL", 4850, 5, "weapons/mkgl", ROUNDS),
    launcher(
        "placeholder:mn40gl",
        "MN40GL Mk2",
        2600,
        4,
        "weapons/mn40gl",
        ROUNDS,
    ),
    launcher("placeholder:c11", "C11", 11400, 7, "weapons/c11", MAGAZINES),
    part(
        "placeholder:mkgl_sight",
        ["MkGL sight", "Sight"],
        300,
        [40, 42, 44],
        1,
        "items/mkgl_sight",
    ),
    part(
        "placeholder:mkgl_grip",
        ["MkGL grip", "Grip"],
        250,
        [34, 36, 38],
        1,
        "items/mkgl_grip",
    ),
    part(
        "placeholder:mkgl_rails",
        ["MkGL rails", "Hg"],
        750,
        [106, 100, 79],
        2,
        "items/mkgl_rails",
    ),
    part(
        "placeholder:mkgl_wire_stock",
        ["MkGL wire stock", "Stk"],
        500,
        [34, 36, 38],
        2,
        "items/mkgl_wire_stock",
    ),
    part(
        "placeholder:mkgl_buffer_tube",
        ["MkGL buffer tube", "Tube"],
        330,
        [40, 42, 44],
        2,
        "items/mkgl_buffer_tube",
    ),
    part(
        "placeholder:mn40gl_sight",
        ["MN40GL sight", "Sight"],
        90,
        [40, 42, 44],
        1,
        "items/mn40gl_sight",
    ),
    part(
        "placeholder:c11_scope",
        ["C11 scope", "Scope"],
        600,
        [44, 48, 44],
        2,
        "items/c11_scope",
    ),
    part(
        "placeholder:c11_ranging_scope",
        ["C11 ranging scope", "Finder"],
        1300,
        [52, 56, 46],
        2,
        "items/c11_ranging_scope",
    ),
    part(
        "placeholder:mn40gl_rail",
        ["MN40GL rail", "MN40"],
        1340,
        [58, 60, 62],
        2,
        "items/mn40gl_rail",
    ),
    round(
        "placeholder:40mm_he",
        ["40 mm HE", "HE"],
        920,
        [176, 140, 50],
        "core:40mm_he",
    ),
    round(
        "placeholder:40mm_dual",
        ["40 mm dual purpose", "DP"],
        960,
        [70, 92, 60],
        "core:40mm_dual",
    ),
    round(
        "placeholder:40mm_buckshot",
        ["40 mm buckshot", "Buck"],
        460,
        [60, 64, 70],
        "core:40mm_buckshot",
    ),
    round(
        "placeholder:35mm_he",
        ["35 mm HE", "HE"],
        1000,
        [170, 128, 52],
        "core:35mm_he",
    ),
    round(
        "placeholder:35mm_armour_piercing",
        ["35 mm armour piercing", "AP"],
        1000,
        [132, 40, 40],
        "core:35mm_armour_piercing",
    ),
    round(
        "placeholder:35mm_splinter",
        ["35 mm splinter", "Spl"],
        1000,
        [92, 104, 116],
        "core:35mm_splinter",
    ),
    magazine(
        "placeholder:c11_drum_magazine",
        ["C11 drum, HE", "HE"],
        [170, 128, 52],
        "core:35mm_he",
    ),
    magazine(
        "placeholder:c11_drum_magazine_armour_piercing",
        ["C11 drum, armour piercing", "AP"],
        [132, 40, 40],
        "core:35mm_armour_piercing",
    ),
    magazine(
        "placeholder:c11_drum_magazine_splinter",
        ["C11 drum, splinter", "Spl"],
        [92, 104, 116],
        "core:35mm_splinter",
    ),
];

/// How the rounds with this number go off, if they do.
pub fn bursts_of(number: u8) -> Option<Burst> {
    static KNOWN: OnceLock<Vec<(u8, Burst)>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        let all = bursting().unwrap_or_default().into_iter();
        let burst = |(number, folder): (u8, String)| {
            let ammo = pack::Ammo::load(&format!("core:{}", folder.trim_start_matches("ammo/")));
            let ammo = ammo.ok()?;
            Some((number, ammo.bursting(ammo.speed)?.burst))
        };
        all.filter_map(burst).collect()
    });
    let own = known.iter().find(|(own, _)| *own == number);
    own.map(|(_, burst)| *burst)
}

/// All rounds that go off, by the numbers that the rules know them by, with their folders.
pub fn bursting() -> Result<Vec<(u8, String)>> {
    let mut all = Vec::new();
    for thing in THINGS {
        let Some(Loads::Rounds(id)) = thing.loads else {
            continue;
        };
        if pack::Ammo::load(id)?.bursts.is_some() {
            let name = id.trim_start_matches("core:");
            all.push((pack::number("ammo", id)?, format!("ammo/{name}")));
        }
    }
    Ok(all)
}
