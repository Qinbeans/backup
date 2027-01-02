use backup_sim::character::Stats;
use backup_sim::stash::{Grid, Place, Slot};

use super::super::context::Choice;
use super::super::drag::Drag;
use super::super::layout;
use super::super::panel::small;
use super::*;
use crate::content::placeholders;
use crate::menus::fits::{self, Fits};
use crate::menus::places;

const WIDTH: f32 = 427.0;

/// Somebody who wears a Mk4 as it is sold, and has these parts beside it.
fn with(parts: &[&str]) -> (Locker, Id) {
    let mut locker = Locker::with_a_pistol().unwrap();
    // Traders sell them everything.
    locker.charisma = Stats::MOST;
    let all = locker.catalogue.clone();
    locker.stash = Stash::new(placeholders::STASH_SIZE);
    let mut add = |kind: &str| {
        let item = all.new_item(&format!("placeholder:{kind}"));
        locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap()
    };
    let gun = add("mk4");
    for part in parts {
        add(part);
    }
    placeholders::fit_usual(&mut locker.stash, gun, &all).unwrap();
    let place = Place::Worn(Slot::FirstWeapon);
    locker.stash.put(gun, place, &all).unwrap();
    (locker, gun)
}

fn id(locker: &Locker, kind: &str) -> Id {
    let kind = format!("placeholder:{kind}");
    let mut things = locker.stash.things();
    things
        .find(|(_, packed)| packed.item.kind == kind)
        .unwrap()
        .0
}

/// With its window open.
#[allow(clippy::field_reassign_with_default)] // The others are private.
fn looks_at(locker: &mut Locker, gun: Id) -> Drag {
    let mut drag = Drag::default();
    drag.parts = Some(Parts::new(gun, WIDTH));
    step(&mut drag, locker, |_| {});
    drag
}

fn step(drag: &mut Drag, locker: &mut Locker, change: impl Fn(&mut Input)) -> bool {
    let mut input = Input {
        width: WIDTH,
        pointer: (2.0, 2.0),
        ..Input::default()
    };
    change(&mut input);
    drag.go_on(&input, locker, 0.5)
}

/// Where a place is clicked: on its mark, or on its part if that is seen.
fn mark(drag: &Drag, name: &str) -> (f32, f32) {
    let parts = drag.parts.as_ref().unwrap();
    let spot = parts.places.iter().find(|spot| spot.name == name).unwrap();
    way_to(parts, spot.at).unwrap_or_else(|| panic!("no way to {name}"))
}

fn way_to(parts: &Parts, at: u8) -> Option<(f32, f32)> {
    let mark = parts.marks().into_iter().find(|(place, _)| *place == at);
    let mark = mark.map(|(_, point)| point);
    mark.or_else(|| {
        let all = points(parts.room(), 3).filter(|point| parts.pointed(*point) == Some(at));
        let all: Vec<_> = all.collect();
        all.get(all.len() / 2).copied()
    })
}

fn lies_at(locker: &Locker, id: Id) -> (f32, f32) {
    let place = locker.stash.get(id).unwrap().place;
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let area = layout::area(id, place, layout::Seen::default(), stash, all).unwrap();
    (area.x + 5.0, area.y + 5.0)
}

fn take(drag: &mut Drag, locker: &mut Locker, from: (f32, f32), to: (f32, f32)) {
    let hold = |pointer, click| {
        move |input: &mut Input| {
            (input.pointer, input.click, input.holding) = (pointer, click, true);
        }
    };
    step(drag, locker, hold(from, true));
    step(drag, locker, hold(to, false));
    step(drag, locker, hold(to, false));
}

fn let_go(drag: &mut Drag, locker: &mut Locker, at: (f32, f32)) -> bool {
    step(drag, locker, |input| input.pointer = at)
}

#[test]
fn a_part_is_dropped_on_its_place_or_anywhere_on_the_gun() {
    for is_exact in [true, false] {
        let (mut locker, gun) = with(&["dna_irons"]);
        let irons = id(&locker, "dna_irons");
        let many = locker.stash.things().count();
        let mut drag = looks_at(&mut locker, gun);
        let room = drag.parts.as_ref().unwrap().room();
        let to = match is_exact {
            true => mark(&drag, "Sight"),
            false => (room.x + 8.0, room.y + room.high - 8.0),
        };
        let from = lies_at(&locker, irons);
        take(&mut drag, &mut locker, from, to);
        assert!(let_go(&mut drag, &mut locker, to), "{is_exact}");
        assert_eq!(locker.fitted(gun)["sight"], "placeholder:dna_irons");
        assert_eq!(locker.stash.things().count(), many);
        assert!(drag.parts.is_some());
    }
}

#[test]
fn a_part_is_pulled_out_of_the_window_onto_the_tiles() {
    let (mut locker, gun) = with(&[]);
    let mut drag = looks_at(&mut locker, gun);
    let grip = id(&locker, "gate_grip");
    let many = locker.stash.things().count();
    let (from, (left, top)) = (mark(&drag, "Grip"), layout::grid(Grid::Stash));
    let to = (left + 6.0, top + 6.0);
    take(&mut drag, &mut locker, from, to);
    assert_eq!(drag.held.map(|held| held.id), Some(grip));
    assert!(let_go(&mut drag, &mut locker, to));
    let place = locker.stash.get(grip).unwrap().place;
    assert!(matches!(
        place,
        Place::Tiles {
            grid: Grid::Stash,
            x: 0,
            y: 0,
            ..
        }
    ));
    assert_eq!(locker.stash.things().count(), many);
}

