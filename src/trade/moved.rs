use std::collections::BTreeMap;

use crate::content::placeholders;
use crate::online::things::{Contents, Thing, all};

/// What has become of things that were moved, fitted, loaded and unloaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// They are all still there.
    Same,
    /// Some are gone, and nothing else is new.
    Fewer,
    /// There is something that was not there.
    More,
}

/// How many there are of each thing that wears out, by how much is left of it.
fn worn(things: &[Thing]) -> BTreeMap<(&str, u16), i64> {
    let mut worn = BTreeMap::new();
    for thing in all(things) {
        let on = thing.on.values().map(|part| (&part.kind, part.count));
        for (kind, count) in on.chain([(&thing.kind, thing.count)]) {
            // Shells in the tube of a gun are counted with all others.
            if placeholders::loads(kind).is_none() && !placeholders::is_gun(kind) {
                *worn.entry((kind.as_str(), count)).or_default() += 1;
            }
        }
    }
    worn
}

/// Compare what there is `now` with what there was. Rounds go from one magazine into another,
/// but nothing is ever mended. Whether everything has room is up to the stash.
pub fn moved(before: &[Thing], now: &[Thing]) -> Moved {
    let differs = Contents::of(now).beyond(&Contents::of(before));
    let had = worn(before);
    let has = worn(now);
    let new = |(thing, many): (&(&str, u16), &i64)| *many > had.get(thing).copied().unwrap_or(0);
    if differs.values().any(|more| *more > 0) || has.iter().any(new) {
        Moved::More
    } else if differs.is_empty() {
        Moved::Same
    } else {
        Moved::Fewer
    }
}
