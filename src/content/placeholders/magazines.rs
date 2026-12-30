//! The magazines that a gun does not come with, but takes: shorter ones, longer ones, drums, and
//! those of other guns.

use std::sync::LazyLock;

use super::{Loads, Size, Thing, base};
use crate::content::pack;

/// Another size of a magazine. It is there with every round that the usual one is there with,
/// and goes into the same guns.
struct Other {
    /// The usual one, and this one, in the core pack.
    of: &'static str,
    id: &'static str,
    name: &'static str,
    /// Without rounds.
    grams: u32,
    size: Size,
    /// Another gun comes with it. Then what is in it is always said in full, as "ball" alone would be
    /// that of the usual one's gun.
    is_of_a_gun: bool,
}

const fn of_a_gun(names: [&'static str; 3], grams: u32, tiles: [u8; 2]) -> Other {
    Other {
        is_of_a_gun: true,
        ..other(names, grams, tiles)
    }
}

const fn other([of, id, name]: [&'static str; 3], grams: u32, [wide, high]: [u8; 2]) -> Other {
    let size = Size::new(wide, high);
    Other {
        of,
        id,
        name,
        grams,
        size,
        is_of_a_gun: false,
    }
}

const G9: &str = "core:g9_magazine";
const SMG9: &str = "core:smg9_magazine";
const STANAG: &str = "core:stanag_magazine";
const MK7: &str = "core:mk7_magazine";
const SABA: &str = "core:saba_magazine";
const SHAFT: &str = "core:shaft_magazine";
const K47: &str = "core:k47_magazine";
const K74: &str = "core:k74_magazine";

/// One line for each. The weights are in docs/research/2026-12-28-magazines.md.
#[rustfmt::skip]
const OTHERS: &[Other] = &[
    other([G9, "core:g9_17_round_magazine", "G9 17-round magazine"], 80, [1, 1]),
    other([G9, "core:g9_33_round_magazine", "G9 33-round magazine"], 130, [1, 2]),
    other([G9, "core:g9_drum_magazine", "G9 drum magazine"], 455, [2, 2]),
    other([SMG9, "core:smg9_15_round_magazine", "SMG9 15-round magazine"], 90, [1, 1]),
    other([SMG9, "core:smg9_drum_magazine", "SMG9 drum magazine"], 455, [2, 2]),
    other([STANAG, "core:stanag_20_round_magazine", "STANAG 20-round magazine"], 100, [1, 1]),
    other([STANAG, "core:stanag_40_round_magazine", "STANAG 40-round magazine"], 180, [1, 3]),
    other([STANAG, "core:stanag_drum_magazine", "STANAG drum magazine"], 565, [2, 3]),
    other([MK7, "core:mk7_10_round_magazine", "Mk7 10-round magazine"], 110, [1, 1]),
    other([MK7, "core:mk7_25_round_magazine", "Mk7 25-round magazine"], 185, [1, 2]),
    other([MK7, "core:mk7_drum_magazine", "Mk7 drum magazine"], 680, [2, 3]),
    // The one that the Jukebox comes with, of plastic, and that of the XRC, of steel. Their weights are estimates.
    of_a_gun([MK7, "core:jukebox_magazine", "Jukebox magazine"], 140, [1, 2]),
    of_a_gun([MK7, "core:xrc_magazine", "XRC magazine"], 250, [1, 2]),
    other([SABA, "core:saba_5_round_magazine", "Saba 5-round magazine"], 180, [1, 1]),
    other([SABA, "core:saba_10_round_magazine", "Saba 10-round magazine"], 315, [1, 3]),
    other([SABA, "core:saba_drum_magazine", "Saba drum magazine"], 1000, [2, 3]),
    // For the Threadcutter too, which comes with one for ten.
    other([SHAFT, "core:shaft_30_round_magazine", "Shaft 30-round magazine"], 250, [1, 2]),
    // Of these the weight of the 45 has a source, in docs/research/2026-12-28-new-guns.md.
    other([K47, "core:k47_20_round_magazine", "K47 20-round magazine"], 250, [1, 1]),
    other([K47, "core:k47_40_round_magazine", "K47 40-round magazine"], 400, [1, 3]),
    other([K47, "core:k47_drum_magazine", "K47 drum magazine"], 1000, [2, 3]),
    other([K74, "core:k74_20_round_magazine", "K74 20-round magazine"], 175, [1, 1]),
    other([K74, "core:k74_45_round_magazine", "K74 45-round magazine"], 300, [1, 3]),
];

/// Whether another gun comes with it than the one that its usual one is a part of.
#[cfg(test)]
pub(super) fn is_of_a_gun(id: &str) -> bool {
    let mut others = OTHERS.iter();
    others.any(|other| other.id == id && other.is_of_a_gun)
}

/// Each of the others with each of the rounds that go into the usual one, for as long as the game
/// runs.
pub(super) fn things() -> &'static [Thing] {
    static ALL: LazyLock<Vec<Thing>> = LazyLock::new(|| {
        let of_one = |other| base().filter_map(move |usual| with_rounds(other, usual));
        OTHERS.iter().flat_map(of_one).collect()
    });
    &ALL
}

/// What feeds a gun beside this, which it names: the same rounds in the other sizes.
pub(super) fn sizes_of(kind: &'static str) -> impl Iterator<Item = &'static str> {
    let loads = base().find(|thing| thing.id == kind).and_then(|t| t.loads);
    let of = loads.and_then(|loads| match loads {
        Loads::Magazine(of, round) => Some((of, round)),
        Loads::Rounds(_) => None,
    });
    let others = of.into_iter().flat_map(|(of, round)| {
        let sizes = OTHERS.iter().filter(move |other| other.of == of);
        sizes.map(move |other| Loads::Magazine(other.id, round))
    });
    others.filter_map(|loads| {
        let thing = things().iter().find(|thing| thing.loads == Some(loads));
        thing.map(|thing| thing.id)
    })
}

fn with_rounds(other: &Other, usual: &Thing) -> Option<Thing> {
    let Some(Loads::Magazine(of, round)) = usual.loads else {
        return None;
    };
    if of != other.of {
        return None;
    }
    // Kept for as long as the game runs.
    let keep = |words: String| &*words.leak();
    let [old, new] = [of, other.id].map(|id| id.trim_start_matches("core:"));
    let (id, rounds) = match other.is_of_a_gun {
        true => {
            let id = format!("placeholder:{new}_{}", round.trim_start_matches("core:"));
            (id, loose(round)?.name)
        }
        false => (
            usual.id.replacen(old, new, 1),
            usual.name.split_once(", ")?.1,
        ),
    };
    Some(Thing {
        id: keep(id),
        name: keep(format!("{}, {rounds}", other.name)),
        model: Some(keep(format!("magazines/{new}"))),
        // A broken pack is found out about when the catalogue is made.
        grams: other.grams + rounds_weigh(other.id, round).unwrap_or(0),
        size: other.size,
        loads: Some(Loads::Magazine(other.id, round)),
        starts: &[],
        ..*usual
    })
}

/// What all the rounds that go into a magazine weigh.
fn rounds_weigh(id: &str, round: &str) -> Option<u32> {
    let holds = pack::Magazine::load(id).ok()?.holds;
    let stack = pack::Ammo::load(round).ok()?.stack;
    Some(loose(round)?.grams * u32::from(holds) / u32::from(stack.max(1)))
}

/// Those rounds on a tile of their own.
fn loose(round: &str) -> Option<&'static Thing> {
    base().find(|thing| matches!(thing.loads, Some(Loads::Rounds(id)) if id == round))
}
