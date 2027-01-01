mod sections;

use std::collections::BTreeMap;

use backup_sim::character::Stats;
use backup_sim::stash::{Grid, Item, Size, Slots, Stash};

use super::*;
use crate::content::placeholders;
use crate::menus::gunbench::plan::Design;
use crate::menus::input::Typed;
use crate::menus::stash::parts::marks::marks;

const WIDTH: f32 = 427.0;
/// What is tried on the rails of every gun, by the places.
const PARTS: [(&str, &str); 9] = [
    ("sight", "red_dot"),
    ("magnifier", "eyeotek_g30"),
    ("canted", "side_eye"),
    ("right_mount", "em_lock_long_rail"),
    ("left_mount", "em_lock_long_rail"),
    ("under_mount", "em_lock_long_rail"),
    ("right", "lazer_box"),
    ("left", "shurfire_torch"),
    ("under", "slanted_foregrip"),
];

/// Somebody with this gun as it comes, and as many of these parts on it as there is room for.
fn with(gun: &str, parts: &[(&str, &str)]) -> (Locker, Id) {
    let mut locker = Locker::unsaved().unwrap();
    locker.charisma = Stats::MOST;
    locker.money = 100_000;
    locker.made.insert("core:gunbench".into());
    let all = locker.catalogue.clone();
    locker.stash = Stash::new(Size::new(60, 60));
    let new = all.new_item(gun);
    let id = locker.stash.add_anywhere(&new, Grid::Stash, &all).unwrap();
    placeholders::fit_usual(&mut locker.stash, id, &all).unwrap();
    let design = plan::design(&locker, id).unwrap();
    let mounts = all.kind(&new).unwrap().mounts.clone();
    for (place, part) in parts {
        let now = plan::design(&locker, id).unwrap();
        let at = mounts.iter().position(|mount| mount.name == *place);
        let Some(at) = at else { continue };
        let kind = format!("placeholder:{part}");
        let Some(mut with) = now.with(at as u8, Some(&kind), &all) else {
            continue;
        };
        // What it comes with stays.
        if design.on.keys().any(|at| !with.on.contains_key(at)) {
            continue;
        }
        with.slots.clear();
        for (at, kind) in &with.on {
            if now.on.get(at) != Some(kind) {
                let item: Item = all.new_item(kind);
                locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
            }
        }
        let plan = Plan::of(&locker, Some(id), &with);
        if plan.problems.is_empty() {
            locker.stash = plan.after.stash;
        }
    }
    (locker, id)
}

fn bench(locker: &Locker, gun: Id) -> Gunbench {
    let mut bench = Gunbench::open(locker);
    bench.put_on(gun, locker);
    bench.look(locker, WIDTH);
    bench
}

/// The same for a moment, until the gun is where it goes.
fn frame(bench: &mut Gunbench, input: Input, locker: &mut Locker) {
    let input = Input {
        width: WIDTH,
        ..input
    };
    bench.update((&input, &Typed::default()), locker, Ok(()), 1.0);
}

fn at(pointer: (f32, f32)) -> Input {
    Input {
        pointer,
        ..Input::default()
    }
}

/// The next slot from so far ahead on where a part can be.
fn free(bench: &Gunbench, place: &str, ahead: u8) -> u8 {
    let on = bench.on_rails();
    let part = on.iter().find(|part| part.place == place).unwrap();
    let (_, draft, gun) = bench.seen().unwrap();
    let mut slots = part.slot + ahead..Slots::MOST;
    let fits = |slot: &u8| why::can_be(&draft.after, gun, part, *slot).is_ok();
    slots.find(fits).unwrap()
}

/// A gun with everything on it where it is best.
fn sorted(gun: &str, parts: &[(&str, &str)]) -> (Locker, Id) {
    let (mut locker, id) = with(gun, parts);
    let mut design = plan::design(&locker, id).unwrap();
    design.slots = all_placed(&locker, id).unwrap();
    let plan = Plan::of(&locker, Some(id), &design);
    locker.stash = plan.after.stash;
    (locker, id)
}

fn slot(bench: &Gunbench, place: &str) -> u8 {
    let on = bench.on_rails();
    on.iter().find(|part| part.place == place).unwrap().slot
}

