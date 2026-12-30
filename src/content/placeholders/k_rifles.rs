//! The K47, K74, K74U and K9, their magazines and every part that is made for them. What they weigh is from
//! docs/research/2026-12-28-new-guns.md: each gun with all that it comes with, but without a magazine. How that is spread over the
//! parts is a guess.

use super::rifles::{part, rifle};
use super::{Loads, PLAIN, Size, Thing};

const WOOD: [u8; 3] = [122, 74, 40];
const PALE: [u8; 3] = [146, 100, 56];
const RUST: [u8; 3] = [124, 62, 36];
const BLACK: [u8; 3] = [54, 56, 60];
const GREY: [u8; 3] = [88, 92, 98];
const BRASS: [u8; 3] = [140, 108, 52];
const PEAR: [u8; 3] = [90, 97, 80];
const RED: [u8; 3] = [132, 40, 40];

const K47_MAGAZINES: &[&str] = &[
    "placeholder:k47_magazine",
    "placeholder:k47_magazine_armour_piercing",
    "placeholder:k47_magazine_tracer",
];
const K74_MAGAZINES: &[&str] = &[
    "placeholder:k74_magazine",
    "placeholder:k74_magazine_armour_piercing",
    "placeholder:k74_magazine_tracer",
];
const K9_MAGAZINES: &[&str] = &[
    "placeholder:k9_magazine",
    "placeholder:k9_magazine_armour_piercing",
    "placeholder:k9_magazine_heavy",
    "placeholder:k9_magazine_sniper",
    "placeholder:k9_magazine_hardened",
];

