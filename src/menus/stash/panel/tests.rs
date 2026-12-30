use super::*;
use crate::menus::stash::details::tests::one_of_each;

/// The narrowest picture, and the usual one, with and without the window of a gun.
fn places() -> [Area; 4] {
    let window = |x| {
        Some(Area {
            x,
            y: 68.0,
            wide: 172.0,
            high: 170.0,
        })
    };
    [
        area(320.0, None),
        area(320.0, window(146.0)),
        area(427.0, None),
        area(427.0, window(252.0)),
    ]
}

#[test]
fn it_is_beside_the_window_of_a_gun_and_on_the_screen() {
    let [narrow, over_stash, wide, beside] = places();
    assert!(!is_beside_all(narrow) && is_beside_all(wide));
    assert!(wide.x + wide.wide < 427.0 && narrow.x + narrow.wide < 320.0);
    let stash = layout::window();
    assert!(beside.x > stash.x + stash.wide && beside.x + beside.wide < 252.0);
    assert!(over_stash.x + over_stash.wide < 146.0);
    // The slot for the hands and the words below everything stay free.
    let (hands, _) = layout::slot(backup_sim::stash::Slot::Gloves);
    assert!(!beside.meets(hands));
}

#[test]
fn whatever_it_is_about_it_stays_inside_and_begins_with_what_matters() {
    let locker = one_of_each();
    let gun = locker.worn(backup_sim::stash::Slot::FirstWeapon).unwrap();
    for (id, packed) in locker.stash.things() {
        let kind = &packed.item.kind;
        for against in [None, Some((gun, None))] {
            let room = WIDE - 2.0 * INSET;
            let sheet = Sheet::of(&locker, Subject::Thing(id), against, false, room);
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
        let sheet = Sheet::of(&locker, Subject::Thing(id), None, false, room);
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
        let sheet = Sheet::of(&locker, Subject::Thing(id), Some((gun, None)), false, 96.0);
        let sheet = sheet.unwrap().unwrap();
        let name = crate::content::placeholders::looks(&locker.stash.get(gun).unwrap().item.kind);
        let first = match &sheet.first[0] {
            Row::Over(words) => words,
            other => panic!("{other:?}"),
        };
        assert!(first.contains(name.name), "{first}");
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
            let sheet = Sheet::of(&locker, Subject::Thing(id), Some((gun, None)), false, 96.0);
            let sheet_done = started.elapsed().as_micros();
            let sketch = draw(sheet.unwrap().as_ref(), area(427.0, None));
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
    let key = || (Subject::Thing(id), None, locker.stash.clone());
    while !asking.ask(&locker, key(), false).unwrap() {
        assert!(started.elapsed().as_secs() < 60);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(asking.sheet().is_some_and(|sheet| !sheet.name.is_empty()));
    assert!(!asking.ask(&locker, key(), false).unwrap() && asking.now.is_none());
}
