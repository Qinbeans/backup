//! Solenya on Carpathia, with everything from the pack: who is in the camp, whether one person can
//! beat Rick, and what is found on them.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::pack::Npc;
use backup::content::{maps, placeholders, traders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Faction};
use backup_sim::level::Paths;
use backup_sim::player::BODY;
use backup_sim::protocol::{Command, Did, Event, Harm};
use backup_sim::raid::{Boss, Place, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

fn raid(chance: u64, kit: &Kit) -> Raid {
    let maps = maps::open().unwrap();
    let number = maps::Id::of("carpathia").unwrap().number();
    let map = maps.get(number).unwrap();
    let cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(map.build(chance).unwrap(), chance, &kit.rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

fn solenya(raid: &Raid) -> Vec<Enemy> {
    let all = raid.state().enemies.iter().flatten().copied();
    all.filter(|one| one.kind().faction == Some(Faction::Solenya))
        .collect()
}

#[test]
fn four_of_them_hold_the_camp_and_rick_comes_there_with_others() {
    let camp = raid(1, &Kit::default());
    let all = solenya(&camp);
    assert!(all.iter().all(|one| !one.leads()), "nobody leads them yet");
    let there = |all: &[Enemy]| {
        let near = all
            .iter()
            .filter(|one| camp.level().is_guarded(one.position));
        near.count()
    };
    assert!(there(&all) >= 4);
    let own = maps::open().unwrap();
    let own = own.get(maps::Id::of("carpathia").unwrap().number());
    let own = own.unwrap().raid().unwrap().boss.unwrap();
    assert_eq!(
        (own.who.as_str(), &own.comes[..]),
        ("core:rick", &[5, 10][..])
    );
    let who = std::iter::once(own.who).chain(own.with.unwrap().of);
    let who: Vec<String> = who
        .map(|id| id.trim_start_matches("core:").into())
        .collect();
    let kinds = Cast::new(who.len(), &who).unwrap().kinds().unwrap();
    let boss = Boss::new(kinds[..who.len()].to_vec(), vec![1], Place::Guarded);
    let mut raid = Raid::new(camp.level().clone(), 1, &Kit::default().rules().unwrap())
        .with_waves(vec![Wave::at_once(Vec::new())])
        .with_boss(boss);
    for _ in 0..STEP_RATE * 8 {
        raid.step(&Command::default());
    }
    let all = solenya(&raid);
    assert_eq!((all.len(), there(&all)), (4, 4));
    assert!(all[0].leads());
}

#[test]
fn a_quiet_minute_leaves_them_where_they_are() {
    let mut raid = raid(1, &Kit::default());
    let before = solenya(&raid);
    for _ in 0..STEP_RATE * 60 {
        raid.step(&Command::default());
    }
    for (from, to) in before.iter().zip(solenya(&raid)) {
        // Whoever fights somebody else meanwhile gets a little further.
        let far = (to.position - from.position).length();
        assert!(far < 45.0, "{far} m");
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    /// Goes round and round at so many metres, and shoots.
    Circles(f32),
    /// Stands there and shoots.
    Stands,
    /// Stands there and is only heard now and then.
    Waits,
}

/// How a fight ended, after how many seconds, and what hit the player: blows, those of them that
/// were with a shoulder, and shells.
#[derive(Clone, Copy, Debug)]
struct Fight {
    won: bool,
    died: bool,
    took: f32,
    blows: u32,
    rams: u32,
    shells: u32,
}

/// Somebody with a short gun and the usual armour, against one of them in the camp. They begin there,
/// as seen from its middle, and behind them, as they look north.
fn fight(id: &str, chance: u64, at: [f32; 2], plan: Plan) -> Fight {
    let kit = Kit {
        weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
        magazines: vec![("core:smg9_magazine", "core:9mm"); 6],
        ..Kit::default()
    };
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("carpathia").unwrap().number());
    let level = map.unwrap().build(chance).unwrap();
    let (middle, _) = level.guarded.unwrap();
    let kind = Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0];
    let raid = Raid::new(level, chance, &kit.rules().unwrap());
    let mut raid = raid.with_enemy_at(kind, middle, Turn::default());
    let ways = Paths::new(raid.level(), BODY);
    let from = middle + Vec3::new(at[0], 0.0, at[1]);
    raid.put_player(0, ways.stands(from, 6.0).unwrap());
    let mut result = Fight {
        won: false,
        died: false,
        took: 0.0,
        blows: 0,
        rams: 0,
        shells: 0,
    };
    let (mut side, mut stood) = (1, 0);
    for step in 0..STEP_RATE * 150 {
        let now = raid.state();
        let (one, player) = (now.enemies[0].unwrap(), now.players[0]);
        result.took = step as f32 / STEP_RATE as f32;
        (result.won, result.died) = (one.is_dead(), player.health.is_dead());
        if result.won || result.died {
            break;
        }
        let loaded = player.hands.loaded(0).and_then(|loaded| loaded.magazine);
        let is_empty = loaded.is_none_or(|magazine| magazine.rounds == 0);
        let to = one.middle() - player.eye();
        let flat = Vec3::new(to.x, 0.0, to.z).length();
        let is_seen = raid.level().is_seen(player.eye(), one.middle());
        // Whoever runs into something turns round.
        stood = if player.velocity.length() < 0.5 {
            stood + 1
        } else {
            0
        };
        if stood > 20 {
            (side, stood) = (-side, 0);
        }
        let (every, moves) = match plan {
            Plan::Circles(_) => (20, true),
            Plan::Stands => (20, false),
            Plan::Waits => (240, false),
        };
        let far = match plan {
            Plan::Circles(far) => far,
            _ => flat,
        };
        let fires = is_seen || plan == Plan::Waits;
        let events = raid.step(&Command {
            yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
            pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
            aiming: !moves,
            fire: fires && !is_empty && step % every == 0,
            reload: is_empty && step % 20 == 10,
            right: if moves { side } else { 0 },
            forward: i8::from(flat > far + 1.0) - i8::from(flat < far - 1.0),
            ..Command::default()
        });
        for event in events {
            match event {
                Event::Hurt { how, .. } => {
                    result.blows += u32::from(how == Harm::Blow);
                    result.shells += u32::from(how == Harm::Blast);
                }
                Event::Enemy {
                    did: Did::Rammed, ..
                } => result.rams += 1,
                _ => {}
            }
        }
    }
    result
}

/// This one only walks round him and never gets out of the way of his shoulder, and wins two fights
/// of five.
#[test]
fn one_person_who_keeps_moving_can_beat_rick() {
    let all = (0..8).map(|chance| fight("rick", chance, [0.0, 7.0], Plan::Circles(6.5)));
    let all: Vec<Fight> = all.collect();
    let won = all.iter().filter(|fight| fight.won);
    assert!(won.clone().count() >= 3, "{all:#?}");
    assert!(won.clone().all(|fight| fight.took > 5.0), "{all:#?}");
}

/// With a launcher he can do nothing at arm's length, so he puts his shoulder down instead.
#[test]
fn rick_rams_whoever_comes_close_and_nobody_far_away() {
    let near = (0..6).map(|chance| fight("rick", chance, [0.0, 5.0], Plan::Stands));
    let near: Vec<Fight> = near.collect();
    let rammed = near.iter().filter(|fight| fight.rams > 0).count();
    assert!(rammed >= 4, "{near:#?}");
    let far = (0..4).map(|chance| fight("rick", chance, [0.0, 18.0], Plan::Waits));
    let far: Vec<Fight> = far.collect();
    assert!(far.iter().all(|fight| fight.rams == 0), "{far:#?}");
}

/// Next to those who were there before.
#[test]
#[ignore = "only prints numbers"]
fn how_long_bosses_take() {
    for id in ["breaker_b", "gunner_b", "rick"] {
        for (at, plan) in [
            ([0.0, 7.0], Plan::Circles(6.5)),
            ([0.0, 7.0], Plan::Stands),
            ([0.0, -7.0], Plan::Stands),
            ([0.0, 24.0], Plan::Circles(22.0)),
            ([0.0, 24.0], Plan::Waits),
        ] {
            println!("{id}, from {at:?}, {plan:?}");
            for chance in 0..6 {
                println!("  {:?}", fight(id, chance, at, plan));
            }
        }
    }
}

#[test]
fn shells_find_whoever_is_heard_and_stays_outside_the_wall() {
    let all = (0..4).map(|chance| fight("rick", chance, [0.0, 18.0], Plan::Waits));
    let all: Vec<Fight> = all.collect();
    assert!(all.iter().all(|fight| fight.shells > 0), "{all:#?}");
}

/// The weather station is 42 metres above the camp, and its roof was a place to shoot him from without
/// an answer.
#[test]
fn shells_get_to_the_roof_of_the_weather_station() {
    let kit = Kit {
        weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
        magazines: vec![("core:smg9_magazine", "core:9mm"); 6],
        ..Kit::default()
    };
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("carpathia").unwrap().number());
    let level = map.unwrap().build(1).unwrap();
    let (camp, _) = level.guarded.unwrap();
    let down = Vec3::new(0.0, -1.0, 0.0);
    let roof = level.first_hit(Vec3::new(200.5, camp.y + 60.0, 165.0), down);
    let roof = roof.at + Vec3::new(0.0, 0.1, 0.0);
    let far = (roof - camp).length();
    assert!(roof.y - camp.y > 35.0 && far > 80.0, "{far} m, {roof:?}");
    let kind = Cast::new(1, &["rick".into()]).unwrap().kinds().unwrap()[0];
    let mut near = Vec::new();
    for chance in 0..4 {
        let raid = Raid::new(level.clone(), chance, &kit.rules().unwrap());
        let mut raid = raid.with_enemy_at(kind, camp, Turn::default());
        raid.put_player(0, roof);
        for step in 0..STEP_RATE * 60 {
            let (one, player) = (raid.state().enemies[0].unwrap(), raid.state().players[0]);
            if player.health.is_dead() {
                break;
            }
            let to = one.middle() - player.eye();
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            let events = raid.step(&Command {
                yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
                pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
                fire: step % 120 == 0,
                ..Command::default()
            });
            for event in events {
                if let Event::Burst { at, .. } = event {
                    near.push((at - player.position).length());
                }
            }
        }
    }
    println!("{near:.1?}");
    // Rick only hears them, so not each of them is near enough to hurt.
    let hits = near.iter().filter(|far| **far < 5.0).count();
    assert!(
        hits >= 4 && near.iter().all(|far| *far < 12.0),
        "{near:.1?}"
    );
}

#[test]
fn a_jar_of_pickles_is_found_on_rick_and_sold_by_nobody() {
    let jar = "placeholder:pickles";
    let rick = Npc::load("rick").unwrap();
    for seed in 0..100 {
        let mut found = rick.loot(seed);
        assert!(found.any(|thing| placeholders::kind(&thing.item).unwrap() == jar));
    }
    for trader in traders::all() {
        assert!(!trader.sells.contains(&jar), "{}", trader.id);
    }
}

#[test]
fn there_is_something_to_take_from_each_of_them() {
    for id in ["solenya_a", "solenya_b", "solenya_c", "solenya_d"] {
        let npc = Npc::load(id).unwrap();
        let some = (0..50).filter(|seed| npc.loot(*seed).count() > 0).count();
        assert!(some > 40, "{id}: {some} of 50 have anything");
    }
}
