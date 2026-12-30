//! A mountain has edges and clouds: what falling does to people, that enemies stop before it, and that
//! nobody sees far within clouds.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, HitBox, HitBoxes, Kind, Mood, Wits};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Clouds, Level};
use backup_sim::player::Loadout;
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// Somebody who stands there. With `hits` they shoot, or else they walk up and hit.
fn enemy(hits: Option<u8>) -> Kind {
    let part = |limb, x: [f32; 2], y: [f32; 2]| {
        let low = Vec3::new(x[0], y[0], -0.12);
        HitBox::new(limb, low, Vec3::new(x[1], y[1], 0.12))
    };
    let wide = [-0.25, 0.25];
    Kind {
        sees_in_dark: false,
        faction: None,
        body: Body {
            half_width: 0.3,
            height: 1.8,
        },
        eyes: 1.6,
        boxes: HitBoxes::new([
            part(Limb::LeftLeg, [-0.25, 0.0], [0.0, 0.85]),
            part(Limb::RightLeg, [0.0, 0.25], [0.0, 0.85]),
            part(Limb::LeftArm, [-0.35, -0.25], [0.8, 1.5]),
            part(Limb::RightArm, [0.25, 0.35], [0.8, 1.5]),
            part(Limb::Torso, wide, [0.85, 1.5]),
            part(Limb::Head, wide, [1.5, 1.8]),
        ]),
        health: Health::new([35, 80, 30, 30, 35, 35], [Armour::default(); 4]),
        roams: 0.9,
        hunts: 2.4,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees: 40.0,
        hears: 6.0,
        tracks: false,
        startled: 30,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: if hits.is_some() { 20.0 } else { 1.4 },
            wind_up: 20,
            recover: 20,
            damage: 0,
            penetration: 0,
            hits,
            shots: 1,
            between: 0,
            noise: 0,
            is_muffled: false,
            limbs: Attack::LIMBS,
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

/// Up here one stands so many blocks above the rest, which begins at 10 m along z.
fn ledge(high: i32) -> Level {
    let mut level = Level::filled([40, 60, 40], Block::Air);
    level.has_sky = true;
    level.fill([0, 0, 20], [40, high, 40], Block::Rock);
    level.spawn = Vec3::new(10.25, high as f32 * 0.5, 11.0);
    level
}

/// What is left of whoever walks over that edge, and how often that hurt.
fn falls(high: i32) -> (Health, usize) {
    let mut raid = Raid::new(ledge(high), 1, &Loadout::default());
    let walks = Command {
        forward: 1,
        ..Command::default()
    };
    let mut hurt = 0;
    for step in 0..STEP_RATE * 4 {
        let command = if step < 60 { walks } else { Command::default() };
        let told = raid.step(&command);
        hurt += told
            .iter()
            .filter(|event| matches!(event, Event::Fell { .. }))
            .count();
    }
    let player = raid.snapshot().players[0];
    assert!(player.position.y < 0.1, "still up there: {player:?}");
    (player.health, hurt)
}

#[test]
fn the_further_one_falls_the_more_it_hurts() {
    let (low, hurt) = falls(5);
    assert!(low.is_whole() && hurt == 0, "2.5 m are nothing: {low:?}");
    let (middle, hurt) = falls(10);
    assert_eq!(hurt, 2, "both legs");
    for leg in Limb::LEGS {
        assert!((15..30).contains(&middle.left(leg)), "5 m: {middle:?}");
    }
    assert_eq!(
        middle.left(Limb::Torso),
        Health::PERSON[Limb::Torso as usize]
    );
    let (far, _) = falls(18);
    assert_eq!(far.broken(Limb::LEGS), 2, "9 m: {far:?}");
    assert!(!far.is_dead(), "9 m: {far:?}");
    let (furthest, _) = falls(25);
    assert!(furthest.is_dead(), "12.5 m: {furthest:?}");
}

/// They want to get down to somebody and there is no way, and they push each other.
#[test]
fn no_enemy_goes_over_an_edge() {
    let mut level = ledge(12);
    level.spawn = Vec3::new(10.25, 0.0, 6.0);
    let mut raid = Raid::new(level, 3, &Loadout::default());
    for i in 0..5 {
        let at = Vec3::new(9.0 + i as f32 * 0.5, 6.0, 11.0);
        raid = raid.with_enemy_at(enemy(None), at, Turn(0));
    }
    let mut nearest = f32::MAX;
    for step in 0..STEP_RATE * 40 {
        let command = Command {
            // To and fro below them, so that they come along the edge.
            right: if step / 180 % 2 == 0 { 1 } else { -1 },
            ..Command::default()
        };
        raid.step(&command);
        for one in raid.snapshot().enemies.iter().flatten() {
            assert!(one.position.y > 5.9, "step {step}: {:?}", one.position);
            nearest = nearest.min(one.position.z);
        }
    }
    assert!(nearest < 11.0, "nobody came near it: {nearest}");
}

/// Two on the same even ground, high up, 11 m from each other. Whether the one notices the other.
fn is_noticed(clouds: Option<Clouds>) -> bool {
    let mut level = Level::filled([60, 100, 60], Block::Air);
    level.has_sky = true;
    level.fill([0, 0, 0], [60, 60, 60], Block::Rock);
    level.spawn = Vec3::new(15.25, 30.0, 21.0);
    level.clouds = clouds;
    let at = Vec3::new(15.25, 30.0, 10.0);
    let kind = enemy(Some(100));
    let mut raid = Raid::new(level, 3, &Loadout::default()).with_enemy_at(kind, at, Turn(1 << 15));
    (0..STEP_RATE * 2).any(|_| {
        raid.step(&Command::default());
        let one = raid.snapshot().enemies[0].expect("one");
        !matches!(one.mood, Mood::Standing | Mood::Roaming)
    })
}

#[test]
fn enemies_see_nobody_through_the_clouds() {
    let around = Vec3::new(15.0, 31.6, 15.0);
    let begins = |is_in: bool| {
        let mut all = (0..200).map(Clouds::new);
        let one = all.find(|clouds| {
            let [bottom, top] = clouds.now().ends(around);
            match is_in {
                true => bottom < 29.0 && top > 35.0,
                false => bottom > 33.5,
            }
        });
        one.expect("some raid begins like that")
    };
    assert!(is_noticed(None));
    assert!(is_noticed(Some(begins(false))), "they are above both");
    assert!(!is_noticed(Some(begins(true))), "they are around both");
}
