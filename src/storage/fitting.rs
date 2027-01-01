//! Guns from old stashes, put together again. Until version 4 of the file many parts went on guns that
//! the real ones do not fit, and few needed another part first. [`take_over`] is for one gun, wherever
//! it is kept, and needs neither a window nor files.

use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow};
use backup_sim::stash::{Catalogue, Grid, Id, Item, Place, Size, Stash};

use crate::content::models::bolted;
use crate::content::placeholders;

/// The first version of the file in which parts only fit where their real ones do.
pub(crate) const LIKE_REAL_ONES: u32 = 4;

/// Large enough for a gun and everything that was ever on it.
const BENCH: Size = Size::new(60, 60);
/// The first row that no gun reaches, however long it gets.
const BESIDE: u8 = 10;

/// What a part that was on this gun is called now, and the place that it is at.
fn now_on(gun: &str, place: &str, part: &str) -> Option<(&'static str, &'static str)> {
    Some(match (gun, part) {
        ("g9", "dtt_ar15") => ("trigger", "dtt_g9"),
        ("smg9", "dtt_ar15") => ("trigger", "dtt_smg9"),
        ("hyna", "dtt_ar15") => ("trigger", "dtt_hyna"),
        ("smg9", "timmy_trigger") => ("trigger", "giselle_trigger_smg9"),
        ("saba", "hoagie_grip") => ("grip", "hoagie_grip_saba"),
        ("saba", "skinny_grip") => ("grip", "skinny_grip_saba"),
        ("saba", "cheeky_stock") => ("stock", "strikefarce_stock"),
        ("saba", "trombone_stock") => ("stock", "tapioca_stock"),
        ("bernard", "hoagie_grip" | "skinny_grip") => ("grip", "bernard_rubber_grip"),
        ("add", "choke_artist") => ("choke", "choke_artist_add"),
        ("add", "loose_cannon") => ("choke", "loose_cannon_add"),
        (_, "shurfire_hush") if place == "muzzle" => ("silencer", "shurfire_hush"),
        (_, "sandbag_can") if place == "muzzle" => ("silencer", "sandbag_can"),
        (_, "slacks_can") if place == "muzzle" => ("silencer", "slacks_can"),
        (_, "huntx_can") if place == "muzzle" => ("silencer", "huntx_can"),
        _ => return None,
    })
}

/// The two muzzle devices of which there is one for each bore now. On a gun that fires more than 5.56 it
/// was the wider one.
const WIDER: [(&str, &str); 2] = [
    ("placeholder:jaymack_brake", "placeholder:jaymack_brake_30"),
    (
        "placeholder:silentco_hider",
        "placeholder:silentco_hider_30",
    ),
];

/// The parts of a gun from before that, by what they are now.
fn renamed(gun: &str, fitted: Vec<(String, Item)>, catalogue: &Catalogue) -> Vec<(String, Item)> {
    let bare = |kind: &str| kind.trim_start_matches("placeholder:").to_owned();
    let calibre = |item: &Item| catalogue.kind(item)?.calibre.clone();
    let barrel = fitted.iter().find(|(place, _)| place == "barrel");
    let barrel = barrel.and_then(|(_, item)| calibre(item));
    let fires = barrel.or_else(|| calibre(&catalogue.new_item(gun)));
    let is_wide = fires.is_some_and(|fires| fires != "core:5_56");
    let now = fitted.into_iter().map(|(place, item)| {
        let kind = &item.kind;
        if let Some((place, now)) = now_on(&bare(gun), &place, &bare(kind)) {
            return (place.to_owned(), renew(item, &format!("placeholder:{now}")));
        }
        let other = WIDER.iter().find(|(old, _)| is_wide && *old == kind);
        let new = other.map(|(_, new)| *new);
        (place, new.map_or(item.clone(), |new| renew(item, new)))
    });
    now.collect()
}

fn renew(item: Item, kind: &str) -> Item {
    Item {
        kind: kind.into(),
        ..item
    }
}

/// What is given to a gun from an old file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gives {
    Nothing,
    /// Only the sections of rail that are needed on holes.
    Rails,
    /// Whatever is needed, and its parts are what they are called now.
    All,
}