#[test]
fn whatever_ends_a_drag_leaves_everything_where_it_was() {
    let (mut locker, gun) = with(&["dna_irons"]);
    let before = locker.stash.clone();
    let tiles = lies_at(&locker, id(&locker, "dna_irons"));
    for is_from_window in [true, false] {
        let mut drag = looks_at(&mut locker, gun);
        let (from, to) = match is_from_window {
            true => (mark(&drag, "Grip"), tiles),
            false => (tiles, mark(&drag, "Sight")),
        };
        // Esc drops it first, and does not close the window.
        take(&mut drag, &mut locker, from, to);
        assert!(drag.held.is_some());
        assert!(drag.close() && drag.held.is_none() && drag.parts.is_some());
        assert!(!let_go(&mut drag, &mut locker, to));
        assert_eq!(locker.stash, before);
        // The window goes meanwhile.
        drag.parts.as_mut().unwrap().choose(None);
        take(&mut drag, &mut locker, from, to);
        drag.parts = None;
        let nowhere = (2.0, 2.0);
        assert!(!let_go(&mut drag, &mut locker, nowhere));
        assert_eq!(locker.stash, before);
        // The inventory is shut by whatever happens in a raid.
        let mut drag = looks_at(&mut locker, gun);
        drag.in_raid = true;
        take(&mut drag, &mut locker, from, to);
        assert!(drag.deeds.is_empty());
        drop(drag);
        assert_eq!(locker.stash, before);
    }
}

#[test]
fn a_part_that_somebody_else_took_is_not_held_any_more() {
    let (mut locker, gun) = with(&["dna_irons"]);
    let irons = id(&locker, "dna_irons");
    let mut drag = looks_at(&mut locker, gun);
    let (from, to) = (lies_at(&locker, irons), mark(&drag, "Sight"));
    take(&mut drag, &mut locker, from, to);
    let all = locker.catalogue.clone();
    locker.stash.throw_away(irons, &all).unwrap();
    drag.forget(&locker.stash);
    assert!(drag.held.is_none());
    locker.stash.throw_away(gun, &all).unwrap();
    drag.forget(&locker.stash);
    assert!(drag.parts.is_none());
}

#[test]
fn nothing_comes_off_into_a_full_stash_and_nothing_is_lost() {
    let (mut locker, gun) = with(&[]);
    let all = locker.catalogue.clone();
    let bandage = all.new_item("placeholder:bandage");
    while locker
        .stash
        .add_anywhere(&bandage, Grid::Stash, &all)
        .is_ok()
    {}
    let before = locker.stash.clone();
    let mut drag = looks_at(&mut locker, gun);
    let (from, (left, top)) = (mark(&drag, "Grip"), layout::grid(Grid::Stash));
    let to = (left + 6.0, top + 6.0);
    take(&mut drag, &mut locker, from, to);
    assert!(!let_go(&mut drag, &mut locker, to));
    assert!(drag.refused().is_some());
    assert_eq!(locker.stash, before);
    // Nor with the keys.
    step(&mut drag, &mut locker, |input| input.pointer = from);
    step(&mut drag, &mut locker, |input| input.right = true);
    step(&mut drag, &mut locker, |input| input.choose = true);
    step(&mut drag, &mut locker, |input| input.up = true);
    assert!(!step(&mut drag, &mut locker, |input| input.choose = true));
    assert_eq!(locker.stash, before);
}

#[test]
fn a_part_is_chosen_and_fitted_with_the_keys() {
    let (mut locker, gun) = with(&["dna_irons"]);
    let mut drag = looks_at(&mut locker, gun);
    let many = locker.stash.things().count();
    step(&mut drag, &mut locker, |input| input.right = true);
    assert_eq!(drag.parts.as_ref().unwrap().at, {
        let places = &drag.parts.as_ref().unwrap().places;
        places
            .iter()
            .find(|spot| spot.name == USUAL)
            .map(|spot| spot.at)
    });
    assert!(!step(&mut drag, &mut locker, |input| input.choose = true));
    assert!(step(&mut drag, &mut locker, |input| input.choose = true));
    assert_eq!(locker.fitted(gun)["sight"], "placeholder:dna_irons");
    assert_eq!(locker.stash.things().count(), many);
    // Once more does not take it off again.
    assert_eq!(drag.parts.as_ref().unwrap().row, None);
}

#[test]
fn a_part_is_chosen_and_fitted_with_two_clicks() {
    let (mut locker, gun) = with(&["dna_irons"]);
    let mut drag = looks_at(&mut locker, gun);
    let at = mark(&drag, "Sight");
    let click = |at| move |input: &mut Input| (input.pointer, input.click) = (at, true);
    step(&mut drag, &mut locker, click(at));
    let parts = drag.parts.as_ref().unwrap();
    let is_it = |row: &Row| row.kind.ends_with("dna_irons") && matches!(row.from, From::Yours(..));
    let row = parts.rows.iter().position(is_it).unwrap();
    let line = parts.line(row);
    let at = (line.x + 20.0, line.y + 5.0);
    assert!(!step(&mut drag, &mut locker, click(at)));
    assert!(step(&mut drag, &mut locker, click(at)));
    assert_eq!(locker.fitted(gun)["sight"], "placeholder:dna_irons");
}

