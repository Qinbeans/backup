//! What being badly hurt does: a weak chest heaves, broken legs limp, broken arms shake, and
//! nothing of it stays once somebody is better.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, HitBox, HitBoxes, Kind};
use backup_sim::health::{Armour, Health, Limb, Medicine};
use backup_sim::injuries::{Injuries, Sway};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::{Loading, Loadout, Magazine, Mode, Posture, Recoil, Round, Weapon};
use backup_sim::protocol::{Command, Did, Event, Pace};
use backup_sim::raid::{Raid, ahead};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// Somebody who stands there. With `hits` they shoot, or else they walk up and hit.
fn enemy(hits: Option<u8>) -> Kind {
    let part = |limb, low: f32, high: f32| {
        let low = Vec3::new(-0.25, low, -0.12);
        HitBox::new(limb, low, Vec3::new(0.25, high, 0.12))
    };
    Kind {
        body: Body {
            half_width: 0.3,
            height: 1.8,
        },
        eyes: 1.6,
        boxes: HitBoxes::new([
            part(Limb::Legs, 0.0, 0.85),
            part(Limb::Torso, 0.85, 1.5),
            part(Limb::Head, 1.5, 1.8),
        ]),
        health: Health::new([35, 80, 50, 60], [Armour::default(); 4]),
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
        stalks: None,
        attack: Attack {
            reach: if hits.is_some() { 20.0 } else { 1.4 },
            wind_up: 20,
            recover: 20,
            damage: 0,
            penetration: 0,
            hits,
            shots: 1,
            between: 0,
            limbs: Attack::LIMBS,
            spray: None,
            charge: None,
        },
    }
}

/// With a gun that has neither spread nor a kick, and never needs to be loaded.
fn loadout() -> Loadout {
    let round = Round {
        kind: 0,
        pellets: 1,
        pattern: [0; 2],
        damage: 0,
        penetration: 0,
        kick: 0,
        speed: 6000,
        noise: 0,
    };
    let magazine = Magazine {
        kind: 0,
        holds: 200,
        rounds: 200,
        round: 0,
        id: None,
    };
    let gun = Weapon {
        aim_steps: 10,
        draw: 1,
        stow: 1,
        magazine,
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
        rounds: [Some(round), None, None, None],
        seen: 100,
        grip: 0,
        barrel: 0,
        is_whole: true,
        fold: None,
        grams: 900,
        check: 60,
        settings: 1,
        ranges: 1,
    };
    Loadout {
        weapons: [Some(gun), None],
        ..Loadout::default()
    }
}

/// 60 m long, and the player at one end of it looks along it.
fn hall() -> Level {
    let mut level = Level::filled([20, 8, 120], Block::Air);
    level.spawn = Vec3::new(5.0, 0.0, 58.0);
    level
}

fn raid(hurt: &[(Limb, u16)]) -> Raid {
    let raid = Raid::new(hall(), 1, &loadout());
    hurt.iter()
        .fold(raid, |raid, (limb, left)| raid.with_hurt(*limb, *left))
}

const WALK: Command = Command {
    forward: 1,
    ..STILL
};
const STILL: Command = Command {
    forward: 0,
    right: 0,
    yaw: Turn(0),
    pitch: Turn(0),
    lean: 0,
    posture: Posture::Standing,
    sprint: false,
    jump: false,
    aiming: false,
    fire: false,
    mode: false,
    reload: false,
    look_over: false,
    count: false,
    chamber: false,
    adjust: false,
    turn: 0,
    elevate: 0,
    fold: false,
    strike: false,
    light: false,
    weapon: 0,
};
const AIM: Command = Command {
    aiming: true,
    ..STILL
};

const MEDKIT: Medicine = Medicine {
    heals: 500,
    mends: true,
    takes: 30,
};

