use backup_sim::character::{Character, Record, Stat, Stats};
use backup_sim::stash::Item;

use super::*;
use crate::online::things::things;

const GUN: &str = "placeholder:xrc";

/// Somebody to whom traders sell everything.
fn trusted() -> Character {
    let stats = Stats::new([3, 3, 3, 3, 3, Stats::MOST]).unwrap();
    Character::restore(stats, 100_000, Record::default()).unwrap()
}

/// Somebody with money, a gunbench, and one such gun, to whom traders sell everything.
fn somebody() -> (Locker, Id) {
    let mut locker = Locker::unsaved().unwrap();
    locker.money = 100_000;
    locker.charisma = Stats::MOST;
    locker.made.insert("core:gunbench".into());
    let before = locker.stash.next();
    let trader = crate::trade::cheapest(GUN, &locker);
    match trader {
        Some(bought) => {
            crate::trade::buy(&mut locker, &bought.trader, GUN, bought.price).unwrap();
        }
        None => {
            let all = &locker.catalogue;
            let new = all.new_item(GUN);
            locker
                .stash
                .add_anywhere(&new, backup_sim::stash::Grid::Stash, all)
                .unwrap();
        }
    }
    let gun = (before..).find(|id| locker.stash.get(*id).is_some_and(|p| p.item.kind == GUN));
    (locker, gun.unwrap())
}

/// Everything that can be tried at each place of the gun, and how the gun is with it.
fn tries(locker: &Locker, gun: Id) -> Vec<(String, Design)> {
    let design = plan::design(locker, gun).unwrap();
    let there = there(locker, Some(gun), &design.gun);
    let kind = there.kind(&there.new_item(&design.gun)).unwrap();
    let mut all = Vec::new();
    for (at, mount) in (0..).zip(&kind.mounts) {
        for part in &mount.takes {
            let with = design.with(at, Some(part), &there);
            all.extend(with.map(|with| (part.clone(), with)));
        }
    }
    all
}

/// Whatever is built here is found good by whoever does the same with what the player really has.
#[test]
fn what_is_built_is_paid_once_and_can_be_done_again_there() {
    let (locker, gun) = somebody();
    let tries = tries(&locker, gun);
    assert!(tries.len() > 10, "only {}", tries.len());
    let mut bought = 0;
    for (part, design) in tries {
        let plan = Plan::of(&locker, Some(gun), &design);
        assert_eq!(plan.problems, Vec::<String>::new(), "{part}");
        if plan.is_done() {
            continue;
        }
        let total = plan.total;
        bought += usize::from(total > 0);
        let (mut here, mut there) = (locker.clone(), locker.clone());
        let deal = plan.build(&mut here).unwrap();
        assert_eq!(here.money, locker.money - total);
        assert_eq!(plan::design(&here, gun).unwrap().on, design.on, "{part}");
        let after = things(&here, |_| true);
        let done = deal.settle(&after, &mut there, &mut trusted());
        assert_eq!(done, Ok(()), "{part}");
        assert_eq!(there.money, here.money);
    }
    assert!(bought > 5);
}

#[test]
fn nothing_is_built_for_less_or_without_a_bench() {
    let (locker, gun) = somebody();
    let is_bought = |(_, design): &(String, Design)| Plan::of(&locker, Some(gun), design).total > 0;
    let (_, design) = tries(&locker, gun).into_iter().find(is_bought).unwrap();
    let mut here = locker.clone();
    let deal = Plan::of(&locker, Some(gun), &design)
        .build(&mut here)
        .unwrap();
    let after = things(&here, |_| true);
    let ask = |deal: &Deal, mut locker: Locker| deal.settle(&after, &mut locker, &mut trusted());
    let Deal::Build { buys } = &deal else {
        panic!("nothing is bought")
    };
    let mut cheap = buys.clone();
    cheap[0].price -= 1;
    assert!(ask(&Deal::Build { buys: cheap }, locker.clone()).is_err());
    assert!(ask(&Deal::Build { buys: vec![] }, locker.clone()).is_err());
    assert!(ask(&Deal::Arrange, locker.clone()).is_err());
    let mut without = locker.clone();
    without.made.clear();
    assert!(ask(&deal, without).is_err());
    let mut poor = locker.clone();
    poor.money = 0;
    assert!(ask(&deal, poor).is_err());
    assert_eq!(ask(&deal, locker), Ok(()));
}

