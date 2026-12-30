//! Tracers, and the magazines with them. Among others they are in any magazine of their calibre.
//! Another calibre gets them with one line for each of these, and a `tracer` in its `ammo.json`.

use super::{Loads, PLAIN, Size, Thing};

const RED: [u8; 3] = [168, 62, 36];
const GREEN: [u8; 3] = [52, 150, 58];

/// So many as lie on a tile.
const fn loose(id: &'static str, name: &'static str, grams: u32, round: &'static str) -> Thing {
    Thing {
        id,
        name,
        short: "Trcr",
        grams,
        color: RED,
        loads: Some(Loads::Rounds(round)),
        ..PLAIN
    }
}

const fn magazine(
    id: &'static str,
    name: &'static str,
    grams: u32,
    [model, of]: [&'static str; 2],
    round: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short: "Trcr",
        grams,
        color: RED,
        model: Some(model),
        size: Size::new(1, 2),
        loads: Some(Loads::Magazine(of, round)),
        ..PLAIN
    }
}

const STANAG: [&str; 2] = ["magazines/stanag_magazine", "core:stanag_magazine"];
const MK7: [&str; 2] = ["magazines/mk7_magazine", "core:mk7_magazine"];
const K47: [&str; 2] = ["magazines/k47_magazine", "core:k47_magazine"];
const K74: [&str; 2] = ["magazines/k74_magazine", "core:k74_magazine"];
const HUNTX: [&str; 2] = ["magazines/huntx_magazine", "core:huntx_magazine"];

#[rustfmt::skip]
pub const THINGS: &[Thing] = &[
    loose("placeholder:5_56_tracer", "5.56 tracer", 490, "core:5_56_tracer"),
    loose("placeholder:7_62_tracer", "7.62 NATO tracer", 474, "core:7_62_tracer"),
    Thing { color: GREEN, ..loose("placeholder:5_45x39_tracer", "5.45x39 tracer", 422, "core:5_45x39_tracer") },
    Thing { color: GREEN, ..loose("placeholder:7_62x39_tracer", "7.62x39 tracer", 640, "core:7_62x39_tracer") },
    magazine("placeholder:stanag_magazine_tracer", "STANAG magazine, tracer", 485, STANAG, "core:5_56_tracer"),
    magazine("placeholder:mk7_magazine_7_62_tracer", "Mk7 magazine, 7.62 NATO tracer", 664, MK7, "core:7_62_tracer"),
    magazine("placeholder:huntx_magazine_tracer", "HUNTX magazine, tracer", 447, HUNTX, "core:7_62_tracer"),
    Thing { color: GREEN, ..magazine("placeholder:k47_magazine_tracer", "K47 magazine, tracer", 810, K47, "core:7_62x39_tracer") },
    Thing { color: GREEN, ..magazine("placeholder:k74_magazine_tracer", "K74 magazine, tracer", 543, K74, "core:5_45x39_tracer") },
];