#[test]
fn escape_goes_back_one_step_at_a_time() {
    let (mut locker, gun) = with(&["dna_irons"]);
    let mut drag = looks_at(&mut locker, gun);
    step(&mut drag, &mut locker, |input| input.right = true);
    step(&mut drag, &mut locker, |input| input.choose = true);
    let state = |drag: &Drag| {
        drag.parts
            .as_ref()
            .map(|parts| (parts.at.is_some(), parts.row.is_some()))
    };
    assert_eq!(state(&drag), Some((true, true)));
    assert!(drag.close());
    assert_eq!(state(&drag), Some((true, false)));
    assert!(drag.close());
    assert_eq!(state(&drag), Some((false, false)));
    assert!(drag.close());
    assert!(drag.parts.is_none() && !drag.asks() && !drag.close());
}

#[test]
fn the_magazine_comes_out_of_any_gun_in_a_raid_but_not_at_once() {
    let (mut locker, gun) = with(&["backpack"]);
    let all = locker.catalogue.clone();
    let pack = id(&locker, "backpack");
    let on_back = Place::Worn(Slot::Backpack);
    locker.stash.put(pack, on_back, &all).unwrap();
    let on_floor = Place::Tiles {
        grid: Grid::Stash,
        x: 3,
        y: 3,
        turned: false,
    };
    let in_pack = Place::Tiles {
        grid: Grid::Backpack,
        x: 0,
        y: 0,
        turned: true,
    };
    for place in [Place::Worn(Slot::FirstWeapon), on_floor, in_pack] {
        locker.stash.put(gun, place, &all).unwrap();
        let mut drag = looks_at(&mut locker, gun);
        drag.in_raid = true;
        let from = mark(&drag, "Magazine");
        let (left, top) = layout::grid(Grid::Stash);
        let to = (left + 6.0, top + 6.0);
        take(&mut drag, &mut locker, from, to);
        assert!(!let_go(&mut drag, &mut locker, to), "{place:?}");
        assert!(
            drag.swap.is_some(),
            "it takes as long as a reload: {place:?}"
        );
        assert!(locker.stash.magazine_in(gun, &all).is_some());
        // A click ends that, also one in the window.
        let title = drag.parts.as_ref().unwrap().middle();
        let title = (title.x + 30.0, title.y + 3.0);
        step(&mut drag, &mut locker, |input| {
            (input.pointer, input.click) = (title, true)
        });
        assert!(drag.swap.is_none());
    }
}

#[test]
fn a_right_click_on_a_part_asks_what_to_do_with_it() {
    let (mut locker, gun) = with(&[]);
    let mut drag = looks_at(&mut locker, gun);
    let at = mark(&drag, "Magazine");
    step(&mut drag, &mut locker, |input| {
        (input.pointer, input.context, input.shoving) = (at, true, true)
    });
    step(&mut drag, &mut locker, |input| input.pointer = at);
    let context = drag.context.as_ref().unwrap();
    let is_unload = |(choice, _): &(Choice, String)| *choice == Choice::Unload;
    assert!(context.choices.iter().any(is_unload));
    let fits = |(choice, _): &(Choice, String)| matches!(choice, Choice::Fit(_));
    assert!(!context.choices.iter().any(fits), "the window does that");
    // With shift it comes off at once.
    drag.close();
    let quick = |input: &mut Input| (input.pointer, input.click, input.quick) = (at, true, true);
    assert!(step(&mut drag, &mut locker, quick));
    assert!(locker.stash.magazine_in(gun, &locker.catalogue).is_none());
}

#[test]
fn it_is_moved_by_its_title_and_never_off_the_screen() {
    let (mut locker, gun) = with(&[]);
    for width in [320.0, 427.0, 560.0] {
        let mut drag = looks_at(&mut locker, gun);
        for to in [(-500.0, -500.0), (900.0, 900.0), (200.0, 90.0)] {
            step(&mut drag, &mut locker, |input| input.width = width);
            let area = drag.parts.as_ref().unwrap().middle();
            let from = (area.x + 30.0, area.y + 3.0);
            for (pointer, click) in [(from, true), (to, false)] {
                step(&mut drag, &mut locker, |input| {
                    (input.width, input.holding) = (width, true);
                    (input.pointer, input.click) = (pointer, click);
                });
            }
            for at in [None, Some(0)] {
                drag.parts.as_mut().unwrap().choose(at);
                let parts = drag.parts.as_mut().unwrap();
                parts.tell(Some(Subject::Thing(gun)), (2.0, 2.0), 0.1);
                for area in parts.areas() {
                    assert!(area.x >= 0.0 && area.x + area.wide <= width, "{area:?}");
                    assert!(area.y >= ENDS.0 && area.y + area.high <= ENDS.1, "{area:?}");
                }
            }
            drag.parts.as_mut().unwrap().choose(None);
        }
        let place = drag.parts.as_ref().unwrap().right();
        let mut again = Parts::new(gun, width);
        again.width = width;
        assert_eq!(again.right(), place, "it opens where it was left");
        CORNER.set(OPENS);
    }
}

#[test]
fn it_opens_beside_the_stash_and_not_over_it() {
    let stash = layout::window();
    for width in [320.0, 426.0, 427.0, 560.0] {
        let mut parts = Parts::new(1, width);
        let before = (parts.middle().x, parts.right());
        parts.tell(Some(Subject::Thing(2)), (2.0, 2.0), 0.1);
        assert_eq!((parts.middle().x, parts.right()), before, "nothing jumps");
        assert_eq!(parts.left().is_some(), width > 400.0);
        for area in parts.areas() {
            assert!(area.x > stash.x + stash.wide + 1.0, "{width}: {area:?}");
            assert!(area.x + area.wide < width, "{width}: {area:?}");
        }
    }
}