const fn magazine(
    id: &'static str,
    [name, short]: [&'static str; 2],
    grams: u32,
    color: [u8; 3],
    [model, of]: [&'static str; 2],
    round: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        color,
        model: Some(model),
        grams,
        size: Size::new(1, 2),
        loads: Some(Loads::Magazine(of, round)),
        ..PLAIN
    }
}

pub const THINGS: &[Thing] = &[
    Thing {
        fed_by: K47_MAGAZINES,
        ..rifle("placeholder:k47", "K47", 2460, WOOD, "weapons/k47")
    },
    Thing {
        fed_by: K74_MAGAZINES,
        ..rifle("placeholder:k74", "K74", 2060, PALE, "weapons/k74")
    },
    Thing {
        size: Size::new(4, 2),
        fed_by: K74_MAGAZINES,
        ..rifle("placeholder:k74u", "K74U", 1680, PALE, "weapons/k74u")
    },
    Thing {
        size: Size::new(4, 2),
        fed_by: K9_MAGAZINES,
        ..rifle("placeholder:k9", "K9", 2110, BLACK, "weapons/k9")
    },
    magazine(
        "placeholder:k47_magazine",
        ["K47 magazine, ball", "Mag"],
        819,
        BRASS,
        ["magazines/k47_magazine", "core:k47_magazine"],
        "core:7_62x39",
    ),
    magazine(
        "placeholder:k47_magazine_armour_piercing",
        ["K47 magazine, armour piercing", "AP"],
        819,
        RED,
        ["magazines/k47_magazine", "core:k47_magazine"],
        "core:7_62x39_armour_piercing",
    ),
    magazine(
        "placeholder:k74_magazine",
        ["K74 magazine, ball", "Mag"],
        551,
        RUST,
        ["magazines/k74_magazine", "core:k74_magazine"],
        "core:5_45x39",
    ),
    magazine(
        "placeholder:k74_magazine_armour_piercing",
        ["K74 magazine, armour piercing", "AP"],
        551,
        RED,
        ["magazines/k74_magazine", "core:k74_magazine"],
        "core:5_45x39_armour_piercing",
    ),
    magazine(
        "placeholder:k9_magazine",
        ["K9 magazine, ball", "Mag"],
        660,
        BRASS,
        ["magazines/k9_magazine", "core:k9_magazine"],
        "core:9x39",
    ),
    magazine(
        "placeholder:k9_magazine_armour_piercing",
        ["K9 magazine, armour piercing", "AP"],
        660,
        RED,
        ["magazines/k9_magazine", "core:k9_magazine"],
        "core:9x39_armour_piercing",
    ),
    part(
        "placeholder:k47_handguard",
        ["K47 handguard", "Grd"],
        230,
        WOOD,
        2,
        "items/k47_handguard",
    ),
    part(
        "placeholder:k47_stock",
        ["K47 stock", "Stck"],
        480,
        WOOD,
        2,
        "items/k47_stock",
    ),
    part(
        "placeholder:k47_grip",
        ["K47 grip", "Grip"],
        90,
        WOOD,
        1,
        "items/k47_grip",
    ),
    part(
        "placeholder:k47_trigger",
        ["K47 trigger", "Trg"],
        60,
        GREY,
        1,
        "items/k47_trigger",
    ),
    part(
        "placeholder:k47_slant",
        ["K47 slant", "Slnt"],
        40,
        BLACK,
        1,
        "items/k47_slant",
    ),
    part(
        "placeholder:k74_handguard",
        ["K74 handguard", "Grd"],
        210,
        PALE,
        2,
        "items/k74_handguard",
    ),
    part(
        "placeholder:k74_stock",
        ["K74 stock", "Stck"],
        450,
        PALE,
        2,
        "items/k74_stock",
    ),
    part(
        "placeholder:k74_grip",
        ["K74 grip", "Grip"],
        80,
        RUST,
        1,
        "items/k74_grip",
    ),
    part(
        "placeholder:k74_brake",
        ["K74 brake", "Brk"],
        110,
        BLACK,
        1,
        "items/k74_brake",
    ),
    part(
        "placeholder:k74u_handguard",
        ["K74U handguard", "Grd"],
        190,
        PALE,
        1,
        "items/k74u_handguard",
    ),
    part(
        "placeholder:k74u_stock",
        ["K74U stock", "Stck"],
        330,
        BLACK,
        2,
        "items/k74u_stock",
    ),
    part(
        "placeholder:k74u_booster",
        ["K74U booster", "Bst"],
        230,
        BLACK,
        1,
        "items/k74u_booster",
    ),
    part(
        "placeholder:k9_handguard",
        ["K9 handguard", "Grd"],
        260,
        BLACK,
        1,
        "items/k9_handguard",
    ),
    part(
        "placeholder:k9_stock",
        ["K9 stock", "Stck"],
        400,
        BLACK,
        2,
        "items/k9_stock",
    ),
    part(
        "placeholder:k9_grip",
        ["K9 grip", "Grip"],
        80,
        BLACK,
        1,
        "items/k9_grip",
    ),
    part(
        "placeholder:k9_trigger",
        ["K9 trigger", "Trg"],
        60,
        GREY,
        1,
        "items/k9_trigger",
    ),
    part(
        "placeholder:k9_hider",
        ["K9 hider", "Hide"],
        90,
        BLACK,
        1,
        "items/k9_hider",
    ),
    part(
        "placeholder:k9_can",
        ["K9 can", "Can"],
        480,
        BLACK,
        2,
        "items/k9_can",
    ),
    part(
        "placeholder:k47_cover",
        ["K47 cover", "Cov"],
        110,
        BLACK,
        2,
        "items/k47_cover",
    ),
    part(
        "placeholder:k74_cover",
        ["K74 cover", "Cov"],
        100,
        BLACK,
        2,
        "items/k74_cover",
    ),
    part(
        "placeholder:k74u_cover",
        ["K74U cover", "Cov"],
        130,
        BLACK,
        2,
        "items/k74u_cover",
    ),
    part(
        "placeholder:k9_cover",
        ["K9 cover", "Cov"],
        100,
        BLACK,
        2,
        "items/k9_cover",
    ),
    part(
        "placeholder:fib_cover",
        ["Fib cover", "Fib"],
        195,
        BLACK,
        2,
        "items/fib_cover",
    ),
    part(
        "placeholder:hind_leg_cover",
        ["Hind Leg cover", "Leg"],
        255,
        BLACK,
        2,
        "items/hind_leg_cover",
    ),
    part(
        "placeholder:hind_leg_u_cover",
        ["Hind Leg U cover", "Leg"],
        225,
        BLACK,
        2,
        "items/hind_leg_u_cover",
    ),
    part(
        "placeholder:midwife_mount",
        ["Midwife mount", "Mnt"],
        170,
        BLACK,
        2,
        "items/midwife_mount",
    ),
    part(
        "placeholder:kobold_dot",
        ["Kobold dot", "Kbld"],
        410,
        PEAR,
        1,
        "items/kobold_dot",
    ),
    part(
        "placeholder:peso_scope",
        ["Peso scope", "4x"],
        580,
        PEAR,
        2,
        "items/peso_scope",
    ),
    part(
        "placeholder:woolverine_can",
        ["Woolverine can", "Can"],
        690,
        BLACK,
        2,
        "items/woolverine_can",
    ),
    part(
        "placeholder:jaymack_brake_k47",
        ["Jaymack brake K47", "Brk"],
        110,
        GREY,
        1,
        "items/jaymack_brake_k47",
    ),
    part(
        "placeholder:jaymack_brake_k74",
        ["Jaymack brake K74", "Brk"],
        120,
        GREY,
        1,
        "items/jaymack_brake_k74",
    ),
    part(
        "placeholder:midwife_guard",
        ["Midwife guard", "Grd"],
        213,
        BLACK,
        2,
        "items/midwife_guard",
    ),
    part(
        "placeholder:jaymack_guard",
        ["Jaymack guard", "Grd"],
        190,
        BLACK,
        1,
        "items/jaymack_guard",
    ),
    part(
        "placeholder:marshall_stock",
        ["Marshall stock", "Stck"],
        425,
        BLACK,
        2,
        "items/marshall_stock",
    ),
    part(
        "placeholder:algae_trigger",
        ["Algae trigger", "Trg"],
        60,
        GREY,
        1,
        "items/algae_trigger",
    ),
    part(
        "placeholder:dtt_k47",
        ["DTT K47", "DTT"],
        75,
        RED,
        1,
        "items/dtt_k47",
    ),
];
