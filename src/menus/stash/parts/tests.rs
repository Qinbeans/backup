use backup_sim::stash::{Grid, Place, Slot};

use super::super::context::Choice;
use super::super::drag::Drag;
use super::super::layout;
use super::*;
use crate::content::placeholders;
use crate::menus::fits::{self, Fits};
use crate::menus::places;

const WIDTH: f32 = 427.0;

/// Somebody who wears a Mk4 as it is sold, and has these parts beside it.
fn with(parts: &[&str]) -> (Locker, Id) {
    let mut locker = Locker::with_a_pistol().unwrap();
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

fn mark(drag: &Drag, name: &str) -> (f32, f32) {
    let parts = drag.parts.as_ref().unwrap();
    let at = parts
        .places
        .iter()
        .find(|spot| spot.name == name)
        .unwrap()
        .at;
    let marks = parts.marks();
    marks.iter().find(|(place, _)| *place == at).unwrap().1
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
    step(&mut drag, &mut locker, |input| input.details = true);
    assert!(drag.details().is_some());
    assert!(drag.close() && drag.details().is_none());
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
        let title = drag.parts.as_ref().unwrap().area();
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
        (input.pointer, input.context) = (at, true)
    });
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
            let area = drag.parts.as_ref().unwrap().area();
            let from = (area.x + 30.0, area.y + 3.0);
            for (pointer, click) in [(from, true), (to, false)] {
                step(&mut drag, &mut locker, |input| {
                    (input.width, input.holding) = (width, true);
                    (input.pointer, input.click) = (pointer, click);
                });
            }
            for at in [None, Some(0)] {
                drag.parts.as_mut().unwrap().choose(at);
                let area = drag.parts.as_ref().unwrap().area();
                assert!(area.x >= 0.0 && area.x + area.wide <= width, "{area:?}");
                assert!(area.y >= ENDS.0 && area.y + area.high <= ENDS.1, "{area:?}");
            }
            drag.parts.as_mut().unwrap().choose(None);
        }
        let place = drag.parts.as_ref().unwrap().area();
        let mut again = Parts::new(gun, width);
        again.width = width;
        assert_eq!(again.area(), place, "it opens where it was left");
        CORNER.set(OPENS);
    }
}

#[test]
fn it_opens_beside_the_stash_and_not_over_it() {
    let stash = layout::window();
    for width in [427.0, 560.0] {
        let area = Parts::new(1, width).area();
        assert!(area.x > stash.x + stash.wide, "{area:?}");
    }
}

#[test]
fn every_place_of_every_gun_can_be_clicked() {
    let locker = Locker::with_everything().unwrap();
    let guns: Vec<_> = placeholders::weapons().collect();
    for (gun, packed) in locker.stash.things() {
        if !guns.contains(&packed.item.kind.as_str()) {
            continue;
        }
        let mut parts = Parts::new(gun, WIDTH);
        parts.look(&locker, &BTreeSet::new(), false);
        assert!(!parts.places.is_empty(), "{}", packed.item.kind);
        for has_list in [false, true] {
            parts.choose(has_list.then_some(parts.places[0].at));
            for (at, point) in parts.marks() {
                let name = parts.name_of(at);
                assert_eq!(
                    parts.place_at(point),
                    Some(at),
                    "{} {name}",
                    packed.item.kind
                );
            }
        }
    }
}

#[test]
fn what_is_there_comes_first_then_what_is_owned_then_what_is_sold() {
    let (locker, gun) = with(&["dna_irons", "red_dot"]);
    let places = list::places(&locker, gun).unwrap();
    let at = places.iter().find(|spot| spot.name == "Sight").unwrap().at;
    let order = |row: &Row| match row.from {
        From::There(_) => 0,
        From::Yours(..) => 2,
        From::Trader(..) => 3,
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
    let changes = compare::changes(&locker, gun, at, Some(&item)).unwrap();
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
        let (closeness, _) = super::CLOSENESS;
        let off = |parts: &Parts| -> Vec<f32> {
            let marks = parts.marks().into_iter().zip(&parts.places);
            let seen = |spot: &list::Spot| parts.turning.seen_at(spot.point, parts.room(), WIDTH);
            marks.map(|((_, at), spot)| at.1 - seen(spot).1).collect()
        };
        let side = off(&parts);
        for yaw in [-45.0, 0.0, 60.0, 180.0] {
            parts.turning = Turning::from_afar((yaw, 0.0), closeness);
            for (turned, from_side) in off(&parts).iter().zip(&side) {
                let further = turned.abs() - from_side.abs();
                assert!(further < 0.1, "{}, {yaw}: {turned}", packed.item.kind);
            }
        }
    }
}

