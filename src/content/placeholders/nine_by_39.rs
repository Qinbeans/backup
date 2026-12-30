//! The magazines with the later rounds in 9x39. Without a line here a round goes into no magazine, and so into no gun.

use super::{Loads, PLAIN, Size, Thing};

const HEAVY: [u8; 3] = [226, 104, 14];
const SNIPER: [u8; 3] = [46, 128, 44];
const HARDENED: [u8; 3] = [60, 84, 150];

const fn magazine(
    id: &'static str,
    [name, short]: [&'static str; 2],
    grams: u32,
    high: u8,
    color: [u8; 3],
    [model, of]: [&'static str; 2],
    round: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        grams,
        color,
        model: Some(model),
        size: Size::new(1, high),
        loads: Some(Loads::Magazine(of, round)),
        ..PLAIN
    }
}

const K9: [&str; 2] = ["magazines/k9_magazine", "core:k9_magazine"];
const SHAFT: [&str; 2] = ["magazines/shaft_magazine", "core:shaft_magazine"];
const THREADCUTTER: [&str; 2] = [
    "magazines/threadcutter_magazine",
    "core:threadcutter_magazine",
];
const THUNDERSTORM: [&str; 2] = [
    "magazines/thunderstorm_magazine",
    "core:thunderstorm_magazine",
];

#[rustfmt::skip]
pub(super) const THINGS: &[Thing] = &[
    magazine("placeholder:k9_magazine_heavy", ["K9 magazine, heavy ball", "Hvy"], 687, 2, HEAVY, K9, "core:9x39_heavy"),
    magazine("placeholder:k9_magazine_sniper", ["K9 magazine, sniper", "Snp"], 660, 2, SNIPER, K9, "core:9x39_sniper"),
    magazine("placeholder:k9_magazine_hardened", ["K9 magazine, hardened", "Hard"], 660, 2, HARDENED, K9, "core:9x39_hardened"),
    magazine("placeholder:shaft_magazine_heavy", ["Shaft magazine, heavy ball", "Hvy"], 677, 2, HEAVY, SHAFT, "core:9x39_heavy"),
    magazine("placeholder:shaft_magazine_sniper", ["Shaft magazine, sniper", "Snp"], 650, 2, SNIPER, SHAFT, "core:9x39_sniper"),
    magazine("placeholder:shaft_magazine_hardened", ["Shaft magazine, hardened", "Hard"], 650, 2, HARDENED, SHAFT, "core:9x39_hardened"),
    magazine("placeholder:threadcutter_magazine_heavy", ["Threadcutter magazine, heavy ball", "Hvy"], 363, 1, HEAVY, THREADCUTTER, "core:9x39_heavy"),
    magazine("placeholder:threadcutter_magazine_sniper", ["Threadcutter magazine, sniper", "Snp"], 350, 1, SNIPER, THREADCUTTER, "core:9x39_sniper"),
    magazine("placeholder:threadcutter_magazine_hardened", ["Threadcutter magazine, hardened", "Hard"], 350, 1, HARDENED, THREADCUTTER, "core:9x39_hardened"),
    magazine("placeholder:thunderstorm_magazine_heavy", ["Thunderstorm magazine, heavy ball", "Hvy"], 717, 2, HEAVY, THUNDERSTORM, "core:9x39_heavy"),
    magazine("placeholder:thunderstorm_magazine_sniper", ["Thunderstorm magazine, sniper", "Snp"], 690, 2, SNIPER, THUNDERSTORM, "core:9x39_sniper"),
    magazine("placeholder:thunderstorm_magazine_hardened", ["Thunderstorm magazine, hardened", "Hard"], 690, 2, HARDENED, THUNDERSTORM, "core:9x39_hardened"),
];