#[test]
fn the_left_column_goes_a_moment_after_what_it_tells_of() {
    let (mut locker, gun) = with(&["red_dot", "helmet"]);
    let mut drag = looks_at(&mut locker, gun);
    let dot = id(&locker, "red_dot");
    let on_dot = lies_at(&locker, dot);
    let mut parts = |drag: &mut Drag, at, delta| {
        let input = Input {
            width: WIDTH,
            pointer: at,
            ..Input::default()
        };
        drag.go_on(&input, &mut locker, delta);
        let parts = drag.parts.as_ref().unwrap();
        (parts.told(), parts.left())
    };
    assert_eq!(parts(&mut drag, (2.0, 2.0), 0.1), (None, None));
    let (told, left) = parts(&mut drag, on_dot, 0.1);
    assert_eq!(told, Some(Subject::Thing(dot)));
    let left = left.unwrap();
    assert!(
        parts(&mut drag, (2.0, 2.0), 0.1).1.is_some(),
        "it does not flicker"
    );
    assert_eq!(parts(&mut drag, (2.0, 2.0), 0.5), (None, None));
    // What is worn is under it.
    parts(&mut drag, on_dot, 0.1);
    let on_it = (left.x + 9.0, left.y + 40.0);
    assert_eq!(parts(&mut drag, on_it, 0.01), (None, None));
}

#[test]
fn a_part_that_was_pulled_off_can_go_where_the_window_was() {
    let (mut locker, gun) = with(&["helmet"]);
    let mut drag = looks_at(&mut locker, gun);
    let grip = mark(&drag, "Grip");
    let away = (300.0, 180.0);
    take(&mut drag, &mut locker, grip, away);
    assert!(drag.parts.as_ref().unwrap().areas().is_empty());
    let_go(&mut drag, &mut locker, away);
    assert!(!drag.parts.as_ref().unwrap().areas().is_empty());
    // Nor is it in the way of what is not for it.
    let helmet = lies_at(&locker, id(&locker, "helmet"));
    take(&mut drag, &mut locker, helmet, away);
    assert!(drag.parts.as_ref().unwrap().areas().is_empty());
}

#[test]
fn one_key_opens_the_window_of_a_gun_and_closes_it() {
    let (mut locker, gun) = with(&[]);
    let mut drag = Drag::default();
    let (slot, _) = layout::slot(Slot::FirstWeapon);
    let at = (slot.x + 5.0, slot.y + 5.0);
    let press = |input: &mut Input| (input.pointer, input.details) = (at, true);
    step(&mut drag, &mut locker, press);
    assert_eq!(drag.parts.as_ref().map(|parts| parts.gun), Some(gun));
    assert!(drag.panel().is_none() && drag.has_used_key());
    step(&mut drag, &mut locker, press);
    assert!(drag.parts.is_none() && drag.panel().is_none());
}

/// Names and what is said behind them, with the bar there.
#[test]
fn no_name_in_the_list_is_cut_off() {
    let locker = Locker::with_everything().unwrap();
    let mut cut = BTreeSet::new();
    for (gun, packed) in locker.stash.things() {
        if !placeholders::is_gun(&packed.item.kind) {
            continue;
        }
        let area = Parts::new(gun, WIDTH).middle();
        let room = area.wide - INSET - BAR - 3.0;
        for spot in list::places(&locker, gun).unwrap() {
            for row in list::rows(&locker, gun, spot.at, &BTreeSet::new(), false) {
                let behind = draw::note(&locker, &row, &spot.name, room);
                let room = room - small::width(&behind) - 2.0;
                let name = draw::short(&row.name, &spot.name, room);
                if name.ends_with("..") {
                    cut.insert(format!("{name} {behind} ({})", row.name));
                }
            }
        }
    }
    assert!(cut.is_empty(), "{cut:#?}");
}