/// Fire a shot every ten steps, and return how far each hits from the middle, up and to the
/// right in degrees, and where it should have gone.
fn shots(raid: &mut Raid, held: Command, count: usize) -> Vec<(Sway, Sway)> {
    for _ in 0..STEP_RATE {
        raid.step(&held);
    }
    let mut all = Vec::new();
    for step in 0..count * 10 {
        let fire = step % 10 == 0;
        let events = raid.step(&Command { fire, ..held });
        if !fire {
            continue;
        }
        let player = raid.snapshot().player;
        let hit = events.iter().find_map(|event| match event {
            Event::Struck { hit } => Some(hit.at - player.eye()),
            _ => None,
        });
        let to = hit.unwrap().normalized();
        let degrees = |sin: f32| Turn::towards(sin, -(1.0 - sin * sin).sqrt());
        let degrees = |sin: f32| Turn::degrees(i32::from(degrees(sin).unwrap().0 as i16));
        let (seen, gun) = (player.sways(), player.trembles());
        let wanted = Sway {
            up: seen.up + gun.up,
            right: seen.right + gun.right,
        };
        let went = Sway {
            up: degrees(to.y),
            right: degrees(to.x),
        };
        all.push((went, wanted));
    }
    all
}

/// How far off shots are on average, in degrees.
fn off(shots: &[(Sway, Sway)]) -> f32 {
    let far = |(went, _): &(Sway, Sway)| (went.up * went.up + went.right * went.right).sqrt();
    shots.iter().map(far).sum::<f32>() / shots.len() as f32
}

#[test]
fn whoever_is_only_a_little_hurt_notices_nothing() {
    let mut whole = raid(&[]);
    // One less would be weak or broken.
    let mut hurt = raid(&[(Limb::Torso, 23), (Limb::Arms, 1), (Limb::Legs, 1)]);
    for step in 0..STEP_RATE * 5 {
        let command = Command {
            fire: step % 20 == 0,
            aiming: step % 200 > 100,
            sprint: step % 90 > 60,
            ..WALK
        };
        assert_eq!(whole.step(&command), hurt.step(&command));
        let players = [&whole, &hurt].map(|raid| raid.snapshot().player);
        assert_eq!(players[0].position, players[1].position);
        for player in players {
            assert_eq!(player.injuries, Injuries::default());
            assert_eq!(player.sways(), Sway::default());
            assert_eq!(player.trembles(), Sway::default());
        }
    }
}

#[test]
fn a_weak_chest_carries_the_sights_up_and_down_and_the_shots_with_them() {
    let mut raid = raid(&[(Limb::Torso, 22)]);
    let shots = shots(&mut raid, AIM, 60);
    for (went, wanted) in &shots {
        let off = (went.up - wanted.up).abs() + (went.right - wanted.right).abs();
        assert!(off < 0.05, "{went:?} and not {wanted:?}");
    }
    let ups = shots.iter().map(|(went, _)| went.up);
    let (low, high) = ups.fold((0.0f32, 0.0f32), |(low, high), up| {
        (low.min(up), high.max(up))
    });
    assert!(low < -0.5 && high > 0.5, "{low} {high}");
    // 10 m away, that is never further than half a chest.
    assert!(shots.iter().all(|(went, _)| went.up.abs() < 0.8));
    assert_eq!(raid.snapshot().player.trembles(), Sway::default());
}

#[test]
fn broken_arms_make_every_shot_a_gamble_and_more_so_at_the_hip() {
    let broken = [(Limb::Arms, 0)];
    let aimed = shots(&mut raid(&broken), AIM, 200);
    let hip = shots(&mut raid(&broken), STILL, 200);
    for (went, wanted) in aimed.iter().chain(&hip) {
        let off = (went.up - wanted.up).abs() + (went.right - wanted.right).abs();
        assert!(off < 0.05, "{went:?} and not {wanted:?}");
    }
    let [aimed_off, hip_off] = [&aimed, &hip].map(|shots| off(shots));
    assert!((0.4..0.9).contains(&aimed_off), "{aimed_off}");
    assert!(hip_off > aimed_off * 1.4, "{hip_off}");
    // Lying down helps.
    let posture = Posture::Prone;
    let mut lies = raid(&broken);
    for _ in 0..STEP_RATE * 2 {
        lies.step(&Command { posture, ..AIM });
    }
    let prone = off(&shots(&mut lies, Command { posture, ..AIM }, 200));
    assert!((prone / aimed_off - 0.6).abs() < 0.05, "{prone}");
    // A chest is 65 cm high and 50 cm wide: at 10 m it is still hit, and at 40 m often not.
    let hits = |metres: f32| {
        let half = [0.325 / metres, 0.25 / metres].map(f32::to_degrees);
        let in_it =
            |(went, _): &&(Sway, Sway)| went.up.abs() < half[0] && went.right.abs() < half[1];
        aimed.iter().filter(in_it).count()
    };
    assert!(hits(10.0) > 190, "{}", hits(10.0));
    assert!((20..120).contains(&hits(40.0)), "{}", hits(40.0));
}

