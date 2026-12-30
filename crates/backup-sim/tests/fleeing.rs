//! Animals: they graze, run from whoever comes near and from shots, and are hunted.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{
    Attack, Faction, Flees, Foe, HitBox, HitBoxes, Kind, Mood, Role, Stalks, Wits,
};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::{Loadout, Posture};
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::{Hunt, Raid, Roamer, Roamers, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const HOME: Vec3 = Vec3::new(40.0, 0.5, 100.0);

fn deer() -> Kind {
    let part = |limb, low: f32, high: f32| {
        let (from, to) = (Vec3::new(-0.25, low, -0.5), Vec3::new(0.25, high, 0.5));
        HitBox::new(limb, from, to)
    };
    Kind {
        faction: None,
        body: Body {
            half_width: 0.3,
            height: 1.85,
        },
        eyes: 1.4,
        boxes: HitBoxes::new([part(Limb::Torso, 0.6, 1.2), part(Limb::LeftLeg, 0.0, 0.6)]),
        health: Health::new([20, 50, 20, 20, 20, 20], [Armour::default(); 4]),
        roams: 0.9,
        hunts: 9.0,
        turns: 1500,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: 200,
        sees: 60.0,
        sees_in_dark: false,
        hears: 0.0,
        tracks: false,
        startled: 1,
        flees: Some(Flees {
            near: 28.0,
            hears_shots: 300,
            far: 60.0,
        }),
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: 1.0,
            wind_up: 1,
            recover: 20,
            damage: 0,
            limbs: Attack::LIMBS,
            penetration: 0,
            hits: None,
            shots: 1,
            between: 0,
            noise: 0,
            is_muffled: false,
            holds: 0,
            reload: 0,
            pattern: [None; backup_sim::enemies::PATTERN],
            spray: None,
            charge: None,
            quake: None,
            stamp: None,
            current: None,
        },
    }
}

fn hunter() -> Kind {
    let kind = deer();
    Kind {
        faction: Some(Faction::Hunters),
        hunts: 3.6,
        roams: 1.5,
        turns: 730,
        sees: 130.0,
        sees_in_dark: false,
        hears: 9.0,
        flees: None,
        startled: 30,
        stalks: Some(Stalks {
            role: Role::Hunter,
            notices: 60,
            hears_shots: 600,
            leaves_after: 3,
            speed: 900,
            holds: 30,
            reloads: 150,
        }),
        attack: Attack {
            reach: 75.0,
            wind_up: 60,
            damage: 24,
            hits: Some(90),
            shots: 2,
            between: 8,
            noise: 40,
            ..kind.attack
        },
        ..kind
    }
}

/// Flat land, 80 m wide and 200 m long, with a wall north of the player to be out of sight behind.
fn land() -> Level {
    let mut level = Level::filled([160, 20, 400], Block::Air);
    level.fill([0; 3], [160, 1, 400], Block::Grass);
    level.fill([0, 1, 110], [150, 14, 111], Block::Concrete);
    level.has_sky = true;
    level.spawn = HOME;
    level
}

/// A deer so far south of the player.
fn deer_at(far: f32) -> Raid {
    Raid::new(land(), 3, &Loadout::default()).with_enemy_at(
        deer(),
        HOME + Vec3::new(0.0, 0.0, far),
        Turn::default(),
    )
}

/// How near the player gets on the way to it until it runs.
fn gets_near(posture: Posture, sprint: bool) -> f32 {
    let mut raid = deer_at(70.0);
    for _ in 0..STEP_RATE * 200 {
        let now = raid.state();
        let deer = now.enemies[0].as_ref().unwrap();
        let away = deer.position - now.players[0].position;
        if deer.mood == Mood::Hunting {
            return away.length();
        }
        let yaw = Turn::towards(away.x, away.z).unwrap();
        raid.step(&Command {
            forward: 1,
            yaw,
            posture,
            sprint,
            ..Command::default()
        });
    }
    0.0
}

#[test]
fn whoever_goes_low_gets_nearer_than_whoever_runs() {
    let low = gets_near(Posture::Crouching, false);
    let upright = gets_near(Posture::Standing, false);
    let runs = gets_near(Posture::Standing, true);
    assert!(low < upright * 0.8, "{low} {upright}");
    assert!(upright < runs * 0.9, "{upright} {runs}");
    assert!((15.0..35.0).contains(&upright), "{upright}");
}