/// Put these on a gun that lies there bare, by the names of their places, with what they are given. Returns what cannot be on it any more. A gun on which
/// everything fits stays as it is, so it does no harm to do this twice.
pub(crate) fn take_over(
    stash: &mut Stash,
    id: Id,
    mut parts: Vec<(String, Item)>,
    gives: Gives,
    catalogue: &Catalogue,
) -> Result<Vec<Item>> {
    let gun = stash.get(id).context("there is no such gun")?.item.clone();
    if gives == Gives::All {
        parts = renamed(&gun.kind, parts, catalogue);
    }
    let Built { mut on, mut off } = build(&gun, parts, gives, catalogue)?;
    put_on(stash, id, &mut on, catalogue);
    off.extend(on.into_iter().map(|(_, item)| item));
    Ok(off)
}

/// A gun as it can be, and what cannot be on it.
struct Built {
    on: Vec<(u8, Item)>,
    off: Vec<Item>,
}

/// Put a gun together from these parts, by the names of their places. If it gives all, parts that lack
/// something get it, and a place that is left empty gets something that goes there.
fn build(
    gun: &Item,
    wanted: Vec<(String, Item)>,
    gives: Gives,
    catalogue: &Catalogue,
) -> Result<Built> {
    let mut bench = Stash::new(BENCH);
    // Its stock is set later, when it is there.
    let bare = Item {
        dials: [0; 3],
        ..gun.clone()
    };
    let added = bench.add_anywhere(&bare, Grid::Stash, catalogue);
    let id = added.map_err(|why| anyhow!("{} cannot be put together: {why:?}", gun.kind))?;
    let kind = catalogue.kind(gun);
    let mounts = kind.map_or(&[][..], |kind| &kind.mounts);
    let (mut left, mut off) = (Vec::new(), Vec::new());
    for (name, item) in wanted {
        match mounts.iter().position(|mount| mount.name == name) {
            Some(at) => left.push((at as u8, item)),
            None => off.push(item),
        }
    }
    let had: BTreeSet<u8> = left.iter().map(|(at, _)| *at).collect();
    put_on(&mut bench, id, &mut left, catalogue);
    if gives != Gives::Nothing {
        let usual = placeholders::comes_with(&gun.kind)?;
        let usual = |at: u8| usual.get(&mounts.get(usize::from(at))?.name).copied();
        // What needs the least first: a mount before the scope that goes on it.
        loop {
            let ways = left.iter().enumerate().filter_map(|(i, (at, item))| {
                let (with, new) = with_what_it_needs(&bench, id, *at, item, usual, catalogue)?;
                let is_rail = |at: u8| {
                    let mount = mounts.get(usize::from(at));
                    mount.is_some_and(|mount| bolted::carries(&mount.name).is_some())
                };
                let is_new = |on: u8| bench.fitted(id).all(|(there, ..)| there != on);
                let more = with.fitted(id).map(|(on, ..)| on).filter(|on| is_new(*on));
                let more: Vec<u8> = more.collect();
                let only_rails = more.iter().all(|on| on == at || is_rail(*on));
                if gives == Gives::Rails && !only_rails {
                    return None;
                }
                Some((new, i, with))
            });
            let Some((_, i, with)) = ways.min_by_key(|(new, i, _)| (*new, *i)) else {
                break;
            };
            bench = with;
            left.remove(i);
            put_on(&mut bench, id, &mut left, catalogue);
        }
        for at in had.into_iter().filter(|_| gives == Gives::All) {
            let Some(mount) = mounts.get(usize::from(at)) else {
                continue;
            };
            let is_empty = bench.fitted(id).all(|(taken, ..)| taken != at);
            if is_empty {
                let mut others: Vec<_> = mount.takes.iter().map(String::as_str).collect();
                others.sort_by_key(|kind| catalogue.value(&catalogue.new_item(kind)));
                others.retain(|_| mount.is_needed);
                let place = Place::Fitted { to: id, at };
                let mut all = usual(at).into_iter().chain(others);
                all.any(|kind| {
                    bench
                        .add(catalogue.new_item(kind), place, catalogue)
                        .is_ok()
                });
            }
        }
    }
    off.extend(left.into_iter().map(|(_, item)| item));
    let on = bench.fitted(id).map(|(at, _, on)| (at, on.item.clone()));
    let on = on.collect();
    let loose = bench
        .things()
        .filter(|(thing, packed)| *thing != id && !matches!(packed.place, Place::Fitted { .. }));
    off.extend(loose.map(|(_, packed)| packed.item.clone()));
    Ok(Built { on, off })
}