/// Drag what is chosen from where it is to a slot, and say what its ghost was there.
fn drag(bench: &mut Gunbench, locker: &mut Locker, place: &str, to: u8) -> Option<Ghost> {
    drag_past(bench, locker, place, (to, 0.0))
}

/// The same, and so many pixels on towards the front.
fn drag_past(
    bench: &mut Gunbench,
    locker: &mut Locker,
    place: &str,
    (to, past): (u8, f32),
) -> Option<Ghost> {
    let on = bench.on_rails();
    let part = on.iter().find(|part| part.place == place).unwrap().clone();
    bench.take(part.at, None);
    let held = Input {
        holding: true,
        ..at((300.0, 100.0))
    };
    frame(bench, held, locker);
    let parts = bench.parts.as_ref().unwrap();
    let line = bench.rails.on(part.side).unwrap();
    let (x, y) = parts.seen_at(line.at(to).unwrap());
    let [rear, front] = line.ends().unwrap().map(|end| parts.seen_at(end).0);
    let pointer = (x + past * (front - rear).signum(), y);
    frame(bench, Input { pointer, ..held }, locker);
    let ghost = bench.placing.as_ref().unwrap().ghost.clone();
    frame(bench, at(pointer), locker);
    ghost
}

/// That each is held by its rail and no two are over the same slots, without the rules that did it.
fn is_sound(locker: &Locker, gun: Id, name: &str) {
    for side in Side::ALL {
        let rail = locker.stash.rail(gun, side, &locker.catalogue);
        let mut taken = Slots::NONE;
        for part in clamped(locker, gun) {
            if part.side != side {
                continue;
            }
            assert!(part.reach.fits(part.slot, rail, taken), "{name}: {part:?}");
            taken = taken.with(part.reach.covered(part.slot));
        }
    }
}

#[test]
fn every_gun_gets_everything_in_its_place() {
    let mut most = 0;
    for gun in placeholders::weapons() {
        let (mut locker, id) = with(gun, &PARTS);
        let before = clamped(&locker, id);
        most = most.max(before.len());
        let slots = all_placed(&locker, id).unwrap_or_else(|| panic!("{gun}: no room"));
        assert_eq!(slots.len(), before.len(), "{gun}");
        let mut design = plan::design(&locker, id).unwrap();
        design.slots = slots.clone();
        let plan = Plan::of(&locker, Some(id), &design);
        assert_eq!(plan.problems, Vec::<String>::new(), "{gun}");
        is_sound(&plan.after, id, gun);
        let now = clamped(&plan.after, id);
        println!(
            "{gun}: {:?}",
            now.iter()
                .map(|part| (part.place.as_str(), part.slot))
                .collect::<Vec<_>>()
        );
        assert_eq!(plan::design(&plan.after, id).unwrap().slots, slots, "{gun}");
        let of = |place: &str| now.iter().find(|part| part.place == place);
        if let (Some(lens), Some(sight)) = (of("magnifier"), of("sight")) {
            assert!(lens.slot < sight.slot, "{gun}");
        }
        // Asked once more, nothing moves.
        locker.stash = plan.after.stash;
        assert_eq!(all_placed(&locker, id), Some(slots), "{gun}");
    }
    assert!(most >= 5, "only {most} parts on the rails of any gun");
}

/// With every rail of every gun: it is known where each slot is, one 10 mm ahead of the other.
#[test]
fn every_rail_is_found_on_every_gun() {
    let mut found = BTreeMap::new();
    for gun in placeholders::weapons() {
        let (locker, id) = with(gun, &PARTS);
        let rails = Rails::of(&locker, id).unwrap();
        for side in Side::ALL {
            let slots = locker.stash.rail(id, side, &locker.catalogue);
            assert_eq!(
                rails.on(side).is_some(),
                !slots.is_empty(),
                "{gun} {side:?}"
            );
            let Some(line) = rails.on(side) else { continue };
            *found.entry(side).or_insert(0) += 1;
            let [rear, front] = line.ends().unwrap();
            assert!(front.z < rear.z || slots.count() == 1, "{gun} {side:?}");
            let all: Vec<Vec3> = slots.each().map(|slot| line.at(slot).unwrap()).collect();
            for pair in all.windows(2) {
                assert!(pair[1].z < pair[0].z, "{gun} {side:?}");
            }
        }
    }
    assert_eq!(found.len(), Side::ALL.len(), "{found:?}");
    assert!(found.values().all(|many| *many > 3), "{found:?}");
}

