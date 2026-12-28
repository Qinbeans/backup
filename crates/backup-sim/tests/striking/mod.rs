//! Striking an enemy with the gun: where that reaches, and what it does to them.

use backup_sim::enemies::{Kind, Mood};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::Block;
use backup_sim::player::Posture;
use backup_sim::protocol::{Command, Did, Event, Harm, Why};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

use super::{bandit, hall, loadout, look_at};

/// One who never strikes back, and is turned away.
fn away(mut kind: Kind, metres: f32) -> Raid {
    kind.attack.damage = 0;
    let at = Vec3::new(5.0, 0.0, 12.0 - metres);
    Raid::new(hall(), 1, &loadout(40)).with_enemy_at(kind, at, Turn::default())
}

/// Strike once at this height, and wait until that is over.
fn strike(raid: &mut Raid, height: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for step in 0..100 {
        let command = Command {
            strike: step == 5,
            ..look_at(raid, height)
        };
        events.extend(raid.step(&command));
    }
    events
}

fn wounds(events: &[Event]) -> Vec<(Limb, u16, u16)> {
    let wound = |event: &Event| match event {
        Event::Wounded { wound, how, .. } => {
            assert_eq!(*how, Harm::Blow);
            Some((wound.limb, wound.damage, wound.stopped))
        }
        _ => None,
    };
    events.iter().filter_map(wound).collect()
}

fn plain() -> Kind {
    Kind {
        health: Health::new([35, 90, 40, 40, 40, 40], [Armour::default(); 4]),
        ..bandit()
    }
}

#[test]
fn it_reaches_an_arm_and_a_gun_far() {
    for (metres, hits) in [(0.7, 1), (1.3, 1), (1.6, 0), (3.0, 0)] {
        let mut raid = away(plain(), metres);
        let events = strike(&mut raid, 1.2);
        assert_eq!(wounds(&events).len(), hits, "{metres} m");
        assert!(events.contains(&Event::Swung));
    }
    // Looked past by a little it still lands, and further aside it does not.
    for (degrees, hits) in [(10.0, 1), (45.0, 0)] {
        let mut raid = away(plain(), 0.9);
        let mut events = Vec::new();
        for step in 0..60 {
            let ahead = look_at(&raid, 1.2);
            events.extend(raid.step(&Command {
                strike: step == 5,
                yaw: Turn(ahead.yaw.0.wrapping_add(Turn::from_degrees(degrees).0)),
                ..ahead
            }));
        }
        assert_eq!(wounds(&events).len(), hits, "{degrees} degrees");
    }
}

#[test]
fn a_wall_is_in_the_way() {
    let mut level = hall();
    let at = Vec3::new(5.0, 0.0, 11.0);
    // Half a metre thick, from 0.25 m ahead on.
    level.fill([0, 0, 22], [20, 6, 23], Block::Concrete);
    level.spawn = Vec3::new(5.0, 0.0, 12.0);
    let mut raid = Raid::new(level, 1, &loadout(40)).with_enemy_at(plain(), at, Turn::default());
    let events = strike(&mut raid, 1.4);
    assert_eq!(wounds(&events), []);
    let knocks = |e: &&Event| matches!(e, Event::Knocked { .. });
    assert_eq!(events.iter().filter(knocks).count(), 1);
    // Into the air it is neither.
    let mut raid = away(plain(), 6.0);
    let events = strike(&mut raid, 1.4);
    assert!(wounds(&events).is_empty() && !events.iter().any(|e| knocks(&e)));
}

/// Three or four for whoever wears nothing there, and more through a plate.
#[test]
fn it_takes_a_few_to_kill_one() {
    let count = |mut kind: Kind, height| {
        // It looks at the player, and does not hurt them.
        kind.attack.damage = 0;
        let at = Vec3::new(5.0, 0.0, 11.2);
        let raid = Raid::new(hall(), 1, &loadout(40));
        let mut raid = raid.with_enemy_at(kind, at, Turn::from_degrees(180.0));
        for n in 1..20 {
            let events = strike(&mut raid, height);
            assert_eq!(wounds(&events).len(), 1, "{n}: {events:?}");
            let who = raid.snapshot().enemies[0].unwrap();
            let died = |e: &Event| matches!(e, Event::Enemy { did: Did::Died, .. });
            assert_eq!(who.is_dead(), events.iter().any(died));
            if who.is_dead() {
                return n;
            }
        }
        panic!("it never dies");
    };
    let plate = Armour {
        holds: 200,
        rating: 40,
    };
    let plated = Kind {
        health: plain().health.with_plates([plate; 2]),
        ..plain()
    };
    let counts = [
        (plain(), 1.2),
        (plated, 1.2),
        (plain(), 1.65),
        (bandit(), 1.65),
    ];
    assert_eq!(
        counts.map(|(kind, height)| count(kind, height)),
        [4, 6, 2, 3]
    );
}

#[test]
fn whoever_is_hit_staggers_but_not_again_at_once_and_a_boss_does_not() {
    let boss = Kind {
        staggers: 240,
        flinches: 70,
        health: Health::new([260, 620, 180, 180, 230, 230], [Armour::default(); 4]),
        ..bandit()
    };
    for (kind, staggers) in [(plain(), true), (boss, false)] {
        let mut raid = away(kind, 0.9);
        let mut stands = 0;
        let mut landed = false;
        for step in 0..60 {
            let command = Command {
                strike: step == 5,
                ..look_at(&raid, 1.2)
            };
            landed |= !wounds(&raid.step(&command)).is_empty();
            let mood = raid.snapshot().enemies[0].unwrap().mood;
            stands += u32::from(landed && mood == Mood::Recovering);
        }
        assert!(landed);
        assert_eq!(stands > 10, staggers, "{stands}");
    }
}

#[test]
fn it_takes_breath_and_whoever_lies_down_cannot() {
    let mut raid = away(plain(), 6.0);
    let mut lasts = Vec::new();
    let mut begun = None;
    for step in 0..900u32 {
        let command = Command {
            strike: step % 2 == 0,
            ..Command::default()
        };
        if raid.step(&command).contains(&Event::Swung) {
            lasts.extend(begun.map(|begun| step - begun));
            begun = Some(step);
        }
    }
    let (first, last) = (lasts[0], *lasts.last().unwrap());
    assert!(last > first * 4 / 3, "{lasts:?}");
    assert!(raid.snapshot().players[0].running.breath() < 0.2);

    let mut events = Vec::new();
    for step in 0..200 {
        events.extend(raid.step(&Command {
            posture: Posture::Prone,
            strike: step == 150,
            ..Command::default()
        }));
    }
    let why = Why::Lying;
    assert!(events.contains(&Event::Refused { why }));
}

#[test]
fn it_is_heard_nearby_and_not_as_far_as_a_shot() {
    let notices = |metres, strike, fire| {
        let mut raid = away(plain(), metres);
        let mut events = Vec::new();
        for step in 0..60 {
            events.extend(raid.step(&Command {
                strike: strike && step == 5,
                fire: fire && step == 5,
                yaw: Turn::from_degrees(180.0),
                ..Command::default()
            }));
        }
        let noticed = |e: &Event| {
            matches!(
                e,
                Event::Enemy {
                    did: Did::Noticed,
                    ..
                }
            )
        };
        events.iter().any(noticed)
    };
    assert!(notices(1.8, true, false));
    assert!(!notices(5.0, true, false) && notices(5.0, false, true));
}