/// With the mouse alone, on every gun: an empty place has a mark from the beginning, a part is large
/// enough or has a mark once the pointer is on the gun, the second place of a rail has one once the
/// first is taken, and what waits has one as soon as the place
/// that it waits for was pointed at.
#[test]
fn every_place_of_every_gun_can_be_clicked() {
    let locker = Locker::with_everything().unwrap();
    for (gun, packed) in locker.stash.things() {
        let kind = &packed.item.kind;
        if !placeholders::is_gun(kind) {
            continue;
        }
        let mut parts = Parts::new(gun, WIDTH);
        parts.look(&locker, &BTreeSet::new(), false);
        assert!(!parts.places.is_empty(), "{kind}");
        let away = (2.0, 2.0);
        for has_list in [false, true] {
            parts.choose(has_list.then_some(parts.places[0].at));
            // Until it is where it goes.
            let rest = Input {
                width: WIDTH,
                pointer: away,
                ..Input::default()
            };
            parts.wait(&rest, false, 2.0);
            let room = parts.room();
            let on_gun = (room.x + 1.0, room.y + 1.0);
            let mut seen: Vec<u8> = points(room, 2).filter_map(|at| parts.pointed(at)).collect();
            seen.sort_unstable();
            for spot in &parts.places {
                let what = format!("{} of {kind}", spot.name);
                if parts.marks_on.without.contains(&spot.at) {
                    let all = &locker.catalogue;
                    let mounts = &all.kind(&packed.item).unwrap().mounts;
                    let first = spot.place.strip_suffix("_2").unwrap();
                    let first = parts.places.iter().find(|one| one.place == first).unwrap();
                    assert!(spot.part.is_none() && first.part.is_none(), "{what}");
                    let [one, other] = [spot, first].map(|one| &mounts[usize::from(one.at)]);
                    assert!(
                        one.takes.iter().all(|kind| other.takes.contains(kind)),
                        "{what}"
                    );
                    continue;
                }
                let point = way_to(&parts, spot.at).unwrap_or_else(|| panic!("{what}"));
                parts.near = match &spot.waits {
                    None => None,
                    Some(_) => {
                        let brings = |other: &&list::Spot| other.brings_to.contains(&spot.at);
                        let from = parts.places.iter().find(brings);
                        Some(from.unwrap_or_else(|| panic!("nothing leads to {what}")).at)
                    }
                };
                assert_eq!(parts.pointed(point), Some(spot.at), "{what}");
                match (spot.part, &spot.waits) {
                    (None, None) => assert!(parts.is_shown(spot.at, away), "{what}"),
                    (None, Some(_)) => assert!(parts.is_shown(spot.at, on_gun), "{what}"),
                    (Some(_), _) if parts.hidden.contains(&spot.at) => {
                        assert!(parts.is_shown(spot.at, on_gun), "{what}");
                    }
                    (Some(_), _) => {
                        let many = seen.iter().filter(|at| **at == spot.at).count();
                        assert!(many >= 6, "{many} points of {what}");
                    }
                }
                parts.near = None;
            }
        }
    }
}

#[test]
fn only_empty_places_are_marked_until_something_is_pointed_at() {
    let (mut locker, gun) = with(&[]);
    let drag = looks_at(&mut locker, gun);
    let parts = drag.parts.as_ref().unwrap();
    let away = (2.0, 2.0);
    let marks = parts.marks().into_iter();
    let shown: Vec<_> = marks.filter(|(at, _)| parts.is_shown(*at, away)).collect();
    for (at, _) in &shown {
        let spot = parts.places.iter().find(|spot| spot.at == *at).unwrap();
        assert!(spot.part.is_none() && spot.waits.is_none(), "{}", spot.name);
    }
    let names: Vec<_> = shown.iter().map(|(at, _)| parts.name_of(*at)).collect();
    println!("{names:?} of {}", parts.places.len());
    // One for each rail, and more for what has a place of its own on one: two sights, and lights below.
    assert!(shown.len() <= 7, "{names:?}");
    // No heap of them in one column.
    for (at, (x, _)) in &shown {
        let above = shown
            .iter()
            .filter(|(_, (other, _))| (other - x).abs() < 2.0);
        assert!(above.count() <= 2, "{}", parts.name_of(*at));
    }
}

#[test]
fn what_is_sold_is_in_one_line_until_that_is_clicked() {
    let (mut locker, gun) = with(&["red_dot"]);
    let mut drag = looks_at(&mut locker, gun);
    let sign = mark(&drag, "Stock");
    let click = |at| move |input: &mut Input| (input.pointer, input.click) = (at, true);
    step(&mut drag, &mut locker, click(sign));
    let parts = drag.parts.as_ref().unwrap();
    let is_sold = |row: &Row| matches!(row.from, From::Trader(..));
    assert!(!parts.rows.iter().any(is_sold));
    let Some(From::Folded(many)) = parts.rows.last().map(|row| row.from.clone()) else {
        panic!("{:?}", parts.rows);
    };
    let last = parts.line(parts.rows.len() - 1);
    step(&mut drag, &mut locker, click((last.x + 9.0, last.y + 5.0)));
    step(&mut drag, &mut locker, |_| ());
    let parts = drag.parts.as_ref().unwrap();
    assert_eq!(parts.rows.iter().filter(|row| is_sold(row)).count(), many);
    // At another place they are folded again.
    let parts = drag.parts.as_mut().unwrap();
    parts.choose(None);
    assert!(!parts.buys);
}

#[test]
fn what_is_there_comes_first_then_what_is_owned_then_what_is_sold() {
    let (locker, gun) = with(&["dna_irons", "red_dot"]);
    let places = list::places(&locker, gun).unwrap();
    let at = places.iter().find(|spot| spot.name == "Sight").unwrap().at;
    let order = |row: &Row| match row.from {
        From::There(_) => 0,
        From::Yours(..) => 2,
        From::Trader(..) | From::Folded(_) => 3,
    };
    for in_raid in [false, true] {
        let rows = list::rows(&locker, gun, at, &BTreeSet::new(), in_raid);
        let orders: Vec<_> = rows.iter().map(order).collect();
        assert!(orders.is_sorted() && orders[0] == 0, "{orders:?}");
        assert!(orders.contains(&2), "{orders:?}");
        assert_eq!(orders.contains(&3), !in_raid, "nobody sells in a raid");
    }
}

#[test]
fn another_part_is_compared_and_the_stash_stays_as_it_is() {
    let (locker, gun) = with(&["hoagie_grip"]);
    let before = locker.stash.clone();
    let places = list::places(&locker, gun).unwrap();
    let at = places.iter().find(|spot| spot.name == "Grip").unwrap().at;
    let item = locker.catalogue.new_item("placeholder:hoagie_grip");
    let (now, then) = compare::with(&locker, gun, at, Some(&item))
        .unwrap()
        .unwrap();
    let changes = compare::changes(&now, &then);
    assert!(!changes.is_empty());
    assert!(changes.iter().all(|change| change.now != change.then));
    assert_eq!(locker.stash, before);
}

