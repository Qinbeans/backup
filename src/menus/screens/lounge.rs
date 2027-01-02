use backup_sim::character::Stats;
use backup_sim::stash::Slot;

use super::{Act, Mode, Page, Row, Screen};
use crate::content::maps;
use crate::content::placeholders::looks;
use crate::storage::stash::Locker;

/// Where a raid is prepared. Its lines are about the kit, see [`lines`].
///
/// What is in it is still a proposal (docs/GAME.md, "Menus").
pub fn page(mode: Mode, map: usize) -> Page {
    let ready = match mode {
        Mode::Tunnels => Act::Start(mode, map),
        Mode::Arena => Act::Open(Screen::Wip(mode.name())),
    };
    let unfinished = |name| Row::Choice(name, Act::Open(Screen::Wip(name)));
    Page {
        title: mode.name(),
        // Nobody is to click on what a new warning has moved below the pointer.
        lines_below: true,
        rows: vec![
            Row::Choice("Ready", ready),
            Row::Choice("Stash", Act::Open(Screen::Stash)),
            unfinished("Insurance"),
            unfinished("Org"),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}

/// What the player carries, and whether it is too much for them.
pub fn weight(locker: &Locker, stats: Stats) -> String {
    let kilograms = |grams: u32| f64::from(grams) / 1000.0;
    let grams = locker.grams();
    let (carried, most) = (kilograms(grams), kilograms(stats.carries()));
    let slows = if grams > stats.carries() {
        ": it slows you down"
    } else {
        ""
    };
    format!("{carried:.1} of {most:.0} kg{slows}")
}

/// Where one goes with it.
pub fn whither(map: usize) -> String {
    let name = maps::all().get(map).map_or("nowhere", |map| map.name);
    format!("Map: {name}")
}

/// Which row that is.
pub const STASH: usize = 1;

/// So many of the [`lines`] are only told. The others are what one may regret.
pub const TOLD: usize = 2;

/// Who is coming, with what, and what they may regret.
pub fn lines(locker: &Locker, stats: Stats) -> Vec<String> {
    let stash = &locker.stash;
    let weapons: Vec<_> = [Slot::FirstWeapon, Slot::SecondWeapon]
        .into_iter()
        .filter_map(|slot| Some(looks(&stash.worn(slot)?.item.kind).name))
        .collect();
    let things = stash.things().filter(|(_, p)| p.place.goes_along());
    let things = things.count();
    let with = match weapons[..] {
        [] => "no weapon".into(),
        _ => weapons.join(" and "),
    };
    let mut lines = vec![format!(
        "You: {with}, {things} {} in all",
        if things == 1 { "thing" } else { "things" }
    )];
    lines.push(weight(locker, stats));
    if locker.was_helped {
        lines.push("Somebody left you a gun. Bring it back".into());
    }
    for slot in [Slot::FirstWeapon, Slot::SecondWeapon] {
        let Some(gun) = locker.worn(slot) else {
            continue;
        };
        let inside = stash.magazine_in(gun, &locker.catalogue);
        if let Some(lacks) = locker.lacks(gun) {
            let name = stash.worn(slot).map_or("gun", |p| looks(&p.item.kind).name);
            lines.push(format!("Your {name} {lacks}"));
        }
        let takes_any = stash.magazine_place(gun, &locker.catalogue).is_some();
        if takes_any && inside.is_none_or(|(_, item)| item.count == 0) {
            let name = stash.worn(slot).map_or("gun", |p| looks(&p.item.kind).name);
            lines.push(format!("Your {name} is not loaded"));
        }
    }
    for kind in stash.missing(&locker.catalogue) {
        // Any round will do.
        let name = looks(&kind).name;
        let name = name.split(", ").next().unwrap_or(name);
        lines.push(format!("No {name} with you"));
    }
    lines
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::Place;

    use super::*;

    #[test]
    fn says_when_it_is_too_much() {
        let mut locker = Locker::with_everything().unwrap();
        let heavy = [
            ("heavy_suit", Slot::Vest),
            ("smg9", Slot::FirstWeapon),
            ("add", Slot::SecondWeapon),
            ("backpack", Slot::Backpack),
        ];
        for (kind, slot) in heavy {
            let item = locker.catalogue.new_item(&format!("placeholder:{kind}"));
            let worn = Place::Worn(slot);
            let added = locker.stash.add(item, worn, &locker.catalogue);
            added.unwrap();
        }
        let line = weight(&locker, Stats::default());
        assert!(line.ends_with("of 15 kg: it slows you down"), "{line}");
        let strong = Stats::new([Stats::MOST; 6]).unwrap();
        assert!(weight(&locker, strong).ends_with("of 50 kg"));
    }

    #[test]
    fn warns_of_a_gun_without_magazines() {
        let mut locker = Locker::with_everything().unwrap();
        let lines = |locker: &Locker| lines(locker, Stats::default());
        let nothing = ["You: no weapon, 0 things in all", "0.0 of 15 kg"];
        assert_eq!(lines(&locker), nothing);
        let mut things = locker.stash.things();
        let is = |kind: &str| kind == "placeholder:g9";
        let (g9, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
        drop(things);
        let worn = Place::Worn(Slot::FirstWeapon);
        locker.stash.put(g9, worn, &locker.catalogue).unwrap();
        let expected = [
            "You: G9, 1 thing in all",
            "1.0 of 15 kg",
            "No G9 magazine with you",
        ];
        assert_eq!(lines(&locker), expected);
        let (magazine, _) = locker.stash.magazine_in(g9, &locker.catalogue).unwrap();
        for left in [Some(0), None] {
            match left {
                Some(count) => {
                    let kind = "placeholder:g9_magazine";
                    locker.stash.set_rounds(magazine, kind, count);
                }
                None => locker
                    .stash
                    .throw_away(magazine, &locker.catalogue)
                    .unwrap(),
            }
            assert_eq!(lines(&locker)[2], "Your G9 is not loaded");
        }
    }
}
