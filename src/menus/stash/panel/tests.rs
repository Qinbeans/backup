use super::*;
use crate::menus::stash::details::tests::one_of_each;

/// The narrowest picture, and the usual one.
fn places() -> [Area; 2] {
    [area(320.0), area(427.0)]
}

#[test]
fn it_is_on_the_screen_and_beside_what_takes_things() {
    let [narrow, wide] = places();
    assert!(!is_beside_all(narrow) && is_beside_all(wide));
    assert!(wide.x + wide.wide < 427.0 && narrow.x + narrow.wide < 320.0);
}

/// In both widths that the window of a gun has.
#[test]
fn what_is_in_a_column_stays_inside() {
    let locker = one_of_each();
    let gun = locker.worn(backup_sim::stash::Slot::FirstWeapon).unwrap();
    for width in [320.0, 427.0] {
        let mut parts = Parts::new(gun, width);
        parts.tell(Some(Subject::Thing(gun)), (2.0, 2.0), 0.1);
        let part = parts.left().unwrap_or(parts.right());
        let own = |id| Sheet::of_gun(&locker, id).unwrap().unwrap();
        // Some of every sort, as each takes a while.
        for (id, packed) in locker.stash.things().step_by(7) {
            let kind = &packed.item.kind;
            let room = part.wide - 2.0 * INSET;
            let about = Subject::Thing(id);
            let sheet = Sheet::of(&locker, about, (Some((gun, None)), None), false, room);
            let sheet = sheet.unwrap().unwrap();
            let mut all = vec![(sheet, part, Kind::Part)];
            if crate::content::placeholders::is_gun(kind) {
                all.push((own(id), parts.right(), Kind::Gun));
            }
            for (sheet, area, kind_of) in all {
                let mut on = Sketch::default();
                write(&mut on, &sheet, area, kind_of);
                let (right, bottom) = on.ends();
                assert!(right <= area.x + area.wide, "{width}, {kind}: {right}");
                assert!(bottom <= area.y + area.high, "{width}, {kind}: {bottom}");
            }
        }
    }
}

#[test]
fn whatever_it_is_about_it_stays_inside_and_begins_with_what_matters() {
    let locker = one_of_each();
    let gun = locker.worn(backup_sim::stash::Slot::FirstWeapon).unwrap();
    for (id, packed) in locker.stash.things() {
        let kind = &packed.item.kind;
        for against in [None, Some((gun, None))] {
            let room = WIDE - 2.0 * INSET;
            let sheet = Sheet::of(&locker, Subject::Thing(id), (against, None), false, room);
            let sheet = sheet.unwrap().unwrap();
            let is_number = |row: &&Row| matches!(row, Row::Number(..));
            assert!(sheet.first.iter().filter(is_number).count() <= sheet::FIRST);
            for area in places() {
                let lines = lines(&Row::Words(sheet.name.clone(), Tone::Plain), room);
                assert!(lines.len() <= 3, "{kind}");
                let (right, bottom) = draw(Some(&sheet), area).ends();
                assert!(right <= area.x + area.wide + 1.0, "{kind}: {right}");
                assert!(bottom <= area.y + area.high + 1.0, "{kind}: {bottom}");
            }
        }
    }
}

#[test]
fn no_words_are_wider_than_it_is() {
    let locker = one_of_each();
    let room = WIDE - 2.0 * INSET;
    for (id, packed) in locker.stash.things() {
        let sheet = Sheet::of(&locker, Subject::Thing(id), (None, None), false, room);
        let sheet = sheet.unwrap().unwrap();
        let rows = [&sheet.first, &sheet.fits, &sheet.rest]
            .into_iter()
            .flatten();
        for [from, to] in rows.flat_map(|row| lines(row, room)) {
            let wide = |words: &Option<(String, Color)>| {
                words.as_ref().map_or(0.0, |(words, _)| small::width(words))
            };
            let kind = &packed.item.kind;
            assert!(wide(&from) + wide(&to) <= room, "{kind}: {from:?} {to:?}");
        }
    }
}