/// However a gun is turned, no point is further from its part than it is from the side.
#[test]
fn points_stay_at_their_parts_when_a_gun_is_turned() {
    let locker = Locker::with_everything().unwrap();
    let guns: Vec<_> = placeholders::weapons().collect();
    for (gun, packed) in locker.stash.things() {
        if !guns.contains(&packed.item.kind.as_str()) {
            continue;
        }
        let mut parts = Parts::new(gun, WIDTH);
        parts.look(&locker, &BTreeSet::new(), false);
        let closeness = super::closeness(super::Shape::beside_the_tiles(), WIDTH);
        let off = |parts: &Parts| -> Vec<f32> {
            let spot_at = |at: u8| parts.places.iter().find(|spot| spot.at == at).unwrap();
            let marks = parts
                .marks()
                .into_iter()
                .map(|(at, point)| ((at, point), spot_at(at)));
            let seen = |spot: &list::Spot| parts.turning.seen_at(spot.point, parts.room(), WIDTH);
            marks.map(|((_, at), spot)| at.1 - seen(spot).1).collect()
        };
        let side = off(&parts);
        for yaw in [-45.0, 0.0, 60.0, 180.0] {
            parts.turning = Turning::from_afar((yaw, 0.0), closeness);
            for (turned, from_side) in off(&parts).iter().zip(&side) {
                let further = turned.abs() - from_side.abs();
                // One beside another is a little nearer to the eye or further away.
                assert!(further < 0.5, "{}, {yaw}: {turned}", packed.item.kind);
            }
        }
    }
}

/// A vest is not seen straight from the front, where it looks flat: what goes into its front and
/// what goes into its back are beside each other.
#[test]
fn the_two_plates_of_a_vest_are_apart() {
    for kind in [
        "slick_carrier",
        "assault_carrier",
        "plate_carrier",
        "solenya_vest",
    ] {
        let mut locker = Locker::unsaved().unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        let vest = catalogue.new_item(&format!("placeholder:{kind}"));
        let vest = stash.add_anywhere(&vest, Grid::Stash, catalogue).unwrap();
        let mut parts = Parts::new(vest, WIDTH);
        parts.look(&locker, &BTreeSet::new(), false);
        let marks = parts.marks();
        let at = |name: &str| {
            let spot = parts.places.iter().find(|spot| spot.name == name).unwrap();
            marks.iter().find(|(at, _)| *at == spot.at).unwrap().1
        };
        let (front, back) = (at("Front plate"), at("Back plate"));
        assert!((front.0 - back.0).abs() > 8.0, "{kind}: {front:?} {back:?}");
    }
}

/// Helmets and plate carriers are changed in the same window as guns, also while they are worn.
#[test]
fn what_is_on_a_helmet_or_in_a_carrier_comes_off_in_the_same_window() {
    for (kind, name, part) in [
        ("combat_helmet", "Goggles", "hoot_31"),
        ("plate_carrier", "Front plate", "level_iv_plate"),
        ("plate_carrier", "Sleeves", "heavy_sleeves"),
        ("assault_carrier", "Skirt", "soft_skirt"),
    ] {
        let mut locker = Locker::unsaved().unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        let whole = |name: &str| catalogue.new_item(&format!("placeholder:{name}"));
        let id = stash.add_anywhere(&whole(kind), Grid::Stash, catalogue);
        let id = id.unwrap();
        let part = stash.add_anywhere(&whole(part), Grid::Stash, catalogue);
        let part = part.unwrap();
        let places = list::places(&locker, id).unwrap();
        let at = places.iter().find(|spot| spot.name == name).unwrap().at;
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        let there = Place::Fitted { to: id, at };
        stash.fit_at(part, there, catalogue).unwrap();
        assert!(super::super::drag::has_parts(id, stash, catalogue));
        let rows = list::rows(&locker, id, at, &BTreeSet::new(), true);
        assert_eq!(rows[0].from, From::There(part), "{kind}");
        let Wish::Do(deed) = rows[0].wish(id, at) else {
            panic!("{kind}: {:?}", rows[0].wish(id, at));
        };
        println!("{kind}: {deed:?}");
    }
}

#[test]
fn a_long_list_goes_on_with_the_wheel_and_the_bar() {
    let (mut locker, gun) = with(&[]);
    let mut drag = looks_at(&mut locker, gun);
    let parts = drag.parts.as_ref().unwrap();
    let names: Vec<_> = parts.places.iter().map(|spot| spot.at).collect();
    let long = names.into_iter().find(|at| {
        let parts = drag.parts.as_mut().unwrap();
        parts.choose(Some(*at));
        parts.buys = true;
        step(&mut drag, &mut locker, |_| ());
        drag.parts.as_ref().unwrap().rows.len() > SEEN + 2
    });
    assert!(long.is_some(), "no list is long");
    let top = |drag: &Drag| drag.parts.as_ref().unwrap().top;
    let (row, [groove, _]) = {
        let parts = drag.parts.as_ref().unwrap();
        (parts.line(1), parts.bar().unwrap())
    };
    let over = (row.x + 9.0, row.y + 3.0);
    let mut turn = |drag: &mut Drag, wheel| {
        step(drag, &mut locker, |input| {
            (input.pointer, input.wheel) = (over, wheel);
        });
        top(drag)
    };
    assert_eq!(turn(&mut drag, -1.0), 1);
    // A fine wheel turns by less at a time.
    let fine = [-0.25; 4].map(|wheel| turn(&mut drag, wheel));
    assert_eq!(fine, [1, 1, 1, 2]);
    assert_eq!(turn(&mut drag, 9.0), 0);
    let low = (groove.x + 2.0, groove.y + groove.high - 1.0);
    step(&mut drag, &mut locker, |input| {
        (input.pointer, input.click, input.holding) = (low, true, true);
    });
    let parts = drag.parts.as_ref().unwrap();
    assert_eq!(parts.top, parts.rows.len() - SEEN);
    assert_eq!(parts.row, None, "nothing is chosen by that");
}