/// Put on whatever goes on. The rest stays in the list.
fn put_on(stash: &mut Stash, gun: Id, left: &mut Vec<(u8, Item)>, catalogue: &Catalogue) {
    loop {
        let before = left.len();
        left.retain(|(at, item)| {
            let place = Place::Fitted { to: gun, at: *at };
            stash.add(item.clone(), place, catalogue).is_err()
        });
        if left.len() == before {
            return;
        }
    }
}

/// Something loose, where it is in nobody's way.
fn lay_beside(bench: &mut Stash, item: &Item, catalogue: &Catalogue) -> Option<Id> {
    let tiles = (BESIDE..BENCH.high).flat_map(|y| (0..BENCH.wide).map(move |x| (x, y)));
    let (grid, turned) = (Grid::Stash, false);
    let mut places = tiles.map(|(x, y)| Place::Tiles { grid, x, y, turned });
    places.find_map(|place| bench.add(item.clone(), place, catalogue).ok())
}

/// The bench with this on the gun, and new ones of what it needs before that, of which there are that
/// many. Only what the gun comes with makes room for those.
fn with_what_it_needs(
    bench: &Stash,
    gun: Id,
    at: u8,
    item: &Item,
    usual: impl Fn(u8) -> Option<&'static str>,
    catalogue: &Catalogue,
) -> Option<(Stash, usize)> {
    let steps = bench.steps(gun, at, &item.kind, catalogue)?;
    let there = |at: u8| {
        let mut on = bench.fitted(gun);
        on.find(|(taken, ..)| *taken == at)
            .map(|(_, _, on)| on.item.kind.as_str())
    };
    let is_free = |at: u8| there(at).is_none_or(|kind| Some(kind) == usual(at));
    if !steps.off.is_empty() || !steps.first.iter().all(|(at, _)| is_free(*at)) {
        return None;
    }
    let mut bench = bench.clone();
    let new = steps.first.iter();
    let new = new.map(|(at, kind)| (*at, catalogue.new_item(kind)));
    for (at, item) in new.chain([(at, item.clone())]) {
        let id = lay_beside(&mut bench, &item, catalogue)?;
        bench
            .fit_at(id, Place::Fitted { to: gun, at }, catalogue)
            .ok()?;
    }
    Some((bench, steps.first.len()))
}