#[test]
fn a_part_snaps_to_slots_and_stays_where_it_is_let_go_of() {
    let (mut locker, gun) = with("placeholder:mk4", &[("sight", "red_dot")]);
    let mut bench = bench(&locker, gun);
    let to = free(&bench, "sight", 9);
    let ghost = drag(&mut bench, &mut locker, "sight", to).unwrap();
    assert_eq!(ghost.why, None);
    let now = ghost.to.slot;
    assert!(now.abs_diff(to) <= 2, "{now} {to}");
    assert_eq!(slot(&bench, "sight"), now);
    // Nothing is done to the player's gun before it is built, which costs nothing.
    let plan = bench.plan.clone().unwrap();
    assert!(!plan.is_done() && plan.total == 0 && plan.slid.len() == 1);
    assert!(plan.build(&mut locker).is_some());
    let own = clamped(&locker, gun);
    let sight = own.iter().find(|part| part.place == "sight").unwrap();
    assert_eq!(sight.slot, now);
    bench.look(&locker, WIDTH);
    assert!(bench.plan.as_ref().unwrap().is_done());
}

/// Near a good spot it is that one, and elsewhere the nearest slot.
#[test]
fn good_spots_draw_a_part_to_them() {
    let (mut locker, gun) = with("placeholder:mk7", &[("sight", "red_dot")]);
    let mut bench = bench(&locker, gun);
    bench.place_on(Side::Top, None);
    frame(&mut bench, at((300.0, 100.0)), &mut locker);
    let good = bench.placing.as_ref().unwrap().good.clone();
    assert_eq!(good.len(), 3, "{good:?}");
    let (parts, line) = (
        bench.parts.as_ref().unwrap(),
        bench.rails.on(Side::Top).unwrap(),
    );
    let sight = bench.moves().unwrap();
    let along = Along::of(&locker, gun, &sight);
    let snapped = |to| {
        let to = along.nearest((parts, &bench.rails), &good, to);
        to.map(|to| to.slot)
    };
    let (x, y) = parts.seen_at(line.at(good[1].slot).unwrap());
    let next = parts.seen_at(line.at(good[1].slot + 1).unwrap()).0 - x;
    for by in [-0.7, 0.0, 0.7] {
        let slot = snapped((x + by * next, y - 20.0));
        assert_eq!(slot, Some(good[1].slot));
    }
    // The slot beside it can be had as well.
    let slot = snapped((x + next, y));
    assert_eq!(slot, Some(good[1].slot + 1));
    let slot = snapped((x + 12.0, y)).unwrap();
    assert!(good.iter().all(|good| good.slot != slot));
    let nearest = line.nearest(parts, (x + 12.0, y)).unwrap();
    // There is a gap at the end of the receiver, and it goes beside that.
    assert!(nearest.0.abs_diff(slot) <= 1);
    assert_eq!(snapped((x, y - 200.0)), None);
}