#[test]
fn a_right_click_on_the_gun_asks_and_a_pull_does_not() {
    let (mut locker, gun) = with(&[]);
    let mut drag = looks_at(&mut locker, gun);
    let room = drag.parts.as_ref().unwrap().room();
    let at = (room.x + 4.0, room.y + room.high - 4.0);
    for (moved, asks) in [(0.0, true), (20.0, false)] {
        drag.context = None;
        step(&mut drag, &mut locker, |input| {
            (input.pointer, input.context, input.shoving) = (at, true, true)
        });
        assert!(drag.context.is_none(), "not before it is let go");
        let to = (at.0 + moved, at.1);
        step(&mut drag, &mut locker, |input| {
            (input.pointer, input.shoving) = (to, true)
        });
        step(&mut drag, &mut locker, |input| input.pointer = to);
        assert_eq!(drag.context.as_ref().map(|it| it.id), asks.then_some(gun));
    }
}

#[test]
fn magazines_that_are_alike_are_one_row() {
    let locker = Locker::with_everything().unwrap();
    let all = &locker.catalogue;
    let mut guns = locker.stash.things().map(|(id, _)| id);
    let gun = guns
        .find(|id| locker.stash.magazine_in(*id, all).is_some())
        .unwrap();
    let places = list::places(&locker, gun).unwrap();
    let at = places
        .iter()
        .find(|spot| spot.name == "Magazine")
        .unwrap()
        .at;
    let rows = list::rows(&locker, gun, at, &BTreeSet::new(), true);
    let mut seen = Vec::new();
    for row in &rows {
        if let From::Yours(id, on) = row.from {
            let item = &locker.stash.get(id).unwrap().item;
            let what = (row.kind.clone(), on, item.count, all.layers(item));
            assert!(!seen.contains(&what), "{what:?}");
            seen.push(what);
        }
    }
    assert!(!seen.is_empty());
}

/// The card of a part, the window of a gun and the card of a place all name it alike, and no two
/// places share a name.
#[test]
fn a_place_has_one_name_everywhere() {
    let locker = Locker::with_everything().unwrap();
    let all = &locker.catalogue;
    let mut names = std::collections::BTreeMap::new();
    for (gun, packed) in locker.stash.things() {
        if !placeholders::is_gun(&packed.item.kind) {
            continue;
        }
        let shown = list::places(&locker, gun).unwrap();
        let host = placeholders::looks(&packed.item.kind).name;
        for (at, mount) in (0u8..).zip(&all.kind(&packed.item).unwrap().mounts) {
            let title = places::title(&mount.name);
            let other = names.insert(title.clone(), mount.name.clone());
            assert!(other.is_none_or(|other| other == mount.name), "{title}");
            let (card, _) = fits::for_place(&locker, gun, at, true).unwrap();
            assert_eq!(card, format!("{title} of the {host}"));
            let shown = shown.iter().find(|spot| spot.at == at);
            assert!(shown.is_none_or(|spot| spot.name == title), "{title}");
            for kind in &mount.takes {
                let fits = Fits::of(&locker, &all.new_item(kind)).unwrap();
                let name = places::called(&mount.name);
                // A second place is on the same rail, and one card may name several rails.
                let rail = name.trim_start_matches("second ").strip_suffix(" rail");
                let is_said = fits.places().iter().any(|(said, hosts)| {
                    let has = |rail| said == "any rail" || said.contains(rail);
                    hosts.contains(&host) && (*said == name || rail.is_some_and(has))
                });
                assert!(is_said, "{kind} at {name}: {}", fits.hosts());
            }
        }
    }
    assert!(names.contains_key("Lower rail"), "{names:?}");
}

#[test]
fn a_click_below_the_list_takes_the_part_off() {
    let (mut locker, gun) = with(&["red_dot"]);
    let mut drag = looks_at(&mut locker, gun);
    let grip = id(&locker, "gate_grip");
    let click = |drag: &mut Drag, locker: &mut Locker, at| {
        step(drag, locker, |input| {
            (input.pointer, input.click) = (at, true)
        });
        step(drag, locker, |input| input.pointer = at);
    };
    let sign = mark(&drag, "Grip");
    click(&mut drag, &mut locker, sign);
    let parts = drag.parts.as_ref().unwrap();
    assert_eq!(parts.taken_off(), Some(grip));
    let button = parts.button();
    let at = (button.x + 4.0, button.y + 4.0);
    // It lies below every row of the list.
    assert!((0..SEEN).all(|down| !parts.line(down).holds(at)));
    click(&mut drag, &mut locker, at);
    let place = locker.stash.get(grip).unwrap().place;
    assert!(matches!(place, Place::Tiles { .. }), "{place:?}");
    // Then there is nothing to take off, and the same click does nothing.
    let parts = drag.parts.as_ref().unwrap();
    assert_eq!(parts.taken_off(), None);
    click(&mut drag, &mut locker, at);
    assert!(!locker.fitted(gun).contains_key("grip"));
}

