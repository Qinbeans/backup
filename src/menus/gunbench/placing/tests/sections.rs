//! Sections of rail in the holes of handguards: every one in every hole, by the rules, at the bench, in the
//! save and on the way to others.

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Place, Refusal};

use super::*;
use crate::content::models::bolted;
use crate::online::{book, things};

const SECTIONS: [&str; 4] = [
    "placeholder:em_lock_short_rail",
    "placeholder:em_lock_long_rail",
    "placeholder:keymood_short_rail",
    "placeholder:keymood_long_rail",
];
const ON_THEM: [(&str, &str); 3] = [
    ("left", "placeholder:shurfire_torch"),
    ("right", "placeholder:lazer_box"),
    ("under", "placeholder:slanted_foregrip"),
];

/// Somebody who has nothing but a gun with this handguard, and a section with something on it.
struct Built {
    locker: Locker,
    gun: Id,
    /// The place of the section and that of what is on it.
    places: [&'static str; 2],
}

impl Built {
    fn slot(&self, place: &str) -> u8 {
        let on = clamped(&self.locker, self.gun);
        on.iter().find(|part| part.place == place).unwrap().slot
    }

    fn section(&self) -> Clamped {
        let on = clamped(&self.locker, self.gun).into_iter();
        { on }.find(|part| part.side.is_holes()).unwrap()
    }