#[test]
fn nothing_changes_without_money_or_room() {
    let (mut locker, gun) = somebody();
    let is_bought = |(_, design): &(String, Design)| Plan::of(&locker, Some(gun), design).total > 0;
    let (_, design) = tries(&locker, gun).into_iter().find(is_bought).unwrap();
    locker.money = 0;
    let before = things(&locker, |_| true);
    let plan = Plan::of(&locker, Some(gun), &design);
    assert!(!plan.problems.is_empty());
    assert!(plan.build(&mut locker).is_none());
    assert_eq!((things(&locker, |_| true), locker.money), (before, 0));

    // Every tile is taken, and all parts are to come off.
    let all = locker.catalogue.clone();
    let small = all.new_item("placeholder:bandage");
    for grid in [
        backup_sim::stash::Grid::Stash,
        backup_sim::stash::Grid::Vest,
        backup_sim::stash::Grid::Backpack,
    ] {
        while locker.stash.add_anywhere(&small, grid, &all).is_ok() {}
    }
    let bare = Design {
        gun: GUN.into(),
        on: Default::default(),
        slots: Default::default(),
    };
    let plan = Plan::of(&locker, Some(gun), &bare);
    assert!(plan.problems.iter().any(|why| why.contains("No room")));
    let draft = Plan::draft(&locker, Some(gun), &bare);
    assert_eq!(draft.problems, Vec::<String>::new());
    assert!(plan.build(&mut locker).is_none());
}

#[test]
fn what_lies_there_is_used_first_and_other_guns_keep_theirs() {
    let (mut locker, gun) = somebody();
    let is_bought = |(_, design): &(String, Design)| Plan::of(&locker, Some(gun), design).total > 0;
    let (part, design) = tries(&locker, gun).into_iter().find(is_bought).unwrap();
    let all = locker.catalogue.clone();
    // The same is on another gun already.
    let (mut other, second) = somebody();
    let there = Plan::of(&other, Some(second), &design).build(&mut other);
    assert!(there.is_some());
    let id = other
        .stash
        .fitted(second)
        .find(|(.., on)| on.item.kind == part);
    let (.., id, _) = id.map(|(at, id, _)| (at, id, ())).unwrap();
    let plan = Plan::of(&other, None, &design);
    assert!(plan.total > 0);
    let mut built = other.clone();
    plan.build(&mut built).unwrap();
    assert_eq!(built.stash.get(id), other.stash.get(id));

    let new: Item = all.new_item(&part);
    let own = locker
        .stash
        .add_anywhere(&new, backup_sim::stash::Grid::Stash, &all)
        .unwrap();
    let plan = Plan::of(&locker, Some(gun), &design);
    assert!(plan.lines.iter().any(|line| line.price.is_none()));
    plan.build(&mut locker).unwrap();
    assert!(locker.stash.fitted(gun).any(|(_, id, _)| id == own));
}

/// A magazine keeps the rounds in it, whether it comes off, stays or goes on.
#[test]
fn no_round_is_lost_or_new() {
    let (mut locker, gun) = somebody();
    let all = locker.catalogue.clone();
    let design = plan::design(&locker, gun).unwrap();
    let (at, magazine) = design
        .on
        .iter()
        .find(|(_, kind)| all.family(kind).is_some())
        .map(|(at, kind)| (*at, kind.clone()))
        .unwrap();
    let (_, id, _) = locker
        .stash
        .fitted(gun)
        .find(|(place, ..)| *place == at)
        .unwrap();
    locker.stash.set_rounds(id, &magazine, 3);
    let without = design.with(at, None, &all).unwrap();
    let before = locker.clone();
    let plan = Plan::of(&locker, Some(gun), &without);
    assert!(plan.build(&mut locker).is_some());
    let count = |locker: &Locker| locker.stash.get(id).map(|on| on.item.count);
    assert_eq!(count(&locker), Some(3));
    // It goes back on with the same rounds, and nothing is bought.
    let plan = Plan::of(&locker, Some(gun), &design);
    assert_eq!(plan.total, 0);
    plan.build(&mut locker).unwrap();
    assert_eq!(count(&locker), Some(3));
    let now = crate::trade::moved(&things(&before, |_| true), &things(&locker, |_| true));
    assert_eq!(now, crate::trade::Moved::Same);
}