#[test]
fn a_click_on_a_part_chooses_its_place_and_a_pull_takes_the_part_along() {
    let (mut locker, gun) = with(&[]);
    for name in ["Stock", "Magazine", "Handguard"] {
        let mut drag = looks_at(&mut locker, gun);
        let parts = drag.parts.as_ref().unwrap();
        let at = mark(&drag, name);
        let place = parts.pointed(at).unwrap();
        // Most of a handguard is under the marks of its rails, so it has one too.
        let is_large = !parts.hidden.contains(&place);
        assert!(is_large || name == "Handguard", "{name} is large");
        let part = parts
            .places
            .iter()
            .find(|spot| spot.at == place)
            .unwrap()
            .part;
        step(&mut drag, &mut locker, |input| {
            (input.pointer, input.click, input.holding) = (at, true, true)
        });
        assert_eq!(drag.parts.as_ref().unwrap().at, Some(place), "{name}");
        step(&mut drag, &mut locker, |input| {
            (input.pointer, input.holding) = ((at.0 + 20.0, at.1), true)
        });
        assert_eq!(drag.held.map(|held| held.id), part, "{name}");
    }
}

#[test]
fn a_click_into_the_frame_of_a_stock_means_the_stock() {
    let mut locker = Locker::with_everything().unwrap();
    let is_it = |packed: &backup_sim::stash::Packed| packed.item.kind == "placeholder:smg9";
    let gun = locker.stash.things().find(|(_, packed)| is_it(packed));
    let (gun, _) = gun.unwrap();
    let drag = looks_at(&mut locker, gun);
    let parts = drag.parts.as_ref().unwrap();
    let room = parts.room();
    let all = (0..room.wide as i32).flat_map(|x| (0..room.high as i32).map(move |y| (x, y)));
    let all = all.map(|(x, y)| (room.x + x as f32, room.y + y as f32));
    let is_stock = |at: Option<u8>| at.is_some_and(|at| parts.name_of(at) == "Stock");
    let seen = |point| parts.seen(room, &parts.turning, point);
    let stock: Vec<_> = all
        .filter(|point| is_stock(seen(*point).flatten()))
        .collect();
    let sum = stock.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    let middle = (sum.0 / stock.len() as f32, sum.1 / stock.len() as f32);
    assert_eq!(seen(middle), None, "there is a hole");
    assert!(is_stock(parts.pointed(middle)));
}

#[test]
fn a_place_that_waits_says_for_what_and_is_there_once_that_is_on() {
    let locker = Locker::with_everything().unwrap();
    let all = &locker.catalogue;
    let mut many = 0;
    for (gun, packed) in locker.stash.things() {
        if !placeholders::is_gun(&packed.item.kind) {
            continue;
        }
        let spots = list::places(&locker, gun).unwrap();
        let mounts = &all.kind(&packed.item).unwrap().mounts;
        assert_eq!(spots.len(), mounts.len(), "{}", packed.item.kind);
        // Those that are there come first.
        assert!(spots.is_sorted_by_key(|spot| spot.waits.is_some()));
        for spot in &spots {
            let is_there = locker.stash.has_place(gun, spot.at, all);
            assert_eq!(spot.waits.is_none(), is_there, "{}", spot.name);
            many += usize::from(!is_there);
            let first = spot.waits.as_deref();
            assert!(first.is_none_or(|first| !first.is_empty()), "{}", spot.name);
        }
    }
    assert!(many > 0);
}

#[test]
fn clicks_in_the_same_spot_take_nothing_off() {
    let (mut locker, gun) = with(&[]);
    let before = locker.stash.clone();
    let parts = looks_at(&mut locker, gun).parts.unwrap();
    for at in parts
        .places
        .iter()
        .filter_map(|spot| way_to(&parts, spot.at))
    {
        let mut drag = looks_at(&mut locker, gun);
        // The list opens below the pointer with the first one.
        for _ in 0..2 {
            step(&mut drag, &mut locker, |input| {
                (input.pointer, input.click, input.holding) = (at, true, true)
            });
            step(&mut drag, &mut locker, |input| input.pointer = at);
        }
        assert_eq!(locker.stash, before);
    }
}

#[test]
fn a_gun_that_wants_something_else_first_is_shown_instead_of_the_other_one() {
    let (mut locker, gun) = with(&["smg9", "rear_rail"]);
    let all = locker.catalogue.clone();
    let (other, rail) = (id(&locker, "smg9"), id(&locker, "rear_rail"));
    placeholders::fit_usual(&mut locker.stash, other, &all).unwrap();
    let second = Place::Worn(Slot::SecondWeapon);
    locker.stash.put(other, second, &all).unwrap();
    let mut drag = looks_at(&mut locker, gun);
    let (slot, _) = layout::slot(Slot::SecondWeapon);
    let to = (slot.x + 5.0, slot.y + 5.0);
    let from = lies_at(&locker, rail);
    take(&mut drag, &mut locker, from, to);
    assert!(!let_go(&mut drag, &mut locker, to));
    assert!(drag.refused().is_some());
    assert_eq!(drag.parts.as_ref().map(|parts| parts.gun), Some(other));
}
