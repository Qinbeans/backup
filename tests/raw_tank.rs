//! Raw Tank, the boss of the Quarry: what stops a shot and what does not, his drill, his tank, and whether somebody alone
//! can beat him.

#[path = "shared/boss_fight.rs"]
mod boss_fight;

use std::collections::BTreeSet;

use backup::content::cast::Cast;
use backup::content::maps;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Mood};
use backup_sim::health::{Armour, Limb, Region, Wound};
use backup_sim::level::{Block, Level};
use backup_sim::protocol::{Command, Did, Event, Harm};
use backup_sim::raid::{Boss, Place, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

use boss_fight::{Fight, Plan, Whom, fight, good_gear, kind, level, mk4, tank};

const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

fn hall() -> Level {
    let mut level = Level::filled([60, 8, 60], Block::Air);
    level.fill([0, 0, 0], [60, 1, 60], Block::Rock);
    level.spawn = Vec3::new(15.0, 0.5, 20.0);
    level
}

/// He stands so far north of the player, and looks at them or away.
fn raid(level: Level, away: f32, looks: bool) -> Raid {
    let at = level.spawn - Vec3::new(0.0, 0.0, away);
    let facing = Turn::from_degrees(if looks { 180.0 } else { 0.0 });
    let raid = Raid::new(level, 3, &mk4().rules().unwrap());
    raid.with_enemy_at(kind("raw_tank"), at, facing)
}

/// The first shot at this height of him.
fn shot(height: f32, looks: bool, wanted: impl Fn(Mood) -> bool) -> (Wound, bool) {
    let mut raid = raid(hall(), 5.0, looks);
    let mut waits = 0;
    for step in 0..STEP_RATE * 12 {
        raid.wear(PROOF, [Armour::default(); 2]);
        let now = raid.state();
        let (one, eye) = (now.enemies[0].unwrap(), now.players[0].eye());
        waits = if wanted(one.mood) { waits + 1 } else { 0 };
        let to = one.position + Vec3::new(0.0, height, 0.0) - eye;
        let flat = Vec3::new(to.x, 0.0, to.z).length();
        let events = raid.step(&Command {
            yaw: Turn::towards(to.x, to.z).unwrap(),
            pitch: Turn::towards(to.y, -flat).unwrap(),
            aiming: true,
            fire: waits > 0 && step > 30 && step % 2 == 0,
            ..Command::default()
        });
        for event in events {
            if let Event::Wounded { wound, weak, .. } = event {
                return (wound, weak);
            }
        }
    }
    panic!("he was not hit at {height}");
}

#[test]
fn the_bucket_stops_nearly_all_in_front_and_his_tank_is_weak() {
    let (front, _) = shot(1.3, true, |mood| mood == Mood::Startled);
    assert!(front.stopped > front.damage * 10, "{front:?}");
    let (back, is_weak) = shot(1.55, false, |_| true);
    assert!(is_weak && back.damage >= 80, "{back:?}");
}

#[test]
fn nothing_covers_him_while_he_drills() {
    for mood in [Mood::Bracing, Mood::Quaking] {
        let (open, _) = shot(1.3, true, |now| now == mood);
        assert!(open.damage >= 40, "{mood:?}: {open:?}");
        assert_eq!(open.limb, Limb::Torso);
    }
}

/// What a shock did: steps from the warning to it, the wounds, and whether the eye left the sights.
#[derive(Debug, Default)]
struct Shock {
    warned: u32,
    wounds: Vec<Wound>,
    shaken: bool,
}

/// The first one. `moves` is what the player does so many steps after the warning.
fn shock(level: Level, away: f32, moves: impl Fn(u32) -> Command) -> Shock {
    let mut raid = raid(level, away, true);
    let mut shock = Shock::default();
    let (mut braced, mut quaked) = (None, None);
    for step in 0..STEP_RATE * 12 {
        let since = braced.map_or(0, |braced| step - braced);
        let command = match braced {
            Some(_) => moves(since),
            None => Command {
                aiming: true,
                ..Command::default()
            },
        };
        let before = raid.state().players[0].hands.aimed();
        for event in raid.step(&command) {
            match event {
                Event::Enemy {
                    did: Did::Braced, ..
                } => braced = Some(step),
                Event::Enemy {
                    did: Did::Quaked, ..
                } => {
                    quaked.get_or_insert(step);
                    shock.warned = since;
                }
                Event::Hurt {
                    how: Harm::Quake,
                    wound,
                    ..
                } => {
                    shock.wounds.push(wound);
                    shock.shaken = before == 1.0 && raid.state().players[0].hands.aimed() < 0.2;
                }
                _ => {}
            }
        }
        if quaked.is_some_and(|quaked| step - quaked > STEP_RATE) {
            return shock;
        }
    }
    panic!("no shock from {away} m: {shock:?}");
}

fn aims(_: u32) -> Command {
    Command {
        aiming: true,
        ..Command::default()
    }
}

#[test]
fn a_shock_comes_after_a_warning_and_gets_the_legs_once() {
    for away in [3.0, 6.0] {
        let shock = shock(hall(), away, aims);
        assert!(shock.warned >= STEP_RATE, "{shock:?}");
        assert_eq!(shock.wounds.len(), 1, "{shock:?}");
        assert_eq!(shock.wounds[0].limb.region(), Region::Legs, "{shock:?}");
        assert!(shock.shaken, "{shock:?}");
    }
}

/// Aside, back out of its reach, or up in the air at the right moment.
#[test]
fn one_gets_out_of_its_way() {
    let runs = |right: i8, forward: i8| {
        move |_: u32| Command {
            right,
            forward,
            // Whoever sprints does so ahead.
            sprint: right == 0,
            yaw: Turn::from_degrees(if right == 0 { 180.0 } else { 0.0 }),
            ..Command::default()
        }
    };
    let aside = shock(hall(), 4.0, runs(1, 0));
    assert!(aside.wounds.is_empty(), "aside: {aside:?}");
    let back = shock(hall(), 6.0, runs(0, 1));
    assert!(back.wounds.is_empty(), "back: {back:?}");
    let jumps = |since: u32| Command {
        jump: since >= 80,
        ..Command::default()
    };
    let over = shock(hall(), 5.0, jumps);
    assert!(over.wounds.is_empty(), "over it: {over:?}");
}

/// He begins when somebody is on the ground before him. They get behind a wall during the warning, or up on something.
#[test]
fn walls_and_whatever_is_higher_keep_it_off() {
    let mut level = hall();
    level.fill([32, 1, 34], [40, 5, 36], Block::Concrete);
    let behind = shock(level, 6.0, |since| Command {
        right: i8::from(since < 40),
        ..Command::default()
    });
    assert!(behind.wounds.is_empty(), "{behind:?}");
    let mut level = hall();
    level.fill([32, 1, 38], [36, 2, 42], Block::Crate);
    let on_it = shock(level, 5.0, |since| Command {
        right: i8::from(since < 28),
        ..Command::default()
    });
    assert!(on_it.wounds.is_empty(), "{on_it:?}");
}

/// Steps from his warnings to his blows.
#[test]
fn without_air_he_only_strikes_and_takes_longer_for_it() {
    let takes = |shoots: bool| {
        let mut raid = raid(hall(), 3.5, !shoots);
        let (mut leaked, mut braced, mut wound_up, mut took) = (false, 0, 0, None);
        for step in 0..STEP_RATE * 40 {
            raid.wear(PROOF, [Armour::default(); 2]);
            let now = raid.state();
            let (one, eye) = (now.enemies[0].unwrap(), now.players[0].eye());
            let to = tank(&one) - eye;
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            let loaded = now.players[0]
                .hands
                .loaded(0)
                .and_then(|loaded| loaded.magazine);
            let is_empty = loaded.is_none_or(|magazine| magazine.rounds == 0);
            let is_behind = one.ahead().dot(to) > 0.0;
            let events = raid.step(&Command {
                yaw: Turn::towards(to.x, to.z).unwrap(),
                pitch: Turn::towards(to.y, -flat).unwrap(),
                fire: shoots && !leaked && !is_empty && is_behind && step % 5 == 0,
                reload: is_empty && step % 20 == 10,
                // Round and behind him.
                right: -i8::from(shoots && !leaked),
                forward: i8::from(shoots && !leaked)
                    * (i8::from(flat > 3.5) - i8::from(flat < 2.5)),
                aiming: false,
                ..Command::default()
            });
            for event in events {
                let Event::Enemy { did, .. } = event else {
                    continue;
                };
                match did {
                    Did::Leaked => leaked = true,
                    Did::Braced => braced += u32::from(leaked),
                    Did::WoundUp => wound_up = step,
                    Did::Swung if leaked == shoots => {
                        took.get_or_insert(step - wound_up);
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(leaked, shoots, "the tank");
        assert_eq!(raid.state().enemies[0].unwrap().leaks(), shoots);
        assert_eq!(braced, 0, "he drilled without air");
        took.expect("he struck")
    };
    let (whole, broken) = (takes(false), takes(true));
    assert!(broken * 10 >= whole * 13, "{whole} and {broken} steps");
}

/// Once with the fifth wave and once more with the last, each time with one of each of his guards.
#[test]
fn he_only_comes_in_the_quarry() {
    let maps = maps::open().unwrap();
    for id in ["factory", "forest", "dam", "carpathia", "moor", "quarry"] {
        let map = maps.get(maps::Id::of(id).unwrap().number()).unwrap();
        let raid = map.raid().unwrap();
        for chance in 0..10 {
            let cast = Cast::of_raid(&raid, 0, chance).unwrap();
            let his = (0..cast.most()).filter(|who| cast.npc(*who).id.starts_with("raw_tank"));
            let his: Vec<usize> = his.collect();
            if id != "quarry" {
                assert!(his.is_empty(), "{id} {chance}");
                continue;
            }
            assert_eq!(his.len(), 10, "{chance}");
            assert_eq!(his[0], cast.first_boss());
            for five in his.chunks(5) {
                assert_eq!(cast.npc(five[0]).id, ALL.boss);
                let with: BTreeSet<_> =
                    five[1..].iter().map(|i| cast.npc(*i).id.as_str()).collect();
                assert_eq!(with, ALL.guards.iter().copied().collect(), "one of each");
            }
        }
        assert!(id != "quarry" || raid.boss.unwrap().comes == [5, 10]);
    }
}

const ALL: Whom = Whom {
    map: "quarry",
    boss: "raw_tank",
    guards: &[
        "raw_tank_guard_mk4",
        "raw_tank_guard_giselle",
        "raw_tank_guard_saba",
        "raw_tank_guard_mk7",
    ],
    away: boss_fight::AWAY,
};
const ALONE: Whom = Whom { guards: &[], ..ALL };

#[test]
fn one_person_who_goes_round_him_wins_and_one_who_stands_there_does_not() {
    let kit = mk4();
    let all: Vec<Fight> = (0..8)
        .map(|chance| {
            fight(
                &ALONE,
                chance,
                Plan::Circles([5.0, 9.0][chance as usize % 2]),
                &kit,
            )
        })
        .collect();
    let won = all.iter().filter(|fight| fight.won);
    assert!(won.clone().count() >= 5, "{all:#?}");
    assert!(won.clone().all(|fight| fight.took > 10.0), "{all:#?}");
    assert!(all.iter().all(|fight| fight.stood < 5.0), "{all:#?}");
    let stood: Vec<Fight> = (0..4)
        .map(|chance| fight(&ALONE, chance, Plan::Stands, &kit))
        .collect();
    let died = stood.iter().filter(|fight| fight.died).count();
    assert!(died >= 3, "{stood:#?}");
}

/// Every boss with their guards on their own map.
#[test]
#[ignore = "only prints numbers"]
fn how_hard_each_boss_is() {
    let one = |map, boss, guards| Whom {
        map,
        boss,
        guards,
        away: boss_fight::AWAY,
    };
    boss_fight::measure_all(&[
        ALL,
        one(
            "carpathia",
            "rick",
            &[
                "rick_guard_shaft",
                "rick_guard_shaft",
                "rick_guard_k47",
                "rick_guard_k74",
            ],
        ),
        one(
            "factory",
            "breaker_a",
            &[
                "breaker_guard_saba",
                "breaker_guard_giselle",
                "breaker_guard_mk4",
                "breaker_guard_hyna",
            ],
        ),
        one(
            "forest",
            "gunner_b",
            &[
                "gunner_guard_mk4",
                "gunner_guard_mk7",
                "gunner_guard_hyna",
                "gunner_guard_giselle",
            ],
        ),
    ]);
}

/// Whoever runs in and around them is dead soon, and whoever uses cover, takes their time and stays out of his way
/// can win, though not each time.
#[test]
fn with_his_guards_he_is_beaten_from_cover_or_not_at_all() {
    let kit = good_gear();
    let rushes = (0..6).map(|chance| fight(&ALL, chance, Plan::Circles(9.0), &kit));
    assert!(rushes.clone().all(|fight| !fight.won), "{rushes:#?}");
    let mut peeks = (0..20).map(|chance| fight(&ALL, chance, Plan::Peeks, &kit));
    assert!(peeks.any(|fight| fight.won), "nobody can");
}

/// They come with him, out of the same place, and go where he goes.
#[test]
fn his_guards_come_and_stay_with_him() {
    let kinds = std::iter::once(kind(ALL.boss)).chain(ALL.guards.iter().map(|id| kind(id)));
    let boss = Boss::new(kinds.collect(), vec![1], Place::Anywhere);
    let mut raid = Raid::new(level("quarry"), 5, &good_gear().rules().unwrap())
        .with_waves(vec![Wave::at_once(Vec::new())])
        .with_boss(boss);
    let mut far = Vec::new();
    for step in 0..STEP_RATE * 60 {
        raid.wear(PROOF, [Armour::default(); 2]);
        raid.step(&Command::default());
        let state = raid.state();
        let all: Vec<Enemy> = state.enemies.iter().flatten().copied().collect();
        if all.len() < 5 {
            assert!(step < STEP_RATE * 6, "{} of them came", all.len());
            continue;
        }
        for one in &all[1..] {
            let away = (one.position - all[0].position).length();
            assert!(!far.is_empty() || away < 12.0, "{away} m from him at first");
            assert!(away < 45.0, "{away} m from him after {step} steps");
            far.push(away);
        }
    }
    let mean = far.iter().sum::<f32>() / far.len() as f32;
    assert!(mean < 20.0, "{mean} m on average");
}