#[test]
fn a_preset_brings_the_same_gun_back_and_says_what_is_missing() {
    let (mut locker, gun) = somebody();
    let design = plan::design(&locker, gun).unwrap();
    let mut bench = Gunbench::open(&locker);
    bench.put_on(gun, &locker);
    bench.save(&mut locker);
    assert_eq!(locker.presets.len(), 1);
    let (again, lost) = Design::of(&locker.presets[0], &locker.catalogue);
    assert_eq!((again, lost), (design.clone(), vec![]));

    // Without that gun a new one is bought, if somebody sells it.
    let all = locker.catalogue.clone();
    locker.stash.throw_away(gun, &all).unwrap();
    let plan = Plan::of(&locker, None, &design);
    let is_sold = crate::trade::cheapest(GUN, &locker).is_some();
    assert_eq!(plan.problems.is_empty(), is_sold);

    let odd = Preset {
        name: "Odd".into(),
        gun: GUN.into(),
        parts: [
            ("barrel", "placeholder:nothing_like_it"),
            ("tail", "placeholder:tin"),
        ]
        .map(|(place, kind)| (place.into(), kind.into()))
        .into(),
        slots: [("tail".into(), 3)].into(),
    };
    let (design, lost) = Design::of(&odd, &all);
    assert!(design.on.is_empty());
    assert_eq!(lost.len(), 2);
    let nowhere = Preset {
        gun: "placeholder:no_such_gun".into(),
        ..odd
    };
    let (design, _) = Design::of(&nowhere, &all);
    let plan = Plan::of(&locker, None, &design);
    assert_eq!(plan.gun, None);
    assert!(!plan.problems.is_empty());
    assert!(plan.build(&mut locker).is_none());
}

/// Whatever its magazine is called, and though a preset does not know what was in that.
#[test]
fn every_gun_is_its_own_preset() {
    let empty = Locker::unsaved().unwrap();
    for kind in crate::content::placeholders::weapons() {
        let mut locker = empty.clone();
        locker.stash.grow(60);
        locker.money = u32::MAX;
        locker.buy(kind, 100).unwrap();
        let gun = guns(&locker).into_iter().map(|(id, _)| id);
        let gun = gun.max().unwrap();
        let design = plan::design(&locker, gun).unwrap();
        assert_eq!(design.gun, kind);
        let preset = design.preset("Again".into(), &locker.catalogue);
        let (again, lost) = Design::of(&preset, &locker.catalogue);
        assert_eq!(lost, Vec::<String>::new(), "{kind}");
        let plan = Plan::of(&locker, Some(gun), &again);
        assert!(
            plan.is_done(),
            "{kind}: {:?} {:?}",
            plan.lines,
            plan.problems
        );
    }
}

/// What takes more charisma than they have is not shown, not bought by a preset, and not built there.
#[test]
fn what_is_closed_is_not_there() {
    const CLOSED: &str = "placeholder:pork_shop";
    let (mut locker, gun) = somebody();
    let bare = plan::design(&locker, gun).unwrap();
    let all = locker.catalogue.clone();
    let mounts = &all.kind(&all.new_item(GUN)).unwrap().mounts;
    let at = mounts.iter().position(|mount| mount.takes(CLOSED)).unwrap();
    let at = u8::try_from(at).unwrap();
    let open = there(&locker, Some(gun), GUN);
    let design = bare.with(at, Some(CLOSED), &open).unwrap();
    let preset = design.preset("Quiet".into(), &all);
    let sold = |locker: &Locker| {
        let draft = Plan::draft(locker, Some(gun), &bare);
        let mount = |at| rows(locker, Some(gun), &bare, &draft, at);
        let rows = (0..mounts.len() as u8).flat_map(mount);
        let sold = rows.filter(|row| matches!(row.from, From::Trader(..)));
        sold.map(|row| row.kind).collect::<Vec<_>>()
    };
    assert!(sold(&locker).iter().any(|kind| kind == CLOSED));
    let before = locker.clone();
    let deal = Plan::of(&locker, Some(gun), &design).build(&mut locker);
    let deal = deal.unwrap();
    let after = things(&locker, |_| true);

    let mut locker = before;
    locker.charisma = Stat::Charisma.first();
    for kind in sold(&locker) {
        assert!(crate::trade::cheapest(&kind, &locker).is_some(), "{kind}");
        assert_ne!(kind, CLOSED);
    }
    let (again, _) = Design::of(&preset, &all);
    let plan = Plan::of(&locker, Some(gun), &again);
    assert!(!plan.problems.is_empty());
    assert!(plan.build(&mut locker).is_none());
    // Nor does whoever says that it was built get it.
    let settled = deal.settle(&after, &mut locker, &mut Character::default());
    assert!(
        matches!(settled, Err(crate::trade::Why::Charisma(_))),
        "{settled:?}"
    );
}

/// Do this for a frame.
fn frame(bench: &mut Gunbench, input: Input, locker: &mut Locker) -> Option<Deal> {
    let input = Input {
        width: 427.0,
        pointer: (400.0, 20.0),
        ..input
    };
    bench
        .update((&input, &Typed::default()), locker, Ok(()), 0.1)
        .0
}

