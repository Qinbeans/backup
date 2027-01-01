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

        // What is on it cannot go on without it.
        let part = clamped(&built.locker, built.gun).into_iter();
        let part = { part }.find(|part| part.place == on).unwrap();
        let why = why::can_be(&built.locker, built.gun, &part, Slots::MOST - 1);
        let says = why.unwrap_err().says;
        assert_eq!(says, "The rail ends here", "{name}");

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
    assert_eq!((ghost.to.slot, ghost.why), (to, None));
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
    // Past the last hole it is in the last that there is, and goes back from there.
    let ghost = drag(&mut bench, &mut locker, "right_mount", beyond).unwrap();
    assert!(ghost.why.is_none() && ghost.to.slot <= beyond);
    drag(&mut bench, &mut locker, "right_mount", to);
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
            let to = ghost.map_or(part.slot, |ghost| ghost.to.slot);
            assert!(to.abs_diff(part.slot) <= 1, "{place}: {to} {}", part.slot);
        }
    }
}

/// Where a part is along the gun, and the hole that its section is in.
fn stands(bench: &Gunbench, [place, mount]: [&str; 2]) -> (f32, u8) {
    let on = bench.on_rails();
    let part = on.iter().find(|part| part.place == place).unwrap();
    let line = bench.rails.on(part.side).unwrap();
    (line.at(part.slot).unwrap().z, slot(bench, mount))
}