/// Walk for two seconds. Returns how fast that is in the end, and the footsteps.
fn walked(raid: &mut Raid, command: Command) -> (f32, usize) {
    let mut feet = 0;
    for _ in 0..STEP_RATE * 2 {
        let events = raid.step(&command);
        let foot = |event: &&Event| matches!(event, Event::Footstep { .. });
        feet += events.iter().filter(foot).count();
    }
    (raid.snapshot().player.velocity.length(), feet)
}

#[test]
fn broken_legs_walk_slowly_and_crawl_as_ever() {
    for (posture, share) in [
        (Posture::Standing, 0.55),
        (Posture::Crouching, 0.55),
        (Posture::Prone, 1.0),
    ] {
        let command = Command { posture, ..WALK };
        let [whole, broken] = [60, 0].map(|legs| {
            let mut raid = raid(&[(Limb::Legs, legs)]);
            // To get down.
            walked(&mut raid, command);
            walked(&mut raid, command)
        });
        let left = broken.0 / whole.0;
        assert!((left - share).abs() < 0.01, "{posture:?}: {left}");
        assert!(broken.1 > 0 || posture != Posture::Standing);
    }
    let sprint = Command {
        sprint: true,
        ..WALK
    };
    let mut raid = raid(&[(Limb::Legs, 0)]);
    walked(&mut raid, sprint);
    assert!(!raid.snapshot().player.running.sprints);
}

/// Whether an enemy behind a wall, this far away, hears somebody walk along the other side.
fn is_heard(metres: f32, legs: u16) -> bool {
    let mut level = hall();
    level.fill([0, 0, 100], [20, 8, 101], Block::Concrete);
    let at = level.spawn - Vec3::new(0.0, 0.0, metres);
    let raid = Raid::new(level, 1, &loadout()).with_enemy_at(enemy(None), at, Turn(0));
    let mut raid = raid.with_hurt(Limb::Legs, legs);
    let mut feet = 0;
    // To the side and back, so that it is as far as before.
    for step in 0..60 {
        let right = if step < 30 { 1 } else { -1 };
        for event in (0..4).flat_map(|_| raid.step(&Command { right, ..STILL })) {
            match event {
                Event::Enemy {
                    did: Did::Noticed, ..
                } => return true,
                Event::Footstep { pace, .. } => {
                    assert_eq!(pace, Pace::Walks);
                    feet += 1;
                }
                _ => {}
            }
        }
    }
    assert!(feet > 1);
    false
}

#[test]
fn grunts_are_heard_from_further_away_than_steps() {
    assert!(is_heard(5.0, 60) && is_heard(5.0, 0));
    assert!(!is_heard(8.0, 60) && is_heard(8.0, 0));
    assert!(!is_heard(11.0, 0));
}

/// How many of the shots or blows of an enemy land in a minute, and how many there are.
fn landed(hits: Option<u8>, metres: f32, hurt: &[(Limb, u16)]) -> (usize, usize) {
    let at = hall().spawn - Vec3::new(0.0, 0.0, metres);
    let ahead = Turn::from_degrees(180.0);
    let raid = Raid::new(hall(), 1, &Loadout::default()).with_enemy_at(enemy(hits), at, ahead);
    let mut raid = hurt.iter().fold(raid, |raid, (limb, left)| {
        raid.with_hurt_enemies(*limb, *left)
    });
    let (mut all, mut landed) = (0, 0);
    for _ in 0..STEP_RATE * 240 {
        for event in raid.step(&STILL) {
            match event {
                Event::Enemy {
                    did: Did::Fired | Did::Swung,
                    ..
                } => all += 1,
                Event::Hurt { .. } => landed += 1,
                _ => {}
            }
        }
    }
    (landed, all)
}

