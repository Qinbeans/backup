//! Enemies of different factions: whom they go for, what becomes of the player meanwhile, and how long
//! those who lost lie there.

use backup_sim::enemies::{Attack, Faction, Foe, HitBox, HitBoxes, Kind, Role, Stalks, Wits};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::Loadout;
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::{Hunt, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const SOUTH: f32 = 180.0;

/// Somebody with a gun who is not hard to kill.
fn fighter(faction: Option<Faction>) -> Kind {
    let part = |limb, low: f32, high: f32| {
        let (from, to) = (Vec3::new(-0.2, low, -0.2), Vec3::new(0.2, high, 0.2));
        HitBox::new(limb, from, to)
    };
    Kind {
        faction,
        body: Body {
            half_width: 0.3,
            height: 1.8,
        },
        eyes: 1.6,
        boxes: HitBoxes::new([
            part(Limb::Head, 1.5, 1.8),
            part(Limb::Torso, 0.8, 1.5),
            part(Limb::LeftLeg, 0.0, 0.8),
        ]),
        health: Health::new([35, 80, 30, 30, 35, 35], [Armour::default(); 4]),
        roams: 0.9,
        hunts: 2.4,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees: 20.0,
        sees_in_dark: false,
        hears: 6.0,
        tracks: false,
        startled: 20,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: 12.0,
            wind_up: 30,
            recover: 45,
            damage: 20,
            limbs: Attack::LIMBS,
            penetration: 0,
            hits: Some(60),
            shots: 2,
            between: 8,
            noise: 36,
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

fn bandit() -> Kind {
    fighter(Some(Faction::Bandits))
}

fn raider() -> Kind {
    fighter(Some(Faction::Raiders))
}

fn hunter() -> Kind {
    let gunner = fighter(Some(Faction::Hunters));
    Kind {
        sees: 130.0,
        flees: None,
        stalks: Some(Stalks {
            role: Role::Hunter,
            notices: 120,
            hears_shots: 600,
            leaves_after: 3,
            speed: 900,
            holds: 30,
            reloads: 150,
        }),
        attack: Attack {
            reach: 75.0,
            ..gunner.attack
        },
        ..gunner
    }
}

/// One of those who hold a place.
fn guard() -> Kind {
    let hunter = hunter();
    let role = Role::Guard { keeps: 40 };
    Kind {
        faction: Some(Faction::Solenya),
        stalks: hunter.stalks.map(|stalks| Stalks { role, ..stalks }),
        ..hunter
    }
}

/// A long field with the player in a corner at the far end of it, out of sight of whoever is at the
/// other. There is a way past the wall, as nobody goes where the player cannot get to.
fn field() -> Level {
    let mut level = Level::filled([80, 8, 300], Block::Air);
    level.fill([0; 3], [80, 1, 300], Block::Grass);
    level.fill([0, 1, 200], [74, 8, 201], Block::Concrete);
    level.spawn = Vec3::new(2.0, 0.5, 140.0);
    level
}

fn at(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.5, z)
}

/// Two who stand face to face, so far apart.
fn face_to_face(one: Kind, other: Kind, far: f32) -> Raid {
    Raid::new(field(), 1, &Loadout::default())
        .with_enemy_at(one, at(20.0, 20.0), Turn::from_degrees(SOUTH))
        .with_enemy_at(other, at(20.0, 20.0 + far), Turn::default())
}

fn watch(raid: &mut Raid, steps: u32) -> Vec<Event> {
    let command = Command::default();
    (0..steps).flat_map(|_| raid.step(&command)).collect()
}

fn hits(events: &[Event]) -> usize {
    let is_hit = |event: &&Event| matches!(event, Event::Crossfire { .. });
    events.iter().filter(is_hit).count()
}

fn dead(raid: &Raid) -> usize {
    let all = raid.state().enemies.iter().flatten();
    all.filter(|one| one.is_dead()).count()
}

#[test]
fn whoever_is_of_another_faction_is_fought_until_somebody_is_dead() {
    let mut raid = face_to_face(bandit(), raider(), 10.0);
    let events = watch(&mut raid, 60 * 30);
    assert!(hits(&events) > 3, "{} hits", hits(&events));
    assert_eq!(dead(&raid), 1);
    let mut alive = raid.state().enemies.iter().flatten();
    let winner = alive.find(|one| !one.is_dead()).unwrap();
    assert_eq!(winner.foe(), Foe::Player(0), "he has nobody else left");
}

#[test]
fn nobody_goes_for_their_own_or_for_whoever_belongs_to_none() {
    for (one, other) in [(bandit(), bandit()), (raider(), fighter(None))] {
        let mut raid = face_to_face(one, other, 10.0);
        let events = watch(&mut raid, 60 * 20);
        assert_eq!((hits(&events), dead(&raid)), (0, 0));
    }
}

#[test]
fn a_fight_gives_the_player_no_experience_and_no_wave() {
    // Only `Wounded` counts for either.
    let mut raid = face_to_face(bandit(), raider(), 8.0);
    let events = watch(&mut raid, 60 * 30);
    let is_the_players = |event: &Event| matches!(event, Event::Wounded { .. });
    assert_eq!(dead(&raid), 1);
    assert!(!events.iter().any(is_the_players), "{events:?}");
    let died = |event: &&Event| {
        let Event::Enemy { did, .. } = event else {
            return false;
        };
        *did == Did::Died
    };
    assert_eq!(events.iter().filter(died).count(), 1);
}

#[test]
fn a_hunter_goes_for_a_raider_far_away() {
    let mut raid = face_to_face(hunter(), raider(), 60.0);
    let mut first = None;
    for step in 0..60 * 60 {
        if hits(&raid.step(&Command::default())) > 0 {
            first = Some(step);
            break;
        }
    }
    let first = first.expect("he hits him within a minute");
    assert!(first > 60, "he has to be sure first, and aim: {first}");
}

#[test]
fn guards_fight_every_other_faction_and_not_their_own() {
    for other in [bandit(), raider(), hunter()] {
        let mut raid = face_to_face(guard(), other, 20.0);
        let events = watch(&mut raid, 60 * 60);
        assert!(hits(&events) > 0, "{:?}", other.faction);
        assert_eq!(dead(&raid), 1, "{:?}", other.faction);
    }
    let mut raid = face_to_face(guard(), guard(), 10.0);
    let events = watch(&mut raid, 60 * 20);
    assert_eq!((hits(&events), dead(&raid)), (0, 0));
}

/// Two who fight for long, with the player so far beside them.
fn beside_a_fight(aside: f32, seed: u64) -> Raid {
    let mut level = Level::filled([80, 8, 120], Block::Air);
    level.fill([0; 3], [80, 1, 120], Block::Grass);
    level.spawn = at(20.0 + aside, 25.0);
    let tough = |kind: Kind| Kind {
        health: Health::new([5000; 6], [Armour::default(); 4]),
        sees: 25.0,
        ..kind
    };
    let raid = Raid::new(level, seed, &Loadout::default());
    let south = Turn::from_degrees(SOUTH);
    raid.with_enemy_at(tough(bandit()), at(20.0, 20.0), south)
        .with_enemy_at(tough(raider()), at(20.0, 28.0), Turn::default())
}

/// How long it takes until one of them turns on the player.
fn noticed_after(mut raid: Raid) -> Option<u32> {
    // First they have to find each other. The player may be the first whom they see.
    let is_fight = |raid: &Raid| {
        let mut all = raid.state().enemies.iter().flatten();
        all.all(|one| one.foe() != Foe::Player(0))
    };
    let begun = (0..600).find(|_| {
        watch(&mut raid, 1);
        is_fight(&raid)
    });
    begun?;
    (0..60 * 90).find(|_| {
        watch(&mut raid, 1);
        !is_fight(&raid)
    })
}

#[test]
fn whoever_fights_notices_the_player_later_but_not_never() {
    let after: Vec<u32> = (0..12)
        .filter_map(|seed| noticed_after(beside_a_fight(9.0, seed)))
        .collect();
    assert!(after.len() >= 8, "{after:?}");
    let average = after.iter().sum::<u32>() / after.len() as u32;
    let seconds = average / 60;
    assert!((3..=25).contains(&seconds), "{seconds} s: {after:?}");
}

#[test]
fn a_wave_on_the_moor_is_not_over_because_others_did_the_killing() {
    let wave = Wave {
        hunt: Some(Hunt { kills: 1, most: 2 }),
        ..Wave::at_once(vec![bandit(), raider()])
    };
    let mut raid = Raid::new(field(), 1, &Loadout::default()).with_waves(vec![wave]);
    raid.put_enemy(0, at(20.0, 20.0));
    watch(&mut raid, 60 * 20);
    assert_eq!(raid.state().kills_left, Some(1));
}

#[test]
fn a_fight_is_the_same_every_time() {
    let run = || {
        let mut raid = face_to_face(hunter(), raider(), 40.0);
        watch(&mut raid, 60 * 20);
        raid.state().checksum()
    };
    assert_eq!(run(), run());
}

/// A bandit and a raider who fight until one of them is dead, in a raid with waves. Returns who that is.
fn after_a_fight() -> (Raid, usize) {
    let fight = face_to_face(bandit(), raider(), 8.0);
    let mut raid = fight.with_waves(vec![Wave::at_once(Vec::new())]);
    for _ in 0..60 * 60 {
        raid.step(&Command::default());
        let enemies = &raid.state().enemies;
        let dead = (0..2).find(|i| enemies[*i].is_some_and(|one| one.is_dead()));
        if let Some(who) = dead {
            return (raid, who);
        }
    }
    panic!("nobody dies");
}

/// The seconds after which a body is gone, if it is within ten minutes, with the player at this place.
fn gone_after(player: Vec3, is_searched: bool) -> Option<u32> {
    let (mut raid, who) = after_a_fight();
    if is_searched {
        raid.searched(who as u8);
    }
    raid.put_player(0, player);
    let place = raid.state().enemies[who].unwrap().position;
    for step in 0..60 * 600u32 {
        // Whoever has won is somewhere else.
        raid.put_enemy(1 - who, at(38.0, 2.0));
        raid.step(&Command::default());
        match &raid.state().enemies[who] {
            Some(body) => assert_eq!(body.position, place),
            None => return Some(step / 60),
        }
    }
    None
}

#[test]
fn a_body_is_gone_after_a_while_once_everybody_is_far_away() {
    let behind_the_wall = at(2.0, 140.0);
    let searched = gone_after(behind_the_wall, true).unwrap();
    assert!((115..=125).contains(&searched), "{searched} s");
    let untouched = gone_after(behind_the_wall, false).unwrap();
    assert!((295..=305).contains(&untouched), "{untouched} s");
    // Beside it, and where somebody would see it vanish, it stays.
    assert_eq!(gone_after(at(12.0, 26.0), true), None);
    assert_eq!(gone_after(at(20.0, 70.0), true), None);
}

#[test]
fn whoever_comes_back_to_a_body_in_time_still_finds_it() {
    let (mut raid, who) = after_a_fight();
    let place = raid.state().enemies[who].unwrap().position;
    let mut wait = |at_: Vec3, seconds: u32| {
        raid.put_player(0, at_);
        for _ in 0..60 * seconds {
            raid.put_enemy(1 - who, at(38.0, 2.0));
            raid.step(&Command::default());
        }
        raid.state().enemies[who].is_some()
    };
    let away = at(2.0, 140.0);
    assert!(wait(away, 290));
    assert!(wait(place + Vec3::new(3.0, 0.0, 0.0), 3));
    assert!(wait(away, 290), "the time begins anew");
    assert!(!wait(away, 20));
}
