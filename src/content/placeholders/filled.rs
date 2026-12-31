//! Magazines full of the rounds that came with 0.8.1. A round that is new needs one line here for each of
//! the usual magazines of its calibre; the other sizes come by themselves.

use super::{Loads, PLAIN, Size, Thing};

/// Its model, itself in the pack, and how large it is.
type Usual = ([&'static str; 2], Size);

const G9: Usual = (
    ["magazines/g9_magazine", "core:g9_magazine"],
    Size::new(1, 1),
);
const SMG9: Usual = (
    ["magazines/smg9_magazine", "core:smg9_magazine"],
    Size::new(1, 2),
);
const K47: Usual = (
    ["magazines/k47_magazine", "core:k47_magazine"],
    Size::new(1, 2),
);
const K74: Usual = (
    ["magazines/k74_magazine", "core:k74_magazine"],
    Size::new(1, 2),
);

const fn magazine(
    id: &'static str,
    [name, short]: [&'static str; 2],
    grams: u32,
    color: [u8; 3],
    ([model, of], size): Usual,
    round: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        grams,
        color,
        model: Some(model),
        size,
        loads: Some(Loads::Magazine(of, round)),
        ..PLAIN
    }
}

#[rustfmt::skip]
pub(super) const THINGS: &[Thing] = &[
    magazine("placeholder:g9_magazine_wl", ["G9 magazine, WL", "WL"], 242, [206, 170, 30], G9, "core:9mm_wl"),
    magazine("placeholder:g9_magazine_solenya", ["G9 magazine, Solenya", "Sol"], 220, [176, 34, 30], G9, "core:9mm_solenya"),
    magazine("placeholder:g9_magazine_solenya_light", ["G9 magazine, Solenya light", "Lght"], 204, [60, 84, 150], G9, "core:9mm_solenya_light"),
    magazine("placeholder:smg9_magazine_wl", ["SMG9 magazine, WL", "WL"], 464, [206, 170, 30], SMG9, "core:9mm_wl"),
    magazine("placeholder:smg9_magazine_solenya", ["SMG9 magazine, Solenya", "Sol"], 419, [176, 34, 30], SMG9, "core:9mm_solenya"),
    magazine("placeholder:smg9_magazine_solenya_light", ["SMG9 magazine, Solenya light", "Lght"], 389, [60, 84, 150], SMG9, "core:9mm_solenya_light"),
    magazine("placeholder:k47_magazine_hollow_point", ["K47 magazine, hollow point", "HP"], 822, [226, 104, 14], K47, "core:7_62x39_hollow_point"),
    magazine("placeholder:k47_magazine_subsonic", ["K47 magazine, subsonic", "Sub"], 930, [96, 70, 140], K47, "core:7_62x39_subsonic"),
    magazine("placeholder:k47_magazine_hardened", ["K47 magazine, hardened", "Hard"], 819, [60, 84, 150], K47, "core:7_62x39_hardened"),
    magazine("placeholder:k74_magazine_hollow_point", ["K74 magazine, hollow point", "HP"], 565, [226, 104, 14], K74, "core:5_45x39_hollow_point"),
    magazine("placeholder:k74_magazine_subsonic", ["K74 magazine, subsonic", "Sub"], 588, [96, 70, 140], K74, "core:5_45x39_subsonic"),
    magazine("placeholder:k74_magazine_hardened", ["K74 magazine, hardened", "Hard"], 564, [60, 84, 150], K74, "core:5_45x39_hardened"),
];
