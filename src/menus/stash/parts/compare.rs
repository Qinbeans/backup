//! What a gun would be like with another part on it, beside what it is like now.

use anyhow::Result;
use backup_sim::stash::{Grid, Id, Item, Place, Stash};

use super::super::details::{Details, Tone};
use crate::content::placeholders;
use crate::storage::stash::Locker;

/// A number of the gun that changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub what: &'static str,
    pub now: String,
    pub then: String,
    pub tone: Tone,
}

impl Change {
    /// The number before and after, without what stays the same behind both.
    pub fn values(&self) -> String {
        let Self { now, then, .. } = self;
        // Some only have a name, and some are new.
        if then.is_empty() || now == "-" {
            return then.clone();
        }
        if then == "-" {
            return "no more".into();
        }
        let end = |words: &str| {
            [", ", " "].into_iter().find_map(|by| {
                let at = words.rfind(by)?;
                words[..at]
                    .chars()
                    .any(|c| c.is_ascii_digit())
                    .then_some(at)
            })
        };
        let now = match (end(now), end(then)) {
            (Some(a), Some(b)) if now[a..] == then[b..] => &now[..a],
            _ => now,
        };
        format!("{now} > {then}")
    }
}

/// The numbers of a gun of which less is better. Of those here more is.
const LESS: &[&str] = &["Ready in", "Kick", "Reload", "Weight"];
const MORE: &[&str] = &[
    "Damage",
    "Penetration",
    "Range",
    "Rate",
    "Holds",
    "Base speed",
    "Speed",
    "Points",
    "Level",
    "Room",
];

/// The number that a value begins with.
fn first(value: &str) -> Option<f32> {
    let is_of_it = |c: char| c.is_ascii_digit() || c == '.';
    let end = value.find(|c| !is_of_it(c)).unwrap_or(value.len());
    let number: f32 = value[..end].parse().ok()?;
    // Light things are weighed in grams.
    Some(if value.ends_with(" g") {
        number / 1000.0
    } else {
        number
    })
}

pub fn tone(what: &str, now: &str, then: &str) -> Tone {
    let (Some(now), Some(then)) = (first(now), first(then)) else {
        return Tone::Plain;
    };
    let is_more = then > now;
    match (LESS.contains(&what), MORE.contains(&what)) {
        _ if now == then => Tone::Plain,
        (true, _) if is_more => Tone::Worse,
        (true, _) => Tone::Better,
        (_, true) if is_more => Tone::Better,
        (_, true) => Tone::Worse,
        _ => Tone::Plain,
    }
}

/// The gun by itself, with what is on it and nothing else around.
fn alone(locker: &Locker, gun: Id) -> Locker {
    let mut with = locker.clone();
    let is_it =
        |id: Id, place: Place| id == gun || matches!(place, Place::Fitted { to, .. } if to == gun);
    let things = locker.stash.things();
    let things = things.filter(|(id, packed)| is_it(*id, packed.place));
    let things = things.map(|(id, packed)| {
        let mut packed = packed.clone();
        if id == gun {
            packed.place = Place::Tiles {
                grid: Grid::Stash,
                x: 0,
                y: 0,
                turned: false,
            };
        }
        (id, packed)
    });
    let next = locker.stash.next();
    with.stash = Stash::restored(placeholders::STASH_SIZE, things.collect::<Vec<_>>(), next);
    with
}

/// The gun as it is, and as it would be if this goes to a place on it, or if what is there comes off.
/// Nothing if it cannot go there.
pub fn with(
    locker: &Locker,
    gun: Id,
    at: u8,
    new: Option<&Item>,
) -> Result<Option<(Details, Details)>> {
    let now = alone(locker, gun);
    let mut then = now.clone();
    let all = &locker.catalogue;
    let done = match new {
        Some(item) => {
            let added = then.stash.add_anywhere(item, Grid::Stash, all);
            added.and_then(|id| then.stash.fit_at(id, Place::Fitted { to: gun, at }, all))
        }
        None => {
            let there = then.stash.fitted(gun).find(|(place, ..)| *place == at);
            let there = there.map(|(_, id, _)| id);
            there.map_or(Ok(()), |id| then.stash.quick_move(id, all))
        }
    };
    if done.is_err() {
        return Ok(None);
    }
    Ok(Details::of(&now, gun)?.zip(Details::of(&then, gun)?))
}

/// The gun as it is, and as it is once everything lies and is fitted as in `then`.
pub fn between(locker: &Locker, gun: Id, then: &Stash) -> Result<Option<(Details, Details)>> {
    let now = alone(locker, gun);
    let mut after = now.clone();
    after.stash = then.clone();
    let then = alone(&after, gun);
    Ok(Details::of(&now, gun)?.zip(Details::of(&then, gun)?))
}

/// The numbers that differ.
pub fn changes(now: &Details, then: &Details) -> Vec<Change> {
    let mut changes = Vec::new();
    for number in &then.numbers {
        let before = now.numbers.iter().find(|other| other.what == number.what);
        let before = before.map_or("-", |other| other.value.as_str());
        if before != number.value {
            changes.push(Change {
                what: number.what,
                now: before.into(),
                then: number.value.clone(),
                tone: tone(number.what, before, &number.value),
            });
        }
    }
    for number in &now.numbers {
        if then.numbers.iter().all(|other| other.what != number.what) {
            changes.push(Change {
                what: number.what,
                now: number.value.clone(),
                then: "-".into(),
                tone: Tone::Plain,
            });
        }
    }
    changes
}