#[test]
fn a_part_for_the_gun_in_the_window_begins_with_what_changes_there() {
    let locker = one_of_each();
    let gun = locker.worn(backup_sim::stash::Slot::FirstWeapon).unwrap();
    let mut seen = 0;
    for (id, packed) in locker.stash.things() {
        let stash = &locker.stash;
        let takes = stash.takes(gun, &packed.item, Some(id), &locker.catalogue);
        let is_loose = matches!(packed.place, backup_sim::stash::Place::Tiles { .. });
        if takes.is_err() || !is_loose || !locker.catalogue.is_fitted(&packed.item) {
            continue;
        }
        let sheet = Sheet::of(
            &locker,
            Subject::Thing(id),
            (Some((gun, None)), None),
            false,
            96.0,
        );
        let sheet = sheet.unwrap().unwrap();
        let name = crate::content::placeholders::looks(&locker.stash.get(gun).unwrap().item.kind);
        let first = match &sheet.first[0] {
            Row::Over(words) => words,
            other => panic!("{other:?}"),
        };
        // The title of the window says already which gun that is.
        let begins = ["With it on:", "Instead of ", "Changes no number"];
        assert!(
            begins.iter().any(|begin| first.starts_with(begin)),
            "{first}"
        );
        let green = Row::Words(format!("Goes on your {}", name.name), Tone::Better);
        let says = |row: &Row| matches!((row, &green), (Row::Words(a, _), Row::Words(b, _)) if a.starts_with(b.as_str()));
        assert!(sheet.fits.first().is_some_and(says), "{:?}", sheet.fits);
        seen += 1;
    }
    assert!(seen > 3, "{seen}");
}

/// The pointer goes over many things quickly.
#[test]
#[ignore = "it only measures"]
fn how_long_it_takes() {
    let locker = one_of_each();
    let gun = locker.worn(backup_sim::stash::Slot::FirstWeapon).unwrap();
    let started = std::time::Instant::now();
    let copy = locker.clone();
    println!("a copy {}", started.elapsed().as_micros());
    let started = std::time::Instant::now();
    let is_same = copy.stash == locker.stash;
    println!("the same {is_same} {}", started.elapsed().as_micros());
    let mut took: Vec<_> = locker
        .stash
        .things()
        .map(|(id, packed)| {
            let started = std::time::Instant::now();
            let sheet = Sheet::of(
                &locker,
                Subject::Thing(id),
                (Some((gun, None)), None),
                false,
                96.0,
            );
            let sheet_done = started.elapsed().as_micros();
            let sketch = draw(sheet.unwrap().as_ref(), area(427.0));
            let drawn = started.elapsed().as_micros() - sheet_done;
            (sheet_done, drawn, &packed.item.kind, sketch.ends())
        })
        .collect();
    took.sort_by_key(|(took, ..)| *took);
    println!("middle {:?}", took[took.len() / 2]);
    println!("longest {:?}", &took[took.len() - 3..]);
}

#[test]
fn what_it_says_is_worked_out_beside_the_game() {
    let locker = one_of_each();
    let (id, _) = locker.stash.things().next().unwrap();
    let mut asking = Asking::default();
    let started = std::time::Instant::now();
    let about = About::Thing(Subject::Thing(id), None);
    let key = || (about, 96.0, locker.stash.clone(), None);
    while asking.known.is_none() {
        asking.ask(&locker, key(), false).unwrap();
        assert!(started.elapsed().as_secs() < 60);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(asking.sheet().is_some_and(|sheet| !sheet.name.is_empty()));
    asking.ask(&locker, key(), false).unwrap();
    assert!(asking.now.is_none(), "it is known");
}

/// Those of a vest and of a gun, in every column that there is.
#[test]
fn the_names_around_a_diagram_stay_in_their_column() {
    let locker = one_of_each();
    let gun = locker.worn(backup_sim::stash::Slot::FirstWeapon).unwrap();
    let mut seen = 0;
    for width in [320.0, 427.0] {
        let parts = Parts::new(gun, width);
        for area in [parts.right(), super::area(width)] {
            let inside = area.wide - 2.0 * INSET;
            for (id, _) in locker.stash.things() {
                let sheet = Sheet::of(&locker, Subject::Thing(id), (None, None), false, inside);
                let Some(shape) = sheet.unwrap().unwrap().shape else {
                    continue;
                };
                let radius = if area.wide < NARROW {
                    SMALL_RADIUS
                } else {
                    RADIUS
                };
                let middle = ((area.x + area.wide / 2.0).round(), 60.0);
                let all = names(Radar { middle, radius }, shape.axes, area);
                for (name, (x, _)) in shape.axes.iter().zip(all) {
                    let end = x + small::width(name);
                    assert!(x >= area.x + INSET, "{name} begins at {x} of {area:?}");
                    assert!(
                        end <= area.x + area.wide,
                        "{name} ends at {end} of {area:?}"
                    );
                    seen += 1;
                }
            }
        }
    }
    assert!(seen > 100, "{seen}");
}