#[test]
fn a_red_ghost_says_what_is_in_the_way_and_changes_nothing() {
    let parts = [("sight", "red_dot"), ("canted", "side_eye")];
    let (mut locker, gun) = sorted("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    let (sight, canted) = (slot(&bench, "sight"), slot(&bench, "canted"));
    let why = drag(&mut bench, &mut locker, "sight", canted).unwrap().why;
    let name = placeholders::looks("placeholder:side_eye").name;
    assert_eq!(why.unwrap().says, format!("{name} is in the way"));
    assert_eq!(slot(&bench, "sight"), sight);
    assert!(bench.plan.as_ref().unwrap().slid.is_empty());
    let (said, is_good) = bench.placing.as_ref().unwrap().says.clone().unwrap();
    assert_eq!((said, is_good), (format!("{name} is in the way"), false));
}

/// Pulled past either end of any rail, a part is in the last slot there, and its ghost is none that says no.
/// The same goes for gaps.
#[test]
fn a_part_stays_on_its_rail_however_far_it_is_pulled() {
    let mut seen = Vec::new();
    for gun in ["placeholder:mk4", "placeholder:mk7"] {
        for one in &PARTS {
            // What is beside or below needs a section there.
            let mount = PARTS
                .iter()
                .find(|(place, _)| *place == format!("{}_mount", one.0));
            let parts: Vec<_> = mount.into_iter().chain([one]).copied().collect();
            let (mut locker, id) = with(gun, &parts);
            let mut bench = bench(&locker, id);
            let on = bench.on_rails();
            let Some(part) = on.iter().find(|part| part.place == one.0).cloned() else {
                continue;
            };
            for other in on
                .iter()
                .filter(|on| on.side == part.side && on.at != part.at)
            {
                bench.try_out(other.at, None, &locker);
            }
            bench.look(&locker, WIDTH);
            // Some are only there with what was taken off.
            if bench.on_rails().iter().all(|on| on.at != part.at) {
                continue;
            }
            let rail = bench.seen().map(|(_, draft, id)| {
                let all = &draft.after.catalogue;
                draft.after.stash.rail(id, part.side, all)
            });
            let rail = rail.unwrap();
            let line = bench.rails.on(part.side).unwrap().clone();
            let fits = |slot: &u8| part.reach.fits(*slot, rail, Slots::NONE);
            let ends = [line.slots.first().unwrap(), line.slots.last().unwrap()];
            for (end, past) in ends.into_iter().zip([-60.0, 60.0]) {
                let ghost = drag_past(&mut bench, &mut locker, one.0, (end, past)).unwrap();
                assert!(fits(&ghost.to.slot), "{gun} {one:?} {ghost:?}");
                let why = ghost.why.map(|why| why.short);
                assert!(why != Some("No room"), "{gun} {one:?} {why:?}");
                seen.push(part.side);
            }
            for slot in line.slots.each().step_by(3) {
                let ghost = drag(&mut bench, &mut locker, one.0, slot).unwrap();
                assert!(fits(&ghost.to.slot), "{gun} {one:?} {ghost:?}");
                assert!(ghost.why.is_none_or(|why| why.short != "No room"));
            }
        }
    }
    for side in Side::ALL {
        assert!(seen.contains(&side), "{side:?}");
    }
}

/// A scope stays as far from the eye as real ones are, and so much is told.
#[test]
fn a_scope_cannot_be_at_the_eye() {
    let parts = [("sight", "spurr_mount"), ("scope", "nightfarce_attacker")];
    let (mut locker, gun) = sorted("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    let usual = slot(&bench, "sight");
    assert_eq!(usual, 10);
    let on = bench.on_rails();
    let part = on.iter().find(|part| part.place == "sight").unwrap();
    for near in [5, 7] {
        let why = why::can_be(&locker, gun, part, near).unwrap_err();
        assert_eq!(why.short, "Too close to your eye");
    }
    assert_eq!(why::can_be(&locker, gun, part, 8), Ok(()));
    // It does not snap to one of those either.
    drag(&mut bench, &mut locker, "sight", 3);
    assert!(slot(&bench, "sight") >= 8);
}

/// A magnifier is never ahead of a sight, and that is told as well.
#[test]
fn what_goes_behind_the_others_says_so() {
    let parts = [("sight", "red_dot"), ("magnifier", "eyeotek_g30")];
    let (locker, gun) = with("placeholder:mk7", &parts);
    let on = clamped(&locker, gun);
    let of = |place: &str| on.iter().find(|part| part.place == place).unwrap();
    let (lens, sight) = (of("magnifier"), of("sight"));
    let rail = locker.stash.rail(gun, Side::Top, &locker.catalogue);
    let ahead = (0..Slots::MOST)
        .rev()
        .find(|slot| lens.reach.fits(*slot, rail, Slots::NONE));
    let why = why::can_be(&locker, gun, lens, ahead.unwrap()).unwrap_err();
    let name = placeholders::looks(&sight.kind).name;
    assert_eq!(why.says, format!("It goes behind {name}"));
}

/// With the arrows: one slot at a time, and past what is in the way.
#[test]
fn the_arrows_move_it_by_one_slot_and_past_another_part() {
    let parts = [("sight", "red_dot"), ("canted", "side_eye")];
    let (mut locker, gun) = sorted("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    let search = Input {
        search: true,
        ..Input::default()
    };
    frame(&mut bench, search, &mut locker);
    while bench.moves().unwrap().place != "sight" {
        let down = Input {
            down: true,
            ..Input::default()
        };
        frame(&mut bench, down, &mut locker);
    }
    let right = Input {
        right: true,
        ..Input::default()
    };
    let canted = slot(&bench, "canted");
    let mut before = slot(&bench, "sight");
    assert!(before < canted);
    let mut was_red = false;
    for _ in 0..60 {
        frame(&mut bench, right, &mut locker);
        let now = slot(&bench, "sight");
        let ghost = bench.placing.as_ref().unwrap().ghost.clone();
        match ghost {
            Some(ghost) => {
                assert!(ghost.why.is_some() && now == before);
                was_red = true;
            }
            None => assert!(now == before + 1 || was_red, "{before} {now}"),
        }
        before = now;
        if now > canted {
            break;
        }
    }
    assert!(was_red && before > canted, "{before} {canted}");
    assert_eq!(slot(&bench, "canted"), canted);
    assert!(bench.back() && bench.placing.is_none(), "Escape ends it");
}

/// Nothing is there until one is near, and then it is for the rail that is pointed at.
#[test]
fn the_button_is_there_once_one_zooms_in_on_a_rail() {
    let parts = [
        ("right_mount", "em_lock_short_rail"),
        ("right", "lazer_box"),
    ];
    let (mut locker, gun) = with("placeholder:mk7", &parts);
    let mut bench = bench(&locker, gun);
    let rails = bench.rails.0.iter().filter(|line| !line.side.is_holes());
    assert_eq!(rails.count(), 2, "on top and on the section");
    for side in [Side::Top, Side::Right, Side::RightHoles] {
        bench.parts = None;
        bench.look(&locker, WIDTH);
        frame(&mut bench, at((300.0, 100.0)), &mut locker);
        let offered = bench.offers().map(|line| line.side);
        assert_eq!(offered, Some(Side::RightHoles), "the section can be moved");
        let line = bench.rails.on(side).unwrap().clone();
        let middle = match side.is_holes() {
            // Some of them are under the section.
            true => {
                let own = slot(&bench, "right_mount");
                line.slots.each().max_by_key(|hole| hole.abs_diff(own))
            }
            false => line.slots.each().nth(line.slots.count() as usize / 2),
        };
        for _ in 0..3 {
            let parts = bench.parts.as_ref().unwrap();
            let pointer = parts.seen_at(line.at(middle.unwrap()).unwrap());
            let wheel = Input {
                wheel: 1.0,
                ..at(pointer)
            };
            frame(&mut bench, wheel, &mut locker);
        }
        assert_eq!(bench.offers().map(|line| line.side), Some(side));
        let button = begins(bench.parts.as_ref().unwrap());
        let click = Input {
            click: true,
            ..at((button.x + 4.0, button.y + 4.0))
        };
        frame(&mut bench, click, &mut locker);
        assert_eq!(bench.placing.as_ref().map(|now| now.side), Some(side));
        assert_eq!(bench.moves().map(|part| part.side), Some(side));
    }
}

#[test]
fn designs_and_presets_know_the_slots() {
    let parts = [("sight", "red_dot"), ("under", "slanted_foregrip")];
    let (mut locker, gun) = with("placeholder:mk4", &parts);
    let design = plan::design(&locker, gun).unwrap();
    assert_eq!(design.slots.len(), clamped(&locker, gun).len());
    let all = locker.catalogue.clone();
    let mut moved = design.clone();
    let sight = clamped(&locker, gun);
    let sight = sight.iter().find(|part| part.place == "sight").unwrap();
    let to = free(&bench(&locker, gun), "sight", 5);
    moved.slots.insert(sight.at, to);
    let preset = moved.preset("Ahead".into(), &all);
    assert_eq!(preset.slots["sight"], to);
    let (again, lost) = Design::of(&preset, &all);
    assert_eq!((&again, lost.len()), (&moved, 0));

    // Only the slot is another one, and that is something to build.
    let plan = Plan::of(&locker, Some(gun), &again);
    assert!(!plan.is_done() && plan.lines.is_empty() && plan.off.is_empty());
    assert!(Plan::of(&locker, Some(gun), &design).is_done());
    let deal = plan.build(&mut locker);
    assert_eq!(deal, Some(crate::trade::Deal::Arrange));
    assert_eq!(plan::design(&locker, gun).unwrap(), moved);

    // One from before there were slots leaves everything where it is.
    let old = crate::storage::presets::Preset {
        slots: BTreeMap::new(),
        ..preset
    };
    let (old, _) = Design::of(&old, &all);
    assert!(old.slots.is_empty());
    assert!(Plan::of(&locker, Some(gun), &old).is_done());

    // Without that gun, a new one has them too.
    let other = with("placeholder:mk4", &[]).0;
    let plan = Plan::of(&other, None, &again);
    if let Some(gun) = plan.gun.filter(|_| plan.problems.is_empty()) {
        assert_eq!(plan::design(&plan.after, gun).unwrap().slots, moved.slots);
    }
    // Something else there begins where it goes by itself.
    let with = moved.with(sight.at, Some("placeholder:mk4_irons"), &all);
    assert!(!with.unwrap().slots.contains_key(&sight.at));
}

/// What was just clicked in the list goes on along the rail as long as the button is down.
#[test]
fn a_new_part_is_dragged_from_the_list_to_its_slot() {
    let (mut locker, gun) = with("placeholder:mk7", &[]);
    let all = locker.catalogue.clone();
    let new = all.new_item("placeholder:red_dot");
    locker.stash.add_anywhere(&new, Grid::Stash, &all).unwrap();
    let mut bench = bench(&locker, gun);
    let sight = bench.on_rails();
    let sight = sight.iter().find(|part| part.place == "sight").unwrap().at;
    bench.parts.as_mut().unwrap().choose(Some(sight));
    frame(&mut bench, at((300.0, 20.0)), &mut locker);
    let parts = bench.parts.as_ref().unwrap();
    let room = parts.room();
    let is_it = |y: &i32| {
        let told = parts.row_at((room.x + 20.0, *y as f32));
        told.is_some_and(|told| match told {
            crate::menus::stash::drag::Subject::Thing(id) => {
                let thing = bench.draft.as_ref().unwrap().after.stash.get(id);
                thing.unwrap().item.kind == "placeholder:red_dot"
            }
            _ => false,
        })
    };
    let y = (0..240).find(is_it).expect("it is in the list") as f32;
    let press = Input {
        click: true,
        holding: true,
        ..at((room.x + 20.0, y + 2.0))
    };
    frame(&mut bench, press, &mut locker);
    let held = Input {
        holding: true,
        ..at((room.x + 30.0, y - 20.0))
    };
    frame(&mut bench, held, &mut locker);
    assert!(bench.placing.is_some());
    let line = bench.rails.on(Side::Top).unwrap();
    let first = line.slots.first().unwrap();
    let to = bench.parts.as_ref().unwrap();
    let pointer = to.seen_at(line.at(first + 25).unwrap());
    frame(&mut bench, Input { pointer, ..held }, &mut locker);
    frame(&mut bench, at(pointer), &mut locker);
    let on = bench.moves().unwrap();
    assert_eq!(on.kind, "placeholder:red_dot");
    assert!(on.slot.abs_diff(first + 25) <= 2, "{} {first}", on.slot);
}

/// Every line below the gun has room for it, in the narrowest picture as well, whatever is in the way.
#[test]
fn what_is_told_fits() {
    use crate::menus::stash::panel::small;
    let parts = Parts::on_the_bench(1, 96.0, 320.0);
    let wide = parts.middle().wide - 6.0;
    let all = placeholders::catalogue().unwrap();
    for (kind, _) in placeholders::tagged().unwrap() {
        let on_a_rail = all.kind(&all.new_item(kind));
        if on_a_rail.is_none_or(|kind| kind.reach.is_none()) {
            continue;
        }
        let name = placeholders::looks(kind).name;
        let goes = [
            format!("{name} is in the way"),
            format!("It goes behind {name}"),
        ];
        for words in goes {
            assert!(small::lines(&words, wide).len() <= 2, "{words}");
        }
        // What can be done has the line that is left below the longest name.
        for slot in ["B88", "Hole 88"] {
            let words = format!("{name}: {slot}");
            assert!(small::lines(&words, wide).len() <= 2, "{words}");
        }
    }
    for words in view::HOW_TO {
        assert_eq!(small::lines(words, wide).len(), 1, "{words}");
    }
    let rows = (buttons(&parts)[0].y - parts.foot().y - 4.0) / small::LINE;
    assert!(rows >= 3.0, "{rows}");
}

/// A part is cut out of its gun without a voxel being lost, and is ready as its own ghost.
#[test]
fn a_part_is_moved_by_itself() {
    for gun in ["placeholder:mk4", "placeholder:mk7"] {
        let (locker, id) = with(gun, &PARTS);
        let shown = Shown::of(id, &locker).unwrap();
        for part in clamped(&locker, id) {
            let made = carried::Carried::of(&(shown.clone(), part.place.clone())).unwrap();
            assert!(!made.part.is_empty(), "{gun} {}", part.place);
            assert!(made.part.len() <= 4 && made.gun.len() <= 12, "{gun}");
            let size = |meshes: &[crate::render::voxel::MeshArrays]| {
                meshes.iter().map(|m| m.vertices.len()).sum::<usize>()
            };
            assert!(size(&made.gun) > size(&made.part), "{gun}");
        }
    }
}

/// How far apart marks are seen at least, in pixels.
const APART: f32 = 6.0;

#[test]
fn every_rail_has_its_marks_on_it_and_apart() {
    for (gun, parts) in [
        ("placeholder:mk4", &PARTS[..0]),
        ("placeholder:mk4", &PARTS[..6]),
    ] {
        let (locker, id) = with(gun, parts);
        let bench = bench(&locker, id);
        let (parts, draft, on) = bench.seen().unwrap();
        let all = &draft.after.catalogue;
        let mounts = &all.kind(&all.new_item(gun)).unwrap().mounts;
        let marks = marks(&draft.after, on, &bench.rails, parts.apart());
        let fitted: Vec<u8> = draft.after.stash.fitted(on).map(|(at, ..)| at).collect();
        let mut seen: Vec<(&str, (f32, f32))> = Vec::new();
        for (at, mount) in (0..).zip(mounts) {
            let Some(line) = mount.side.and_then(|side| bench.rails.on(side)) else {
                continue;
            };
            if marks.without.contains(&at) {
                continue;
            }
            let point = marks.at[&at];
            assert!(
                line.slots.each().any(|slot| line.at(slot) == Some(point)),
                "{}",
                mount.name
            );
            if fitted.contains(&at) {
                continue;
            }
            let (x, y) = parts.seen_at(point);
            for (other, (a, b)) in &seen {
                assert!(
                    (a - x).abs().max((b - y).abs()) >= APART,
                    "{} and {other}",
                    mount.name
                );
            }
            // And none is moved away from there.
            let shown = parts.marked_at(at).unwrap();
            assert!((shown.0 - x).hypot(shown.1 - y) < 0.5, "{}", mount.name);
            seen.push((&mount.name, (x, y)));
        }
        assert!(!seen.is_empty());
    }
}

#[test]
fn a_click_on_a_mark_brings_its_rail_and_the_button() {
    let (mut locker, id) = with("placeholder:mk4", &[]);
    let mut bench = bench(&locker, id);
    let (parts, draft, on) = bench.seen().unwrap();
    let all = &draft.after.catalogue;
    let mounts = &all.kind(&all.new_item("placeholder:mk4")).unwrap().mounts;
    let at = mounts
        .iter()
        .position(|mount| mount.name == "canted")
        .unwrap() as u8;
    let point = parts.seen_at(marks(&draft.after, on, &bench.rails, parts.apart()).at[&at]);
    assert!(bench.offers().is_none());
    let click = Input {
        pointer: point,
        click: true,
        ..Input::default()
    };
    frame(&mut bench, click, &mut locker);
    assert_eq!(bench.parts.as_ref().unwrap().chosen_place(), Some(at));
    assert_eq!(bench.offers().unwrap().side, Side::Top);
    assert!(bench.parts.as_ref().unwrap().nearer() >= ZOOMED);
    assert!(bench.back());
    frame(&mut bench, Input::default(), &mut locker);
    assert!(bench.offers().is_none());
}