/// Lay down what came off, wherever there is room. Returns what all that is worth that there is no
/// room for, so that nobody loses anything.
pub(crate) fn lay_down(stash: &mut Stash, off: Vec<Item>, catalogue: &Catalogue) -> u32 {
    let mut owed = 0u32;
    for item in off {
        let grids = [Grid::Stash, Grid::Backpack, Grid::Vest].into_iter();
        let mut added = grids.map(|grid| stash.add_anywhere(&item, grid, catalogue));
        if !added.any(|added| added.is_ok()) {
            owed = owed.saturating_add(catalogue.value(&item));
        }
    }
    owed
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;

    use super::super::stash::Locker;
    use super::*;

    /// A stash from a file like this, and the file.
    fn read(file: &str) -> (Locker, PathBuf) {
        let folder = std::env::temp_dir().join(format!("backup-stash-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash.json");
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, file).unwrap();
        let locker = Locker::at(path.clone()).unwrap();
        assert!(!path.with_extension("json.broken").exists());
        (locker, path)
    }

    fn short(kind: &str) -> String {
        kind.replace("placeholder:", "")
    }

    /// What is on the first gun of a kind, by the names of the places.
    fn on(locker: &Locker, gun: &str) -> BTreeMap<String, String> {
        let mut things = locker.stash.things();
        let gun = things.find(|(_, p)| short(&p.item.kind) == gun).unwrap();
        let mounts = &locker.catalogue.kind(&gun.1.item).unwrap().mounts;
        assert_eq!(locker.stash.is_sound(gun.0, &locker.catalogue), Ok(()));
        let on = locker.stash.fitted(gun.0);
        let on = on.map(|(at, _, on)| {
            let name = mounts[usize::from(at)].name.clone();
            (name, short(&on.item.kind))
        });
        // Every old gun has got one, and that is not what is asked.
        on.filter(|(name, _)| name != placeholders::MAGAZINE)
            .collect()
    }

    /// Everything that is on nothing.
    fn loose(locker: &Locker) -> Vec<String> {
        let things = locker.stash.things();
        let loose = things.filter(|(_, p)| !matches!(p.place, Place::Fitted { .. }));
        let mut loose: Vec<_> = loose.map(|(_, p)| short(&p.item.kind)).collect();
        loose.sort();
        loose
    }

    /// A gun lying in the stash of an old file with only these on it.
    fn gun(gun: &str, y: u8, on: &[(&str, &str)]) -> String {
        let on = on
            .iter()
            .map(|(place, kind)| format!(r#""{place}": "placeholder:{kind}""#));
        let on = on.collect::<Vec<_>>().join(", ");
        format!(
            r#"{{"kind": "placeholder:{gun}", "in": "stash", "x": 0, "y": {y}, "turned": false, "fitted": {{{on}}}}}"#
        )
    }

    fn file(version: u32, money: u32, things: &[String]) -> String {
        let things = things.join(", ");
        format!(r#"{{"version": {version}, "money": {money}, "things": [{things}]}}"#)
    }

    /// Every part that went on a gun that its real one does not fit, and what it is now.
    #[test]
    fn what_does_not_fit_any_more_becomes_what_does() {
        for (name, had, has) in [
            ("g9", ("trigger", "dtt"), ("trigger", "dtt_g9")),
            ("smg9", ("trigger", "dtt"), ("trigger", "dtt_smg9")),
            ("mk4", ("trigger", "dtt"), ("trigger", "dtt_ar15")),
            ("mk16", ("trigger", "dtt"), ("trigger", "dtt_ar15")),
            ("novacain", ("trigger", "dtt"), ("trigger", "dtt_ar15")),
            ("giselle", ("trigger", "dtt"), ("trigger", "dtt_ar15")),
            (
                "smg9",
                ("trigger", "timmy_trigger"),
                ("trigger", "giselle_trigger_smg9"),
            ),
            (
                "saba",
                ("grip", "hoagie_grip"),
                ("grip", "hoagie_grip_saba"),
            ),
            (
                "saba",
                ("grip", "skinny_grip"),
                ("grip", "skinny_grip_saba"),
            ),
            (
                "saba",
                ("stock", "cheeky_stock"),
                ("stock", "strikefarce_stock"),
            ),
            (
                "saba",
                ("stock", "trombone_stock"),
                ("stock", "tapioca_stock"),
            ),
            (
                "bernard",
                ("grip", "hoagie_grip"),
                ("grip", "bernard_rubber_grip"),
            ),
        ] {
            let (locker, path) = read(&file(3, 0, &[gun(name, 0, &[had])]));
            let expected = BTreeMap::from([(has.0.to_owned(), has.1.to_owned())]);
            assert_eq!(on(&locker, name), expected, "{had:?} on {name}");
            assert_eq!(loose(&locker), [name]);
            assert_eq!(locker.money, 0);
            // It is saved like that, and is the same the next time.
            locker.save();
            let again = Locker::at(path.clone()).unwrap();
            assert_eq!(on(&again, name), expected);
            fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    /// What it needs is given with it, and only then.
    #[test]
    fn a_part_that_needs_something_now_gets_it() {
        let hyna = |barrel| {
            let more = [("bolt", "hyna_bolt"), ("muzzle", "sandbag_can")];
            [&[("barrel", barrel), ("trigger", "dtt")], &more[..]].concat()
        };
        for (name, had, has) in [
            (
                "hyna",
                hyna("hyna_barrel"),
                "barrel:hyna_barrel bolt:second_cut_bolt muzzle:jaymack_brake silencer:sandbag_can trigger:dtt_hyna",
            ),
            (
                "hyna",
                hyna("dna_300_barrel"),
                "barrel:dna_300_barrel bolt:second_cut_bolt muzzle:jaymack_brake_30 silencer:sandbag_can trigger:dtt_hyna",
            ),
            (
                "hyna",
                vec![("barrel", "dna_300_barrel"), ("muzzle", "silentco_hider")],
                "barrel:dna_300_barrel muzzle:silentco_hider_30",
            ),
            (
                "mk7",
                vec![
                    ("barrel", "mk7_barrel"),
                    ("muzzle", "slacks_can"),
                    ("trigger", "mk7_dtt"),
                ],
                "barrel:mk7_barrel muzzle:mk7_hider silencer:slacks_can trigger:dtt_mk7",
            ),
            (
                "mk7",
                vec![("barrel", "mk7_7_62_barrel"), ("muzzle", "silentco_hider")],
                "barrel:mk7_7_62_barrel muzzle:silentco_hider_30",
            ),
            (
                "huntx",
                vec![("barrel", "huntx_6_8_pipe"), ("muzzle", "huntx_can")],
                "barrel:huntx_6_8_pipe muzzle:huntx_brake silencer:huntx_can",
            ),
            (
                "huntx",
                vec![("barrel", "huntx_barrel"), ("muzzle", "sandbag_can")],
                "barrel:huntx_barrel muzzle:jaymack_brake_30 silencer:sandbag_can",
            ),
            (
                "mk4",
                vec![("barrel", "mk4_barrel"), ("muzzle", "shurfire_hush")],
                "barrel:mk4_barrel muzzle:shurfire_prong silencer:shurfire_hush",
            ),
            (
                "smg9",
                vec![("stock", "cheeky_stock")],
                "adapter:rear_rail stock:cheeky_stock",
            ),
            (
                "saba",
                vec![("sight", "eyeotek_holo")],
                "rail:side_saddle_mount sight:eyeotek_holo",
            ),
            (
                "bernard",
                vec![("sight", "red_dot")],
                "rail:aimless_rail sight:red_dot",
            ),
            (
                "g9",
                vec![
                    ("barrel", "g9_barrel"),
                    ("slide", "g9_slide"),
                    ("sight", "red_dot"),
                ],
                "barrel:g9_barrel sight:red_dot slide:zebra_slide",
            ),
            (
                "add",
                vec![
                    ("barrel", "add_barrel"),
                    ("muzzle", "add_choke_adapter"),
                    ("choke", "choke_artist"),
                ],
                "barrel:add_barrel choke:choke_artist_add muzzle:add_choke_adapter",
            ),
        ] {
            let (locker, path) = read(&file(3, 0, &[gun(name, 0, &had)]));
            let has: BTreeMap<String, String> = has
                .split(' ')
                .map(|pair| pair.split_once(':').unwrap())
                .map(|(place, on)| (place.to_owned(), on.to_owned()))
                .collect();
            assert_eq!(on(&locker, name), has, "{had:?} on {name}");
            fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }

    /// What can be on it no more lies in the stash, and the place has something else that goes there.
    #[test]
    fn what_goes_nowhere_any_more_is_kept() {
        let had = [
            ("barrel", "novacain_barrel"),
            ("stock", "mk16_stock"),
            ("trigger", "mk16_trigger"),
            ("handguard", "novacain_handguard"),
        ];
        let loose_dtt =
            r#"{"kind": "placeholder:dtt", "in": "stash", "x": 0, "y": 5, "turned": false}"#;
        let things = [gun("novacain", 0, &had), loose_dtt.to_owned()];
        let (locker, path) = read(&file(3, 0, &things));
        let now = on(&locker, "novacain");
        assert_eq!(now["trigger"], "novacain_trigger");
        assert_eq!(
            loose(&locker),
            ["dtt_ar15", "mk16_stock", "mk16_trigger", "novacain"]
        );
        assert_eq!(locker.money, 0);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// With no room anywhere, one gets what it is worth.
    #[test]
    fn a_full_stash_pays_for_what_it_cannot_hold() {
        let catalogue = placeholders::catalogue().unwrap();
        let rows = placeholders::STASH_SIZE.high;
        let mut things = vec![gun("novacain", 0, &[("trigger", "mk16_trigger")])];
        for y in 0..rows {
            for x in 0..placeholders::STASH_SIZE.wide {
                if y > 1 || x > 4 {
                    things.push(format!(
                        r#"{{"kind": "placeholder:gate_grip", "in": "stash", "x": {x}, "y": {y}, "turned": false}}"#
                    ));
                }
            }
        }
        let (locker, path) = read(&file(3, 7, &things));
        let worth = catalogue.value(&catalogue.new_item("placeholder:mk16_trigger"));
        assert!(worth > 0);
        assert_eq!(locker.money, 7 + worth);
        let kept = loose(&locker);
        assert_eq!(kept.len(), things.len(), "all that was there");
        assert!(!kept.contains(&"mk16_trigger".to_owned()));
        // Only once: it is saved as it is now.
        locker.save();
        assert_eq!(Locker::at(path.clone()).unwrap().money, 7 + worth);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// Nothing is given for a file of now, whatever somebody took off.
    #[test]
    fn only_old_files_are_given_something() {
        let things = [gun("smg9", 0, &[("stock", "cheeky_stock")])];
        let (locker, path) = read(&file(LIKE_REAL_ONES, 0, &things));
        assert_eq!(on(&locker, "smg9"), BTreeMap::new());
        assert_eq!(
            loose(&locker),
            ["cheeky_stock", "smg9"],
            "but it is not lost"
        );
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// A second sight or a magnifier with no first sight before it lies in the stash.
    #[test]
    fn a_second_sight_alone_is_laid_down() {
        let things = [
            gun("mk4", 0, &[("canted", "side_eye")]),
            gun(
                "mk7",
                3,
                &[("sight", "red_dot"), ("magnifier", "eyeotek_g30")],
            ),
        ];
        let (locker, path) = read(&file(LIKE_REAL_ONES, 0, &things));
        assert_eq!(on(&locker, "mk4"), BTreeMap::new());
        assert_eq!(on(&locker, "mk7").len(), 1);
        assert_eq!(loose(&locker), ["eyeotek_g30", "mk4", "mk7", "side_eye"]);
        assert_eq!(locker.money, 0);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// Stashes from elsewhere: `BACKUP_OLD_STASHES=folder cargo test old_stashes -- --ignored`.
    #[test]
    #[ignore = "needs a folder of copies"]
    fn old_stashes_are_taken_over() {
        let folder = std::env::var("BACKUP_OLD_STASHES").unwrap();
        for entry in fs::read_dir(folder).unwrap() {
            let from = entry.unwrap().path();
            let text = fs::read_to_string(&from).unwrap();
            let (locker, path) = read(&text);
            let old: serde_json::Value = serde_json::from_str(&text).unwrap();
            let had = old["things"]
                .as_array()
                .unwrap()
                .iter()
                .map(|thing| 1 + thing["fitted"].as_object().map_or(0, |fitted| fitted.len()));
            let had: usize = had.sum();
            let has = locker.stash.things().count();
            println!("{}: {had} -> {has}, {} money", from.display(), locker.money);
            println!("  loose: {}", loose(&locker).join(" "));
            for (id, packed) in locker.stash.things() {
                assert_eq!(locker.stash.is_sound(id, &locker.catalogue), Ok(()));
                if placeholders::is_gun(&packed.item.kind) {
                    let parts = locker
                        .stash
                        .fitted(id)
                        .map(|(_, _, on)| short(&on.item.kind));
                    let parts: Vec<_> = parts.collect();
                    println!("  {}: {}", short(&packed.item.kind), parts.join(" "));
                }
            }
            assert!(has >= had, "nothing is lost");
            fs::remove_dir_all(path.parent().unwrap()).unwrap();
        }
    }
}