#[test]
fn a_hurt_enemy_misses_more() {
    let share = |hits, metres, hurt: &[(Limb, u16)]| {
        let (landed, all) = landed(hits, metres, hurt);
        assert!(all > 100, "{all}");
        landed as f32 / all as f32
    };
    let whole = share(Some(80), 5.0, &[]);
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.08, "{a} and not {b}");
    near(whole, 0.70);
    near(share(Some(80), 5.0, &[(Limb::Arms, 0)]) / whole, 0.35);
    near(share(Some(80), 5.0, &[(Limb::Torso, 20)]) / whole, 0.75);
    // An enemy has less than a person: 21 of 80 is not weak.
    assert_eq!(share(Some(80), 5.0, &[(Limb::Torso, 21)]), whole);
    // With a wrench.
    assert_eq!(share(None, 1.2, &[]), 1.0);
    near(share(None, 1.2, &[(Limb::Arms, 0)]), 0.65);
}

#[test]
fn medicine_ends_all_of_it() {
    let hurt = [(Limb::Torso, 10), (Limb::Arms, 0), (Limb::Legs, 0)];
    let mut raid = raid(&hurt);
    let slow = walked(&mut raid, WALK).0;
    let player = raid.snapshot().player;
    assert!(player.heaves() && player.limps() && player.shakes());
    assert_ne!(player.injuries, Injuries::default());
    let mut before = player.sways();
    assert!(raid.treat(MEDKIT));
    for _ in 0..STEP_RATE * 2 {
        raid.step(&STILL);
        let sway = raid.snapshot().player.sways();
        let moved = (sway.up - before.up)
            .abs()
            .max((sway.right - before.right).abs());
        assert!(moved < 0.3, "it stops smoothly, and not by {moved} at once");
        before = sway;
    }
    let player = raid.snapshot().player;
    assert!(!player.heaves() && !player.limps() && !player.shakes());
    assert_eq!(player.injuries, Injuries::default());
    assert!(walked(&mut raid, WALK).0 > slow * 1.8);
    // But for how finely a hit can be told.
    assert!(off(&shots(&mut raid, AIM, 10)) < 0.02);
}

#[test]
fn a_bandage_is_enough_for_a_chest_but_not_for_legs() {
    let mut raid = raid(&[(Limb::Torso, 10), (Limb::Legs, 0)]);
    let bandage = Medicine {
        heals: 30,
        mends: false,
        takes: 30,
    };
    assert!(raid.treat(bandage));
    walked(&mut raid, STILL);
    let player = raid.snapshot().player;
    assert_eq!(player.health.left(Limb::Torso), 40);
    assert!(!player.heaves() && player.limps());
}

#[test]
fn a_head_with_nothing_left_is_death() {
    let raid = raid(&[(Limb::Head, 0)]);
    let player = raid.snapshot().player;
    assert!(player.health.is_dead() && !player.heaves());
    let mut weak = Health::default();
    weak.left[Limb::Head as usize] = 1;
    assert!(!weak.is_dead() && weak.is_weak(Limb::Head, &Health::PERSON));
}

#[test]
fn where_the_view_goes_is_where_the_shot_goes() {
    // Of what `shots` compares, once in the open: the direction itself.
    let mut raid = raid(&[(Limb::Arms, 0), (Limb::Torso, 5)]);
    for _ in 0..100 {
        raid.step(&AIM);
    }
    let Sway { up, right } = raid.snapshot().player.sways();
    let to = ahead(Turn::from_degrees(right), Turn::from_degrees(up));
    let events = raid.step(&Command { fire: true, ..AIM });
    let eye = raid.snapshot().player.eye();
    let hit = events.iter().find_map(|event| match event {
        Event::Struck { hit } => Some((hit.at - eye).normalized()),
        _ => None,
    });
    // What was seen a step ago.
    assert!((hit.unwrap() - to).length() < 0.004);
}