    /// Every hole that it can be in.
    fn holes(&self) -> Vec<u8> {
        let part = self.section();
        let holes = (self.locker.stash).rail(self.gun, part.side, &self.locker.catalogue);
        let fits = |hole: &u8| part.reach.fits(*hole, holes, Slots::NONE);
        (0..Slots::MOST).filter(fits).collect()
    }
}

/// With every handguard that has holes, on every side, with every section that goes there.
fn each(mut check: impl FnMut(&str, Built)) {
    let nobody = Locker::unsaved().unwrap();
    let all = nobody.catalogue.clone();
    let mut seen = BTreeSet::new();
    for gun in placeholders::weapons() {
        let kind = all.kind(&all.new_item(gun)).unwrap();
        let at = |name: &str| kind.mounts.iter().position(|mount| mount.name == name);
        let guards = at("handguard").map(|at| kind.mounts[at].takes.clone());
        let guards = guards.into_iter().flatten().map(Some).chain([None]);
        for guard in guards {
            for ((mount, on), section) in { bolted::MOUNTS.into_iter() }
                .flat_map(|one| SECTIONS.map(|section| (one, section)))
            {
                let (Some(holes), Some(top)) = (at(mount), at(on)) else {
                    continue;
                };
                let mut locker = nobody.clone();
                locker.stash = Stash::new(placeholders::STASH_SIZE);
                let new = all.new_item(gun);
                let id = locker.stash.add_anywhere(&new, Grid::Stash, &all).unwrap();
                placeholders::fit_usual(&mut locker.stash, id, &all).unwrap();
                let (_, part) = ON_THEM.iter().find(|(place, _)| *place == on).unwrap();
                let parts = [
                    guard.clone().map(|guard| (at("handguard").unwrap(), guard)),
                    Some((holes, section.to_owned())),
                    Some((top, (*part).to_owned())),
                ];
                let parts = parts.into_iter().flatten();
                let is_on = parts.into_iter().all(|(at, kind)| {
                    let now = locker
                        .stash
                        .fitted(id)
                        .find(|(on, ..)| usize::from(*on) == at);
                    let now = now.map(|(_, there, on)| (there, on.item.kind == kind));
                    match now {
                        Some((_, true)) => return true,
                        Some((there, false)) => locker.stash.throw_away(there, &all).unwrap(),
                        None => {}
                    }
                    let (to, at) = (id, at as u8);
                    let place = Place::Fitted { to, at };
                    locker.stash.add(all.new_item(&kind), place, &all).is_ok()
                });
                if !is_on {
                    continue;
                }
                let name = format!("{gun} {guard:?} {section} at {mount}");
                seen.insert((guard.clone().unwrap_or(gun.into()), section, mount));
                let places = [mount, on];
                check(
                    &name,
                    Built {
                        locker,
                        gun: id,
                        places,
                    },
                );
            }
        }
    }
    assert!(seen.len() > 50, "{}", seen.len());
    let sections: BTreeSet<&str> = seen.iter().map(|(_, section, _)| *section).collect();
    assert_eq!(sections.len(), SECTIONS.len());
}

/// From what a recording says: everything goes on by itself, and then to its slot.
fn is_accepted(catalogue: &Catalogue, built: &Built) -> Result<bool, Refusal> {
    let (stash, gun) = (&built.locker.stash, built.gun);
    let mut bench = Stash::new(Size::new(60, 60));
    let item = catalogue.new_item(&stash.get(gun).unwrap().item.kind);
    let id = bench.add_anywhere(&item, Grid::Stash, catalogue).unwrap();
    let mut left: Vec<_> = stash.fitted(gun).collect();
    while !left.is_empty() {
        let before = left.len();
        left.retain(|(at, _, on)| {
            let place = Place::Fitted { to: id, at: *at };
            let new = catalogue.new_item(&on.item.kind);
            bench.add(new, place, catalogue).is_err()
        });
        assert!(left.len() < before);
    }
    let slots = book::named(&built.locker.gun(gun).unwrap()).slots;
    let slots = slots.iter().map(|(name, slot)| (name.as_str(), *slot));
    bench.seat_at(id, slots, catalogue)
}

#[test]
fn every_section_goes_into_every_hole_and_stays_there() {
    let folder = std::env::temp_dir().join(format!("backup-sections-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut many = 0;
    each(|name, mut built| {
        let all = built.locker.catalogue.clone();
        let [mount, on] = built.places;
        let (own, usual) = (built.section(), built.slot(on));
        let holes = built.holes();
        assert!(holes.contains(&own.slot), "{name}");
        // Whoever has no hole written down has it where it always was.
        let things = things::things(&built.locker, |_| true);
        let mut old = things.clone();
        let parts = old.iter_mut().flat_map(|thing| &mut thing.on);
        parts.for_each(|(_, part)| part.slot = None);
        let made = built.locker.made.clone();
        let old = things::stash(&old, &made, &all).unwrap();
        assert_eq!(things::of_stash(&old, &all, |_| true), things, "{name}");

        let last = holes[holes.len() - 1];
        for hole in &holes {
            built.locker.stash.slide(own.id, *hole, &all).unwrap();
            many += 1;
            assert_eq!(
                (built.slot(mount), built.slot(on)),
                (*hole, usual),
                "{name}"
            );
            assert_eq!(is_accepted(&all, &built), Ok(true), "{name}");

            let things = things::things(&built.locker, |_| true);
            let text = serde_json::to_string(&things).unwrap();
            let read: Vec<things::Thing> = serde_json::from_str(&text).unwrap();
            let again = things::stash(&read, &made, &all).unwrap();
            assert_eq!(things::of_stash(&again, &all, |_| true), things, "{name}");
        }
        let mut kept = Locker::of(&folder).unwrap();
        kept.stash = built.locker.stash.clone();
        kept.save();
        let kept = Locker::of(&folder).unwrap();
        let gun = kept
            .stash
            .things()
            .find(|(_, one)| placeholders::is_gun(&one.item.kind));
        let gun = gun.unwrap().0;
        assert_eq!(kept.gun(gun), built.locker.gun(built.gun), "{name}");

        // What is on it cannot go on without it, and that is said.
        let part = clamped(&built.locker, built.gun).into_iter();
        let part = { part }.find(|part| part.place == on).unwrap();
        let why = why::can_be(&built.locker, built.gun, &part, Slots::MOST - 1);
        let says = why.unwrap_err().says;
        assert_eq!(
            says, "It ends here, but the rail can be moved too",
            "{name}"
        );

        // Beyond the last there is nothing to hold it, whoever says so.
        let beyond = built.locker.stash.slide(own.id, last + 1, &all);
        assert_eq!(beyond, Err(Refusal::NoSlot), "{name}");
        let why = why::can_be(&built.locker, built.gun, &own, last + 1);
        assert_eq!(why.unwrap_err().says, "The holes end here", "{name}");
        let slots = [(mount, last + 1)];
        let could = built.locker.stash.seat_at(built.gun, slots, &all);
        assert_eq!(could, Ok(false), "{name}");
    });
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(many > 300, "{many}");
}

/// A section that is dragged to another hole with a laser on it, built, and put back with the arrows.
#[test]
fn a_section_is_dragged_with_what_is_on_it() {
    let parts = [
        ("right_mount", "em_lock_short_rail"),
        ("right", "lazer_box"),
    ];
    let (mut locker, gun) = with("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    frame(&mut bench, at((300.0, 100.0)), &mut locker);
    // Nobody has to know of it: the button is there before anything is done.
    assert_eq!(bench.offers().map(|line| line.side), Some(Side::RightHoles));
    let button = begins(bench.parts.as_ref().unwrap());
    let click = Input {
        click: true,
        holding: true,
        ..at((button.x + 40.0, button.y + 6.0))
    };
    for input in [click, at(click.pointer), at(click.pointer)] {
        frame(&mut bench, input, &mut locker);
        assert_eq!(
            bench.moves().map(|part| part.place),
            Some("right_mount".into())
        );
    }
    let (hole, laser) = (slot(&bench, "right_mount"), slot(&bench, "right"));
    let seen = |bench: &Gunbench| {
        let line = bench.rails.on(Side::Right).unwrap();
        line.at(slot(bench, "right")).unwrap().z
    };
    let before = seen(&bench);
    let to = if hole == 0 { 3 } else { 0 };
    let ghost = drag(&mut bench, &mut locker, "right_mount", to).unwrap();
    assert_eq!((ghost.slot, ghost.why), (to, None));
    assert_eq!(slot(&bench, "right_mount"), to);
    assert_eq!(
        slot(&bench, "right"),
        laser,
        "it keeps its place on the rail"
    );
    assert_eq!(seen(&bench) > before, to < hole, "and goes along with it");

    let beyond = bench
        .rails
        .on(Side::RightHoles)
        .unwrap()
        .slots
        .last()
        .unwrap();
    let why = drag(&mut bench, &mut locker, "right_mount", beyond);
    assert_eq!(why.unwrap().why.unwrap().says, "The holes end here");
    assert_eq!(slot(&bench, "right_mount"), to);

    let plan = bench.plan.clone().unwrap();
    assert!(!plan.is_done() && plan.total == 0 && plan.slid.len() == 1);
    assert!(plan.build(&mut locker).is_some());
    bench.look(&locker, WIDTH);
    assert!(bench.plan.as_ref().unwrap().is_done());
    let own = clamped(&locker, gun);
    let section = own.iter().find(|part| part.place == "right_mount");
    assert_eq!(section.unwrap().slot, to);

    // From the right the front is on the right.
    let ahead = Input {
        right: true,
        ..Input::default()
    };
    let back = Input {
        left: true,
        ..Input::default()
    };
    let by = if to < hole { ahead } else { back };
    for _ in 0..to.abs_diff(hole) {
        frame(&mut bench, by, &mut locker);
    }
    assert_eq!(slot(&bench, "right_mount"), hole);
}

/// An empty row of holes is no rail to slide anything on, and says what to do.
#[test]
fn without_a_section_there_is_nothing_to_move() {
    let (mut locker, gun) = with("placeholder:mk7", &[]);
    let mut bench = bench(&locker, gun);
    frame(&mut bench, at((300.0, 100.0)), &mut locker);
    assert!(bench.offers().is_none());
    let (_, draft, id) = bench.seen().unwrap();
    let kind = &draft.after.stash.get(id).unwrap().item;
    let mounts = &draft.after.catalogue.kind(kind).unwrap().mounts;
    let holes = mounts.iter().position(|mount| mount.name == "right_mount");
    let holes = holes.unwrap() as u8;
    bench.parts.as_mut().unwrap().choose(Some(holes));
    assert!(bench.waits_for_a_section() && bench.offers().is_none());
    bench.bring_to(holes);
    assert!(bench.parts.as_ref().unwrap().nearer() >= ZOOMED);
    bench.try_out(holes, Some("placeholder:em_lock_short_rail"), &locker);
    bench.look(&locker, WIDTH);
    assert!(!bench.waits_for_a_section());
    assert_eq!(bench.offers().map(|line| line.side), Some(Side::RightHoles));
}

/// Whoever moves a section below the gun moves the grip on it, and the hand has to get there.
#[test]
fn a_grip_on_a_section_is_never_out_of_reach() {
    let mut refused = 0;
    each(|name, built| {
        if built.places[1] != "under" {
            return;
        }
        let (own, now) = (built.section(), built.locker.gun(built.gun).unwrap());
        for hole in built.holes() {
            let gun = now.clone().in_slot("under_mount", hole);
            let is_reached = crate::render::hands::front::is_reached(&gun, "under").unwrap();
            let why = why::can_be(&built.locker, built.gun, &own, hole);
            assert_eq!(why.is_ok(), is_reached, "{name} in {hole}: {why:?}");
            refused += usize::from(!is_reached);
        }
    });
    println!("{refused} out of reach");
}

/// The gun is turned and comes closer for it. That alone moves nothing to another hole or slot.
#[test]
fn what_is_pulled_stays_until_the_pointer_goes_on() {
    let parts = [
        ("right_mount", "em_lock_short_rail"),
        ("right", "lazer_box"),
    ];
    let (mut locker, gun) = with("placeholder:mk7", &parts);
    for place in ["right_mount", "right"] {
        let mut bench = bench(&locker, gun);
        frame(&mut bench, at((300.0, 100.0)), &mut locker);
        let on = bench.on_rails();
        let part = on.iter().find(|part| part.place == place).unwrap().clone();
        let line = bench.rails.on(part.side).unwrap();
        let parts = bench.parts.as_ref().unwrap();
        let (x, y) = parts.seen_at(line.at(part.slot).unwrap());
        bench.take(part.at, Some((x, y)));
        for by in [0.0, 1.0, 3.5] {
            let held = Input {
                holding: true,
                ..at((x + by, y))
            };
            frame(&mut bench, held, &mut locker);
            let ghost = bench.placing.as_ref().unwrap().ghost.as_ref();
            let to = ghost.map_or(part.slot, |ghost| ghost.slot);
            assert!(to.abs_diff(part.slot) <= 1, "{place}: {to} {}", part.slot);
        }
    }
}
