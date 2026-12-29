//! Tracers, and the magazines with them: with nothing else, or as every third round among ball.
//! Another calibre gets them with one line for each of these, and a `tracer` in its `ammo.json`.

use super::{Loads, PLAIN, Size, Thing};

const RED: [u8; 3] = [168, 62, 36];
const MIXED: [u8; 3] = [128, 76, 62];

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

/// With these rounds, and perhaps with tracers among them.
const fn magazine(
    id: &'static str,
    name: &'static str,
    grams: u32,
    [model, of]: [&'static str; 2],
    round: &'static str,
    tracer: Option<&'static str>,
) -> Thing {
    let (short, color) = match tracer {
        Some(_) => ("B+T", MIXED),
        None => ("Trcr", RED),
    };
    Thing {
        id,
        name,
        short,
        grams,
        color,
        model: Some(model),
        size: Size::new(1, 2),
        loads: Some(Loads::Magazine(of, round)),
        tracer,
        ..PLAIN
    }
}

const STANAG: [&str; 2] = ["magazines/stanag_magazine", "core:stanag_magazine"];
const MK7: [&str; 2] = ["magazines/mk7_magazine", "core:mk7_magazine"];
const HUNTX: [&str; 2] = ["magazines/huntx_magazine", "core:huntx_magazine"];

#[rustfmt::skip]
pub const THINGS: &[Thing] = &[
    loose("placeholder:5_56_tracer", "5.56 tracer", 490, "core:5_56_tracer"),
    loose("placeholder:7_62_tracer", "7.62 NATO tracer", 474, "core:7_62_tracer"),
    magazine("placeholder:stanag_magazine_tracer", "STANAG magazine, tracer", 485, STANAG, "core:5_56_tracer", None),
    magazine("placeholder:stanag_magazine_ball_and_tracer", "STANAG magazine, ball and tracer", 475, STANAG, "core:5_56", Some("core:5_56_tracer")),
    magazine("placeholder:mk7_magazine_7_62_tracer", "Mk7 magazine, 7.62 NATO tracer", 664, MK7, "core:7_62_tracer", None),
    magazine("placeholder:mk7_magazine_7_62_ball_and_tracer", "Mk7 magazine, 7.62 NATO ball and tracer", 668, MK7, "core:7_62", Some("core:7_62_tracer")),
    magazine("placeholder:huntx_magazine_tracer", "HUNTX magazine, tracer", 447, HUNTX, "core:7_62_tracer", None),
    magazine("placeholder:huntx_magazine_ball_and_tracer", "HUNTX magazine, ball and tracer", 449, HUNTX, "core:7_62", Some("core:7_62_tracer")),
];