fn up() -> Input {
    Input {
        up: true,
        ..Input::default()
    }
}

fn down() -> Input {
    Input {
        down: true,
        ..Input::default()
    }
}

fn enter() -> Input {
    Input {
        choose: true,
        ..Input::default()
    }
}

#[test]
fn a_gun_is_built_with_the_keys_alone() {
    let (mut locker, gun) = somebody();
    let mut bench = Gunbench::open(&locker);
    // Of the first gun, the next place on it.
    bench.put_on(gun, &locker);
    frame(&mut bench, Input::default(), &mut locker);
    let is_bought = |(_, design): &(String, Design)| Plan::of(&locker, Some(gun), design).total > 0;
    let (_, design) = tries(&locker, gun).into_iter().find(is_bought).unwrap();
    bench.design = Some(design.clone());
    // Up from nothing is the last, which builds it.
    frame(&mut bench, up(), &mut locker);
    assert_eq!(bench.walks_on(), Some(Spot::Build));
    assert!(frame(&mut bench, enter(), &mut locker).is_some());
    assert_eq!(plan::design(&locker, gun).unwrap().on, design.on);

    // It is kept as a preset, and that is chosen again.
    frame(&mut bench, up(), &mut locker);
    assert_eq!(bench.walks_on(), Some(Spot::Save));
    frame(&mut bench, enter(), &mut locker);
    assert!(bench.is_typing());
    let done = Typed {
        enter: true,
        ..Typed::default()
    };
    bench.update((&Input::default(), &done), &mut locker, Ok(()), 0.1);
    assert!(!bench.is_typing());
    bench.on = None;
    for _ in guns(&locker) {
        frame(&mut bench, down(), &mut locker);
    }
    frame(&mut bench, down(), &mut locker);
    assert_eq!(bench.walks_on(), Some(Spot::Preset(0)));
    bench.preset = None;
    frame(&mut bench, enter(), &mut locker);
    assert_eq!(bench.preset, Some(0));
}

/// With as many letters as there may be, and also for a gun with a long name.
#[test]
fn a_name_is_seen_as_a_whole() {
    let (mut locker, gun) = somebody();
    let mut bench = Gunbench::open(&locker);
    bench.put_on(gun, &locker);
    let mut names = BTreeSet::new();
    for kind in crate::content::placeholders::weapons() {
        bench.design = Some(Design {
            gun: kind.into(),
            on: Default::default(),
            slots: Default::default(),
        });
        for _ in 0..2 {
            if locker.presets.len() == MOST {
                locker.presets.clear();
                names.clear();
            }
            bench.save(&mut locker);
            let name = &locker.presets.last().unwrap().name;
            assert!(has_room(name), "{name}");
            assert!(names.insert(name.clone()), "{name} is there twice");
        }
    }
    bench.typed = Some(String::new());
    let typed = Typed {
        letters: vec!['W'; 40],
        ..Typed::default()
    };
    bench.write(&typed, &Input::default(), &mut locker);
    assert!(bench.typed.as_ref().is_some_and(|name| has_room(name)));
}

/// Also for what needs something else first, which the bench puts on by itself.
#[test]
fn what_is_pointed_at_tells_how_the_gun_would_be() {
    let (mut locker, gun) = somebody();
    let mut bench = Gunbench::open(&locker);
    bench.put_on(gun, &locker);
    frame(&mut bench, Input::default(), &mut locker);
    let mut with_others = 0;
    let places = locker.stash.fitted(gun).map(|(at, ..)| at).max().unwrap();
    for at in 0..=places {
        bench.parts.as_mut().unwrap().choose(Some(at));
        frame(&mut bench, Input::default(), &mut locker);
        let design = bench.design.clone().unwrap();
        let there = there(&locker, Some(gun), &design.gun);
        let draft = bench.draft.as_ref().unwrap();
        for row in rows(&locker, Some(gun), &design, draft, at) {
            let From::Trader(_, _, kind) = row.from else {
                continue;
            };
            bench.tried = None;
            bench.try_on(Some(Subject::New(kind)), &locker);
            let (_, then) = bench.tried.clone().unwrap();
            let then = then.unwrap_or_else(|| panic!("nothing is known of {kind}"));
            let with = design.with(at, Some(kind), &there).unwrap();
            let on = then.fitted(gun).count();
            assert_eq!(on, with.on.len(), "{kind}");
            with_others += usize::from(row.also.is_some());
        }
    }
    assert!(with_others > 0);
}
