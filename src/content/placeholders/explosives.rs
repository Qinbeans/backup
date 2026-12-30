//! What goes off. What each weighs is from docs/research/2026-12-30-explosives.md.

use std::array;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use backup_sim::explosives::{self, GRENADES};

use super::{PLAIN, Thing, part, things};

/// From this weight on one sounds deeper, in grams.
const HEAVY: u32 = 500;

/// By their names, as that is the order of their numbers.
pub(super) const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:g5",
        name: "G5",
        short: "G5",
        grams: 310,
        color: [92, 104, 62],
        model: Some("items/g5"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:gn",
        name: "GN",
        short: "GN",
        grams: 310,
        color: [120, 128, 116],
        model: Some("items/gn"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:go",
        name: "GO",
        short: "GO",
        grams: 530,
        color: [74, 86, 62],
        model: Some("items/go"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:mk11",
        name: "Mk11",
        short: "Mk11",
        grams: 357,
        color: [58, 62, 58],
        model: Some("items/mk11"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:mk2",
        name: "Mk2",
        short: "Mk2",
        grams: 600,
        color: [80, 90, 54],
        model: Some("items/mk2"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:mk67",
        name: "Mk67",
        short: "Mk67",
        grams: 400,
        color: [70, 84, 56],
        model: Some("items/mk67"),
        ..PLAIN
    },
];

/// The kinds of all grenades, by the numbers that the rules know them by.
pub fn grenades() -> impl Iterator<Item = &'static str> {
    THINGS.iter().map(|thing| thing.id)
}

/// The number that the rules know a grenade of this kind by, if it is one.
pub fn grenade(kind: &str) -> Option<u8> {
    let place = grenades().position(|own| own == kind)?;
    u8::try_from(place).ok()
}

/// What all grenades are like, by their numbers.
pub fn grenade_rules() -> Result<[Option<explosives::Grenade>; GRENADES]> {
    static KNOWN: OnceLock<[Option<explosives::Grenade>; GRENADES]> = OnceLock::new();
    if let Some(known) = KNOWN.get() {
        return Ok(*known);
    }
    let mut all = [None; GRENADES];
    for (number, kind) in (0u8..).zip(grenades()) {
        let own = things().find(|thing| thing.id == kind);
        let own = own.map(part).transpose()?.flatten();
        let grenade = own.and_then(|item| item.grenade);
        let grenade = grenade.with_context(|| format!("{kind} is no grenade"))?;
        let place = all.get_mut(usize::from(number));
        *place.context("there are too many kinds of grenades")? = Some(grenade.rules(number));
    }
    Ok(*KNOWN.get_or_init(|| all))
}

/// Whether one of this kind sounds deeper than the others where it lands.
pub fn is_heavy(number: u8) -> bool {
    let thing = THINGS.get(usize::from(number));
    thing.is_some_and(|thing| thing.grams >= HEAVY)
}

/// So many of each.
pub fn grenades_of(left: [u8; GRENADES]) -> Result<explosives::Grenades> {
    Ok(explosives::Grenades::new(grenade_rules()?, left))
}

/// How many of each kind there are among these.
pub fn count<'a>(kinds: impl Iterator<Item = &'a str>) -> [u8; GRENADES] {
    let numbers: Vec<_> = kinds.filter_map(grenade).collect();
    array::from_fn(|number| {
        let own = numbers.iter().filter(|own| usize::from(**own) == number);
        own.count().min(u8::MAX.into()) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_in_the_order_of_their_names() {
        assert!(grenades().is_sorted());
        assert!(grenades().count() <= GRENADES);
        assert_eq!(grenade_rules().unwrap().iter().flatten().count(), 6);
    }

    /// None of them is the best at everything.
    #[test]
    fn each_is_good_for_something() {
        let all = grenade_rules().unwrap().map(Option::unwrap_or_default);
        let [g5, gn, go, mk11, mk2, mk67, ..] = all;
        assert!(all.iter().all(|one| one.speed <= g5.speed.max(gn.speed)));
        let splinters = |one: explosives::Grenade| one.burst.splinters;
        assert!(splinters(mk2).penetration > splinters(mk67).penetration);
        assert!(splinters(mk67).count > splinters(mk2).count);
        assert!(splinters(go).reach > splinters(gn).reach && go.speed < gn.speed);
        assert!(gn.wakes > 0 && go.wakes > 0 && g5.wakes + mk2.wakes + mk67.wakes == 0);
        assert_eq!(splinters(mk11).count, 0);
        assert!(all.iter().all(|one| one.burst.damage <= mk11.burst.damage));
    }
}