/// Helmets and plate carriers are changed in the same window as guns, also while they are worn.
#[test]
fn what_is_on_a_helmet_or_in_a_carrier_comes_off_in_the_same_window() {
    for (kind, name, part) in [
        ("combat_helmet", "Goggles", "hoot_31"),
        ("plate_carrier", "Front plate", "level_iv_plate"),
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
                let name = format!("({})", places::called(&mount.name));
                assert!(fits.hosts().contains(&name), "{kind}: {}", fits.hosts());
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

/// A point on a part that is far from every mark.
fn on_part(drag: &Drag, name: &str) -> Option<(f32, f32)> {
    let parts = drag.parts.as_ref().unwrap();
    let room = parts.room();
    let across = (0..room.wide as i32).flat_map(|x| (0..room.high as i32).map(move |y| (x, y)));
    let points = across.map(|(x, y)| (room.x + x as f32, room.y + y as f32));
    let mut bare = points.filter(|point| parts.place_at(*point).is_none());
    bare.find(|point| {
        parts
            .pointed(*point)
            .is_some_and(|at| parts.name_of(at) == name)
    })
}

#[test]
fn a_click_anywhere_on_a_part_chooses_its_place_and_a_pull_turns_the_gun() {
    let (mut locker, gun) = with(&[]);
    for name in ["Stock", "Grip", "Magazine", "Handguard"] {
        let mut drag = looks_at(&mut locker, gun);
        let at = on_part(&drag, name).unwrap_or_else(|| panic!("{name}"));
        let chosen = |drag: &Drag| {
            let parts = drag.parts.as_ref().unwrap();
            parts.at.map(|at| parts.name_of(at).to_owned())
        };
        let press = move |input: &mut Input| {
            (input.pointer, input.click, input.holding) = (at, true, true);
        };
        step(&mut drag, &mut locker, press);
        assert_eq!(chosen(&drag), None, "not before it is let go");
        let to = (at.0 + 20.0, at.1);
        step(&mut drag, &mut locker, |input| {
            (input.pointer, input.holding) = (to, true)
        });
        step(&mut drag, &mut locker, |input| input.pointer = to);
        assert_eq!(chosen(&drag), None, "{name}");
        let mut drag = looks_at(&mut locker, gun);
        step(&mut drag, &mut locker, press);
        step(&mut drag, &mut locker, |input| input.pointer = at);
        assert_eq!(chosen(&drag).as_deref(), Some(name));
    }
}

#[test]
fn the_chosen_and_the_pointed_place_are_named_inside_the_window() {
    let (mut locker, gun) = with(&[]);
    let mut drag = looks_at(&mut locker, gun);
    let parts = drag.parts.as_mut().unwrap();
    let all: Vec<u8> = parts.places.iter().map(|spot| spot.at).collect();
    for chosen in all.iter().copied() {
        parts.choose(Some(chosen));
        let room = parts.room();
        for pointed in all.iter().copied() {
            let labels = parts.labels(Some(pointed), false);
            assert_eq!(labels[0].0, parts.name_of(pointed));
            assert!(labels.len() <= 2);
            for (name, area) in labels {
                assert!(
                    area.x >= room.x && area.x + area.wide <= room.x + room.wide,
                    "{name}"
                );
                assert!(
                    area.y >= room.y && area.y + area.high <= room.y + room.high,
                    "{name}"
                );
            }
        }
    }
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