#[test]
fn it_runs_away_and_then_listens_and_grazes_again() {
    let mut raid = deer_at(12.0);
    let mut moods = Vec::new();
    let mut barks = 0;
    for _ in 0..STEP_RATE * 40 {
        let events = raid.step(&Command::default());
        barks += events
            .iter()
            .filter(|event| matches!(event, Event::Enemy { did, .. } if *did == Did::Noticed))
            .count();
        let mood = raid.state().enemies[0].as_ref().unwrap().mood;
        if moods.last() != Some(&mood) {
            moods.push(mood);
        }
    }
    let deer = raid.state().enemies[0].as_ref().unwrap();
    assert!(
        (deer.position - HOME).length() > 40.0,
        "{:?}",
        deer.position
    );
    let ran = moods
        .iter()
        .position(|mood| *mood == Mood::Hunting)
        .unwrap();
    assert_eq!(moods[ran + 1..ran + 3], [Mood::Searching, Mood::Standing]);
    assert_eq!(barks, 1);
}

#[test]
fn the_whole_group_runs_together() {
    let place = |x: f32| HOME + Vec3::new(x, 0.0, 55.0);
    let who = vec![
        Roamer {
            kind: deer(),
            party: 1,
            holds: false,
        };
        4
    ];
    let mut raid = Raid::new(land(), 3, &Loadout::default()).with_roamers(Roamers::new(who, 0));
    let first = raid.in_waves() + 8;
    for i in 0..4 {
        raid.put_enemy(first + i, place(i as f32 * 4.0));
    }
    // Only the first of them has somebody beside it.
    raid.put_enemy(first, HOME + Vec3::new(0.0, 0.0, 29.0));
    for (i, x) in [(1, 0.0), (2, 4.0), (3, -4.0)] {
        raid.put_enemy(first + i, HOME + Vec3::new(x, 0.0, 47.0));
    }
    let walk = Command {
        forward: 1,
        yaw: Turn::from_degrees(180.0),
        ..Command::default()
    };
    let runs = |raid: &Raid| {
        let all = raid.state().enemies[first..first + 4].iter().flatten();
        all.filter(|one| one.mood == Mood::Hunting).count()
    };
    let begun = (0..STEP_RATE * 10).find(|_| {
        raid.step(&walk);
        runs(&raid) > 0
    });
    assert!(begun.is_some());
    for _ in 0..30 {
        raid.step(&walk);
    }
    assert_eq!(runs(&raid), 4);
}

#[test]
fn a_hunter_shoots_deer_and_leaves_them_for_the_player() {
    let mut raid = Raid::new(land(), 5, &Loadout::default())
        .with_enemy_at(deer(), Vec3::new(40.0, 0.5, 190.0), Turn::default())
        .with_enemy_at(
            hunter(),
            Vec3::new(40.0, 0.5, 145.0),
            Turn::from_degrees(180.0),
        );
    let (mut hunted, mut shot) = (false, false);
    for _ in 0..STEP_RATE * 60 {
        for event in raid.step(&Command {
            posture: Posture::Prone,
            ..Command::default()
        }) {
            shot |= matches!(event, Event::Crossfire { who: 0, by: 1, .. });
        }
        let foe = raid.state().enemies[1].as_ref().unwrap().foe();
        hunted |= foe == Foe::Enemy { who: 0, before: 0 };
    }
    assert!(hunted && shot, "{hunted} {shot}");
}

#[test]
fn an_animal_counts_for_no_wave() {
    let wave = Wave {
        hunt: Some(Hunt { kills: 1, most: 1 }),
        ..Wave::at_once(vec![Kind {
            // So weak that any wound of its own steps kills it.
            health: Health::new([1; 6], [Armour::default(); 4]),
            ..deer()
        }])
    };
    let raid = Raid::new(land(), 1, &Loadout::default()).with_waves(vec![wave]);
    let mut raid = raid
        .with_hurt_enemies(Limb::LeftLeg, 0)
        .with_hurt_enemies(Limb::RightLeg, 0);
    for _ in 0..STEP_RATE * 30 {
        raid.step(&Command::default());
    }
    assert_eq!(raid.state().kills_left, Some(1));
}