/// Pulled past the end, a part takes its section along as far as there are holes, there and back, and both are
/// let go of as one.
#[test]
fn a_part_takes_its_section_along() {
    let parts = [
        ("handguard", "mk7_long_handguard"),
        ("right_mount", "em_lock_short_rail"),
        ("right", "lazer_box"),
    ];
    let places = ["right", "right_mount"];
    let (mut locker, gun) = with("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    frame(&mut bench, at((300.0, 100.0)), &mut locker);
    let ends = |bench: &Gunbench| {
        let line = bench.rails.on(Side::Right).unwrap();
        (line.slots.first().unwrap(), line.slots.last().unwrap())
    };
    let (first, _) = ends(&bench);
    drag_past(&mut bench, &mut locker, "right", (first, -300.0));
    let (rear, hole) = stands(&bench, places);
    assert_eq!(hole, 0, "all the way back");

    let (_, last) = ends(&bench);
    let ghost = drag_past(&mut bench, &mut locker, "right", (last, 300.0)).unwrap();
    assert_eq!(ghost.why, None);
    let (front, hole) = stands(&bench, places);
    assert_eq!(ghost.to.hole, Some(hole));
    let (_, draft, id) = bench.seen().unwrap();
    let all = &draft.after.catalogue;
    let holes = draft.after.stash.rail(id, Side::RightHoles, all);
    assert_eq!(holes.last(), Some(hole + 1), "as far as there are holes");
    assert!(front < rear);
    assert!(!bench.plan.as_ref().unwrap().slid.is_empty());

    // Only a hole or so, not all the way: the one that is nearest.
    let (first, _) = ends(&bench);
    let line = bench.rails.on(Side::RightHoles).unwrap();
    let seen = |hole| {
        bench
            .parts
            .as_ref()
            .unwrap()
            .seen_at(line.at(hole).unwrap())
            .0
    };
    let apart = (seen(1) - seen(0)).abs();
    let part = clamped(&bench.seen().unwrap().1.after, gun);
    let part = part.iter().find(|part| part.place == "right").unwrap();
    let (_, draft, _) = bench.seen().unwrap();
    let least = Along::of(&draft.after, gun, part).ends()[1].unwrap();
    assert!(least >= first);
    let ghost = drag_past(&mut bench, &mut locker, "right", (least, -apart)).unwrap();
    assert_eq!(ghost.to.hole, Some(hole - 1), "{ghost:?}");
    assert!(
        view::told(&bench)
            .iter()
            .all(|(words, _)| !words.is_empty())
    );
}

/// While it is pulled the ghost is the section with everything on it, where that will be.
#[test]
fn the_ghost_has_the_section_with_it() {
    let parts = [
        ("handguard", "mk7_long_handguard"),
        ("right_mount", "em_lock_short_rail"),
        ("right", "lazer_box"),
    ];
    let (mut locker, gun) = with("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    let on = bench.on_rails();
    let of = |place: &str| on.iter().find(|part| part.place == place).unwrap();
    let own = of("right_mount").slot;
    bench.take(of("right").at, None);
    let held = Input {
        holding: true,
        ..at((300.0, 100.0))
    };
    frame(&mut bench, held, &mut locker);
    let line = bench.rails.on(Side::Right).unwrap();
    let parts = bench.parts.as_ref().unwrap();
    let [(a, _), (b, y)] = line.ends().unwrap().map(|end| parts.seen_at(end));
    let pointer = (b + 300.0 * (b - a).signum(), y);
    frame(&mut bench, Input { pointer, ..held }, &mut locker);
    let hole = bench.placing.as_ref().unwrap().ghost.as_ref().unwrap();
    let hole = hole.to.hole.expect("the section comes along");
    let (wanted, moved) = bench.moved().unwrap();
    let row = bench.rails.on(Side::RightHoles).unwrap();
    let by = row.at(hole).unwrap() - row.at(own).unwrap();
    assert!((moved.unwrap().ghost - by).length() < 1e-5);
    assert_eq!(wanted.1, "right_mount");
    // It is one of those that are made ahead, so that nothing has to be waited for.
    assert!(bench.soon().contains(&wanted));
    assert!(!carried::Carried::of(&wanted).unwrap().part.is_empty());
    assert_eq!(view::told(&bench)[0].0, "The rail comes along");
}

/// With the arrows as well, one hole after the other, and the part goes back before the section does.
#[test]
fn the_arrows_take_the_section_along() {
    let parts = [
        ("handguard", "mk7_long_handguard"),
        ("right_mount", "em_lock_short_rail"),
        ("right", "lazer_box"),
    ];
    let (mut locker, gun) = with("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    frame(&mut bench, at((300.0, 100.0)), &mut locker);
    let right = bench.on_rails();
    let right = right.iter().find(|part| part.place == "right").unwrap().at;
    bench.place_on(Side::Right, Some(right));
    frame(&mut bench, at((300.0, 100.0)), &mut locker);
    // From the right the front is on the right.
    let places = ["right", "right_mount"];
    for is_ahead in [true, false] {
        let arrow = Input {
            right: is_ahead,
            left: !is_ahead,
            ..Input::default()
        };
        let mut came = 0;
        loop {
            let (before, hole) = stands(&bench, places);
            frame(&mut bench, arrow, &mut locker);
            let (now, next) = stands(&bench, places);
            let says = bench.placing.as_ref().unwrap().says.clone();
            let says = says.map(|(says, _)| says);
            if now == before {
                assert_eq!(says.as_deref(), Some("The holes end here"));
                break;
            }
            assert_eq!(now < before, is_ahead);
            assert!(next.abs_diff(hole) <= 1);
            assert_eq!(
                says.as_deref() == Some("The rail comes along"),
                next != hole
            );
            came += u8::from(next != hole);
        }
        assert!(came >= 2, "{came}");
    }
    assert_eq!(slot(&bench, "right_mount"), 0);
}

/// How far behind the front of its handguard the front of a grip is, in millimetres, in every slot from the one
/// where it is now on, with the hole of its section and whether the hand gets there.
fn ahead(locker: &Locker, id: Id) -> Vec<(Option<u8>, u8, f32, bool)> {
    use crate::content::models::{Piece, Shape};
    let on = clamped(locker, id);
    let part = on.iter().find(|part| part.place == "under").unwrap();
    let along = Along::of(locker, id, part);
    let first = To {
        slot: part.slot,
        hole: None,
    };
    let all = std::iter::successors(Some(first), |to| along.next(*to, true));
    all.map(|to| {
        let mut gun = locker.gun(id).unwrap().in_slot("under", to.slot);
        if let Some(hole) = to.hole {
            gun = gun.in_slot("under_mount", hole);
        }
        let shape = Shape::of_gun(&gun).unwrap();
        let front = |place: &str| {
            let of = |one: &&Piece| one.name == place || one.place.as_deref() == Some(place);
            let solid = shape.pieces.iter().filter(of);
            solid.map(|piece| piece.at[2]).min().unwrap()
        };
        let behind = (front("under") - front("handguard")) as f32 * 2.5;
        let why = along.why(locker, id, to);
        if let Some(why) = &why {
            assert_eq!(why.short, "Out of reach", "{to:?}");
        }
        (to.hole, to.slot, behind, why.is_none())
    })
    .collect()
}

/// A long grip below the gun that someone wants as far ahead as it goes: whatever it is pulled to, only the
/// hand that does not get there speaks against it.
#[test]
fn a_tower_goes_ahead_as_far_as_the_hand_does() {
    const TOWER: &str = "placeholder:leaning_tower";
    let (locker, id) = with("placeholder:mk4", &[("under", "leaning_tower")]);
    if clamped(&locker, id)
        .iter()
        .any(|part| part.place == "under")
    {
        println!("as it comes: {:?}", ahead(&locker, id));
    }
    let mut many = 0;
    each(|name, mut built| {
        if !name.starts_with("placeholder:mk4 ") || built.places[1] != "under" {
            return;
        }
        let all = built.locker.catalogue.clone();
        let on = clamped(&built.locker, built.gun);
        let old = on.iter().find(|part| part.place == "under").unwrap();
        let stash = &mut built.locker.stash;
        stash.throw_away(old.id, &all).unwrap();
        let (to, at) = (built.gun, old.at);
        let place = Place::Fitted { to, at };
        stash.add(all.new_item(TOWER), place, &all).unwrap();
        let ways = ahead(&built.locker, built.gun);
        println!("{name}: {ways:?}");
        assert!(ways.iter().any(|(.., is_reached)| *is_reached), "{name}");
        assert!(ways.iter().any(|(hole, ..)| hole.is_some()), "{name}");
        assert!(ways.windows(2).all(|two| two[1].2 < two[0].2), "{name}");
        many += 1;
    });
    assert!(many >= 4, "{many}");
}
