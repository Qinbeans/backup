//! Whoever hunts the player over open land: when they notice somebody, how they shoot from afar,
//! and how they follow a trail and lose it.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, HitBox, HitBoxes, Kind, Mood, Role, Stalks, Wits};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::{Loading, Loadout, Magazine, Mode, Posture, Recoil, Round, Weapon};
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::{Raid, Roamer, Roamers};
use backup_sim::time::Time;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// The player stands at the south end of the land, and looks along it.
const HOME: Vec3 = Vec3::new(60.0, 0.5, 235.0);
/// A height that is 200 m from there.
const HILL: Vec3 = Vec3::new(60.0, 0.5, 35.0);

fn kind(role: Role) -> Kind {
    let part = |limb, [left, right]: [f32; 2], low: f32, high: f32| {
        HitBox::new(
            limb,
            Vec3::new(left, low, -0.2),
            Vec3::new(right, high, 0.2),
        )
    };
    let (sees, reach) = match role {
        Role::Sniper => (360.0, 360.0),
        _ => (130.0, 75.0),
    };
    Kind {
        faction: None,
        body: Body {
            half_width: 0.3,
            height: 1.8,
        },
        eyes: 1.6,
        boxes: HitBoxes::new([
            part(Limb::Head, [-0.2, 0.2], 1.5, 1.8),
            part(Limb::Torso, [-0.2, 0.2], 0.8, 1.5),
            part(Limb::LeftLeg, [-0.2, 0.0], 0.0, 0.8),
            part(Limb::RightLeg, [0.0, 0.2], 0.0, 0.8),
        ]),
        health: Health::new([35, 80, 30, 30, 35, 35], [Armour::default(); 4]),
        roams: 1.5,
        hunts: 3.6,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees,
        sees_in_dark: false,
        hears: 9.0,
        tracks: false,
        startled: 40,
        flees: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        stalks: Some(Stalks {
            role,
            notices: 120,
            hears_shots: 600,
            leaves_after: 3,
            speed: 900,
            holds: 30,
            reloads: 150,
        }),
        attack: Attack {
            reach,
            wind_up: 150,
            recover: 90,
            damage: 5,
            limbs: Attack::LIMBS,
            penetration: 0,
            hits: Some(90),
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

/// Flat land, 120 m wide and 250 m long, with nothing on it.
fn land() -> Level {
    let mut level = Level::filled([240, 30, 500], Block::Air);
    level.fill([0; 3], [240, 1, 500], Block::Grass);
    level.has_sky = true;
    level.spawn = HOME;
    // Whoever watches looks to places like these.
    level.arrivals.places = vec![HOME];
    level.lookouts = vec![
        HILL,
        Vec3::new(20.0, 0.5, 40.0),
        Vec3::new(100.0, 0.5, 40.0),
    ];
    level
}

/// Somebody who looks south from the hill.
fn watched(seed: u64) -> Raid {
    let raid = Raid::new(land(), seed, &Loadout::default());
    raid.with_enemy_at(kind(Role::Sniper), HILL, Turn::default())
}

fn posture(posture: Posture) -> Command {
    Command {
        posture,
        ..Command::default()
    }
}

/// The steps in which somebody did this.
fn when(raid: &mut Raid, command: &Command, steps: u32, is: fn(&Event) -> bool) -> Vec<u32> {
    let found = (0..steps).filter(|_| raid.step(command).iter().any(is));
    found.collect()
}

fn fired(event: &Event) -> bool {
    matches!(event, Event::Enemy { did, .. } if *did == Did::Fired)
}

fn noticed(event: &Event) -> bool {
    matches!(event, Event::Enemy { did, .. } if *did == Did::Noticed)
}

#[test]
fn whoever_lies_still_is_noticed_much_later_than_who_runs() {
    let long = STEP_RATE * 90;
    let after = |command: Command| {
        let first = when(&mut watched(3), &command, long, noticed);
        first.first().copied().unwrap_or(long)
    };
    let runs = after(Command {
        forward: 1,
        sprint: true,
        ..Command::default()
    });
    let stands = after(posture(Posture::Standing));
    let crouches = after(posture(Posture::Crouching));
    let lies = after(posture(Posture::Prone));
    assert!(runs > STEP_RATE / 2, "not at once: {runs}");
    assert!(runs * 3 < stands * 2, "{runs} and {stands}");
    assert!(stands * 5 < crouches * 4, "{stands} and {crouches}");
    assert!(crouches * 3 < lies * 2, "{crouches} and {lies}");
}

#[test]
fn a_shot_from_afar_is_announced_and_takes_its_time() {
    let mut raid = watched(3);
    let (mut warned, mut shot, mut hurt) = (None, Vec::new(), Vec::new());
    for step in 0..STEP_RATE * 60 {
        for event in raid.step(&Command::default()) {
            match event {
                Event::Enemy {
                    did: Did::WoundUp, ..
                } => warned = Some(step),
                event if fired(&event) => {
                    let warned = warned.take().expect("without a warning");
                    assert!(step - warned > STEP_RATE / 2, "{warned} to {step}");
                    shot.push(step);
                }
                Event::Hurt { .. } => hurt.push(step),
                _ => {}
            }
        }
    }
    assert!(shot.len() >= 3, "{shot:?}");
    // 200 m at 900 m/s.
    let flies = 13..=15;
    for hurt in &hurt {
        let last = shot.iter().rev().find(|shot| *shot < hurt).unwrap();
        assert!(flies.contains(&(hurt - last)), "{last} to {hurt}");
    }
    assert!(!hurt.is_empty());
}

#[test]
fn the_first_shots_miss_more_often_and_then_the_sniper_is_somewhere_else() {
    let mut hits = [0; 3];
    for seed in 0..40 {
        let mut raid = watched(seed);
        let (mut shots, mut hit) = (0, [false; 3]);
        for _ in 0..STEP_RATE * 40 {
            for event in raid.step(&Command::default()) {
                if fired(&event) {
                    shots += 1;
                }
                if let (Event::Hurt { .. }, 1..=3) = (event, shots) {
                    hit[shots - 1] = true;
                }
            }
        }
        for (all, one) in hits.iter_mut().zip(hit) {
            *all += u32::from(one);
        }
        let at = raid.snapshot().enemies[0].unwrap().position;
        assert!((at - HILL).length() > 20.0, "{seed}: still at {at:?}");
    }
    assert!(hits[0] * 3 < hits[2] * 2, "{hits:?}");
    assert!(hits[0] > 0 && hits[2] < 40, "{hits:?}");
}

/// With somebody who follows footprints. They are put next to where the player begins.
fn followed(from: Vec3) -> Raid {
    let mut level = land();
    // Nobody sees through the middle of it.
    level.fill([0, 1, 300], [150, 12, 302], Block::Rock);
    level.arrivals.places = vec![HILL];
    let raid = Raid::new(level, 5, &Loadout::default());
    let who = vec![Roamer {
        kind: kind(Role::Hunter),
        party: 0,
        holds: false,
    }];
    let mut raid = raid.with_roamers(Roamers::new(who, 0));
    raid.put_enemy(hunter(&raid), from);
    raid
}

fn hunter(raid: &Raid) -> usize {
    let all = &raid.state().enemies;
    all.iter().position(Option::is_some).unwrap()
}

/// The player goes round the wall and stands behind it.
fn go_round(raid: &mut Raid, sprint: bool) {
    let corner = Vec3::new(85.0, 0.5, 148.0);
    for to in [corner, Vec3::new(50.0, 0.5, 130.0)] {
        for _ in 0..STEP_RATE * 200 {
            let way = to - raid.state().players[0].position;
            if Vec3::new(way.x, 0.0, way.z).length() < 1.0 {
                break;
            }
            let command = Command {
                forward: 1,
                sprint,
                yaw: Turn::towards(way.x, way.z).unwrap_or_default(),
                ..Command::default()
            };
            raid.step(&command);
        }
    }
}

#[test]
fn a_hunter_follows_footprints_to_whoever_made_them() {
    let mut raid = followed(HILL);
    go_round(&mut raid, true);
    // Now they come to where the player was, behind the wall.
    let who = hunter(&raid);
    raid.put_enemy(who, HOME + Vec3::new(3.0, 0.0, -20.0));
    let away = |raid: &Raid| {
        let now = raid.state();
        (now.enemies[who].unwrap().position - now.players[0].position).length()
    };
    let from = away(&raid);
    let found = when(&mut raid, &Command::default(), STEP_RATE * 60, noticed);
    assert!(!found.is_empty(), "they are {} m away", away(&raid));
    assert!(away(&raid) < from, "{from}");
}

#[test]
fn a_hunter_gives_up_where_no_trail_is() {
    let mut raid = followed(HILL);
    let who = hunter(&raid);
    // They heard something once, and nobody is there.
    let shot = Command {
        fire: true,
        ..Command::default()
    };
    raid.step(&shot);
    let mut moods = Vec::new();
    for _ in 0..STEP_RATE * 120 {
        raid.step(&posture(Posture::Prone));
        let mood = raid.state().enemies[who].unwrap().mood;
        if moods.last() != Some(&mood) {
            moods.push(mood);
        }
    }
    assert!(!moods.contains(&Mood::WindingUp), "{moods:?}");
    assert!(moods.contains(&Mood::Roaming), "{moods:?}");
}

/// One with a torch on it.
fn torch() -> Weapon {
    let round = Round {
        kind: 0,
        pellets: 1,
        pattern: [0; 2],
        damage: 40,
        penetration: 20,
        kick: 100,
        speed: 360,
        noise: 36,
        muffled: false,
        slows: 0,
        traces: [0; 2],
        bursts: None,
    };
    Weapon {
        aim_steps: 10,
        draw: 1,
        stow: 1,
        magazine: Magazine {
            kind: 0,
            holds: 30,
            change: 100,
            raise: 100,
            rounds: 30,
            round: 0,
            mixed: Default::default(),
            id: None,
        },
        loading: Loading::Magazines {
            out: 30,
            back_in: 42,
            slide_forward: 18,
        },
        selector: [Some(Mode::Semi), None, None, None],
        between_shots: 4,
        recoil: Recoil {
            up: 0,
            side: 0,
            recover: 1,
        },
        spread: [0, 0],
        rounds: [Some(round), None, None, None, None, None, None, None],
        check: 60,
        settings: 1,
        ranges: 1,
        finds: 0,
        seen: 150,
        grip: 0,
        barrel: 0,
        is_whole: true,
        fold: None,
        again: None,
        canted: None,
        magnifier: None,
        swing: None,
        grams: 900,
    }
}

/// The first step in which somebody on the hill notices a player who carries this and does that, `away`
/// metres before them.
fn notices(level: Level, time: Time, away: f32, light: bool) -> Option<u32> {
    one_notices(kind(Role::Sniper), level, time, away, light)
}

fn one_notices(who: Kind, level: Level, time: Time, away: f32, light: bool) -> Option<u32> {
    let loadout = Loadout {
        weapons: [Some(torch()), None],
        ..Loadout::default()
    };
    let raid = Raid::new(level, 3, &loadout).with_time(time);
    let mut raid = raid.with_enemy_at(who, HILL, Turn::default());
    raid.put_player(0, HILL + Vec3::new(0.0, 0.0, away));
    let command = Command {
        light,
        ..Command::default()
    };
    let first = when(&mut raid, &command, STEP_RATE * 20, noticed);
    first.first().copied()
}

#[test]
fn the_dark_hides_whoever_has_no_light_and_is_not_near() {
    let night = Time::of_clock(0, 0);
    assert!(notices(land(), Time::NOON, 200.0, false).is_some());
    assert_eq!(notices(land(), night, 200.0, false), None);
    assert!(notices(land(), night, 100.0, false).is_some());
    // A torch is seen as far as ever.
    let torch = notices(land(), Time::NOON, 200.0, true);
    assert_eq!(notices(land(), night, 200.0, true), torch);
}

#[test]
fn nobody_hides_in_the_dark_from_night_vision() {
    let mut who = kind(Role::Sniper);
    who.sees_in_dark = true;
    let [night, noon] =
        [Time::of_clock(0, 0), Time::NOON].map(|time| one_notices(who, land(), time, 200.0, false));
    assert!(night.is_some());
    assert_eq!(night, noon);
}

#[test]
fn whoever_stands_below_a_lamp_is_seen_at_night() {
    let night = Time::of_clock(23, 0);
    let mut lit = land();
    // Three metres above them, and a bit to the side.
    lit.fill([122, 7, 470], [123, 8, 471], Block::SodiumLamp);
    assert!(notices(lit.clone(), night, 200.0, false).is_some());
    // It shines on nobody behind a wall.
    lit.fill([116, 5, 466], [126, 6, 476], Block::Rock);
    assert_eq!(notices(lit, night, 200.0, false), None);
}

#[test]
fn it_gets_dark_while_a_raid_goes_on() {
    let raid = Raid::new(land(), 3, &Loadout::default());
    let mut raid = raid.with_time(Time::of_clock(19, 30));
    // Twenty minutes.
    (0..STEP_RATE * 60 * 20).for_each(|_| drop(raid.step(&Command::default())));
    assert_eq!(raid.time().clock(), (21, 47));
    assert_eq!(raid.time().dark(), 1.0);
}

/// A recording of a hunt is only good while this stays as it is. Another number here needs
/// another version of the game.
#[test]
fn a_hunt_is_the_same_everywhere() {
    let mut level = land();
    // Something to begin behind.
    level.fill([0, 1, 100], [240, 9, 102], Block::Rock);
    level.fill([100, 1, 100], [130, 9, 102], Block::Air);
    level.arrivals.places = (0..12)
        .map(|i| Vec3::new(10.0 + (i % 4) as f32 * 30.0, 0.5, 20.0 + i as f32 * 18.0))
        .collect();
    let who = [Role::Sniper, Role::Hunter, Role::Hunter];
    let who = who.map(|role| Roamer {
        kind: kind(role),
        party: u8::from(role == Role::Hunter),
        holds: false,
    });
    let raid = Raid::new(level, 11, &Loadout::default());
    let mut raid = raid.with_roamers(Roamers::new(who.to_vec(), 600));
    for step in 0..STEP_RATE * 180 {
        let turns = Turn((step / 400 * 9_000) as u16);
        raid.step(&Command {
            forward: i8::from(step % 900 < 200),
            sprint: step % 1500 < 300,
            yaw: turns,
            ..Command::default()
        });
    }
    let now = raid.snapshot();
    assert!(
        now.players[0].health.left != Health::PERSON,
        "nobody was hit"
    );
    assert_eq!(
        now.checksum(),
        0xfd39_d1a5_eb68_2a79,
        "{:#018x}",
        now.checksum()
    );
}
