//! The elite raider: gets behind something after a few shots, comes from elsewhere, and leaves
//! whoever is well a chance to answer. With the one from the pack.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup::content::placeholders;
use backup_sim::STEP_RATE;
use backup_sim::enemies::Kind;
use backup_sim::health::{Armour, Health};
use backup_sim::level::{Block, Level};
use backup_sim::player::EYE_HEIGHT;
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::{Hunt, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// A plate carrier with level III plates and a combat helmet.
const GOOD: ([Armour; 4], [Armour; 2]) = {
    const NONE: Armour = Armour {
        holds: 0,
        rating: 0,
    };
    const PLATE: Armour = Armour {
        holds: 200,
        rating: 30,
    };
    const HELMET: Armour = Armour {
        holds: 80,
        rating: 26,
    };
    ([HELMET, NONE, NONE, NONE], [PLATE; 2])
};

/// Nothing gets through it.
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

/// 60 m to each side, with walls here and there that nobody sees over.
fn yard() -> Level {
    let mut level = Level::filled([120, 8, 120], Block::Air);
    level.fill([0; 3], [120, 1, 120], Block::Grass);
    for (i, x) in (12..110).step_by(16).enumerate() {
        for z in (10 + i as i32 % 2 * 8..110).step_by(16) {
            level.fill([x, 1, z], [x + 5, 7, z + 2], Block::Concrete);
        }
    }
    level.spawn = Vec3::new(30.0, 0.5, 30.0);
    level
}

fn eye(at: Vec3) -> Vec3 {
    at + Vec3::new(0.0, EYE_HEIGHT, 0.0)
}

fn did(event: &Event, what: Did) -> bool {
    matches!(event, Event::Enemy { did, .. } if *did == what)
}

#[test]
fn after_a_few_shots_they_are_behind_something_and_then_somewhere_else() {
    let (mut fights, mut hidden) = (0, 0);
    let mut places = Vec::new();
    for seed in 0..12 {
        let raid = Raid::new(yard(), seed, &Kit::default().rules().unwrap());
        let mut raid = raid.with_enemy(kind("elite_raider"));
        let (mut shots, mut since) = (0, None);
        let mut from: Vec<Vec3> = Vec::new();
        for step in 0..STEP_RATE * 60 {
            // Nothing hurts the player.
            raid.wear(PROOF, [Armour::default(); 2]);
            let events = raid.step(&Command::default());
            let one = raid.state().enemies[0].unwrap();
            if events.iter().any(|event| did(event, Did::Fired)) {
                shots += 1;
                if from
                    .last()
                    .is_none_or(|last| (*last - one.position).length() > 4.0)
                {
                    from.push(one.position);
                }
                if shots == 6 {
                    (shots, since) = (0, Some(step));
                    fights += 1;
                }
            }
            let is_seen = raid
                .level()
                .is_seen(eye(raid.state().players[0].position), eye(one.position));
            if since.is_some_and(|since| step - since < STEP_RATE * 6) && !is_seen {
                hidden += 1;
                since = None;
            }
        }
        places.push(from.len());
    }
    println!("{hidden} of {fights} times behind something, places: {places:?}");
    assert!(
        fights >= 12 && hidden * 10 >= fights * 8,
        "{hidden} of {fights}"
    );
    let moved = places.iter().filter(|places| **places >= 2).count();
    assert!(moved * 4 >= places.len() * 3, "{places:?}");
}

#[test]
fn whoever_is_well_lives_through_the_first_shots_and_has_time_before_them() {
    for (map, seeds) in [("yard", 0..60), ("forest", 0..8), ("factory", 0..8)] {
        let mut hits = Vec::new();
        let mut soonest = u32::MAX;
        for seed in seeds {
            let level = match map {
                "yard" => yard(),
                map => {
                    let maps = maps::open().unwrap();
                    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
                    map.build(seed).unwrap()
                }
            };
            let raid = Raid::new(level, seed, &Kit::default().rules().unwrap());
            let mut raid = raid.with_enemy(kind("elite_raider"));
            raid.wear(GOOD.0, GOOD.1);
            let (mut noticed, mut first, mut hit) = (0, None, 0);
            for step in 0..STEP_RATE * 90 {
                for event in raid.step(&Command::default()) {
                    if did(&event, Did::Noticed) {
                        noticed = step;
                    } else if did(&event, Did::Fired) && first.is_none() {
                        first = Some(step);
                        soonest = soonest.min(step - noticed);
                    }
                    hit += u32::from(matches!(event, Event::Hurt { .. }));
                }
                if first.is_some_and(|first| step > first + STEP_RATE) {
                    break;
                }
            }
            assert!(first.is_some(), "{map} {seed}: nobody came");
            assert!(!raid.state().players[0].health.is_dead(), "{map} {seed}");
            hits.push(hit);
        }
        println!("{map}: hits of the first three {hits:?}, {soonest} steps from noticing");
        assert!(soonest >= STEP_RATE * 3 / 4, "{map}: {soonest} steps");
    }
}

#[test]
fn bandits_and_hunters_fight_them() {
    for id in ["bandit_b", "hunter"] {
        let mut dead = [0; 2];
        for seed in 0..10 {
            let mut level = yard();
            // The player is out of the way.
            level.fill([0, 1, 100], [100, 8, 101], Block::Concrete);
            level.spawn = Vec3::new(2.0, 0.5, 58.0);
            let at = |x, z| Vec3::new(x, 0.5, z);
            let mut raid = Raid::new(level, seed, &Kit::default().rules().unwrap())
                .with_enemy_at(kind("elite_raider"), at(30.0, 12.0), Turn::default())
                .with_enemy_at(kind(id), at(30.0, 24.0), Turn::default());
            for _ in 0..STEP_RATE * 120 {
                raid.step(&Command::default());
            }
            for (dead, one) in dead.iter_mut().zip(&raid.state().enemies) {
                *dead += u32::from(one.as_ref().is_some_and(|one| one.is_dead()));
            }
        }
        println!("of 10 fights with one {id} the elite raider lost {dead:?}");
        assert!(dead[1] > dead[0] && dead[1] >= 4, "{id}: {dead:?}");
    }
}

/// On the Moor others come in the places of the dead, but nobody in theirs.
#[test]
fn nobody_comes_instead_of_a_dead_one() {
    // They die of one shot, wherever it hits.
    let weak = |id| Kind {
        health: Health::new([1; 6], [Armour::default(); 4]),
        ..kind(id)
    };
    let wave = Wave {
        who: vec![weak("elite_raider"), weak("ugv_saw")],
        together: 2,
        every: STEP_RATE,
        lasts: u32::MAX,
        hunt: Some(Hunt { kills: 30, most: 2 }),
    };
    let kit = Kit {
        weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
        ..Kit::default()
    };
    let raid = Raid::new(yard(), 3, &kit.rules().unwrap());
    let mut raid = raid.with_waves(vec![wave]);
    let mut died = [0; 2];
    for _ in 0..STEP_RATE * 240 {
        raid.wear(PROOF, [Armour::default(); 2]);
        for event in raid.step(&shoots_at_the_nearest(&raid)) {
            if let Event::Wounded { who, wound, .. } = event {
                died[usize::from(who)] += u32::from(wound.killed);
            }
        }
    }
    println!("died: {died:?}");
    assert!(died[0] == 1 && died[1] > 1, "{died:?}");
}

fn shoots_at_the_nearest(raid: &Raid) -> Command {
    let now = raid.state();
    let from = now.players[0].eye();
    let all = now.enemies.iter().flatten().filter(|one| !one.is_dead());
    let ways = all
        .map(|one| one.middle())
        .filter(|at| raid.level().is_seen(from, *at) && (*at - from).length() < 25.0)
        .map(|at| at - from);
    let Some(way) = ways.min_by(|a, b| a.length().total_cmp(&b.length())) else {
        return Command::default();
    };
    let far = Vec3::new(way.x, 0.0, way.z).length();
    Command {
        yaw: Turn::towards(way.x, way.z).unwrap_or_default(),
        pitch: Turn::towards(way.y, -far).unwrap_or_default(),
        aiming: true,
        fire: now.step % 20 == 0,
        reload: now.step % 600 == 599,
        ..Command::default()
    }
}
