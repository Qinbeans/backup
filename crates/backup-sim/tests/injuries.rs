//! What being badly hurt does: a weak chest heaves, a broken leg limps, a broken arm shakes, two
//! of them are much worse than one, and nothing of it stays once somebody is better.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, HitBox, HitBoxes, Kind, Wits};
use backup_sim::health::{Armour, Health, Limb, Medicine};
use backup_sim::injuries::{Injuries, Sway};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::{
    Loading, Loadout, Magazine, Mixed, Mode, Posture, Recoil, Round, Stage, Weapon,
};
use backup_sim::protocol::{Command, Did, Event, Harm, Pace};
use backup_sim::raid::{Raid, ahead};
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
        sees_in_dark: false,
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
            holds: 0,
            reload: 0,
            pattern: [None; backup_sim::enemies::PATTERN],
            limbs: Attack::LIMBS,
            spray: None,
            charge: None,
            quake: None,
            stamp: None,
            current: None,
        },
    }
}

fn magazine(rounds: u8) -> Magazine {
    Magazine {
        kind: 0,
        holds: 200,
        rounds,
        round: 0,
        mixed: Mixed::NONE,
        change: 100,
        raise: 100,
        id: None,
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
        muffled: false,
        slows: 0,
        traces: [0; 2],
        bursts: None,
    };
    let magazine = magazine(200);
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
        rounds: [Some(round), None, None, None, None, None, None, None],
        seen: 100,
        grip: 0,
        barrel: 0,
        is_whole: true,
        fold: None,
        again: None,
        canted: None,
        magnifier: None,
        swing: None,
        grams: 900,
        check: 60,
        settings: 1,
        ranges: 1,
        finds: 0,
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

const NO_ARMS: [(Limb, u16); 2] = [(Limb::LeftArm, 0), (Limb::RightArm, 0)];
const NO_LEGS: [(Limb, u16); 2] = [(Limb::LeftLeg, 0), (Limb::RightLeg, 0)];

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
    canted: false,
    magnifier: false,
    turn: 0,
    elevate: 0,
    fold: false,
    strike: false,
    throw: false,
    choose: false,
    under: false,
    light: false,
    goggles: false,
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
        let player = raid.snapshot().players[0];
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
    let others = Limb::ARMS.into_iter().chain(Limb::LEGS);
    let others = others.map(|limb| (limb, 1));
    let mut hurt = raid(&others.chain([(Limb::Torso, 23)]).collect::<Vec<_>>());
    for step in 0..STEP_RATE * 5 {
        let command = Command {
            fire: step % 20 == 0,
            aiming: step % 200 > 100,
            sprint: step % 90 > 60,
            ..WALK
        };
        assert_eq!(whole.step(&command), hurt.step(&command));
        let players = [&whole, &hurt].map(|raid| raid.snapshot().players[0]);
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
    assert_eq!(raid.snapshot().players[0].trembles(), Sway::default());
}

#[test]
fn a_broken_arm_shakes_and_two_do_so_far_more() {
    let [one, other] = Limb::ARMS.map(|arm| shots(&mut raid(&[(arm, 0)]), AIM, 200));
    assert_eq!(off(&one), off(&other), "either is as bad");
    let hip = shots(&mut raid(&[(Limb::LeftArm, 0)]), STILL, 200);
    let both = shots(&mut raid(&NO_ARMS), AIM, 200);
    let far = |shots: &[(Sway, Sway)]| {
        let far = |(went, _): &(Sway, Sway)| Vec3::new(went.up, went.right, 0.0).length();
        shots.iter().map(far).fold(0.0, f32::max)
    };
    // Before each had health of its own, it was 0.7 on average and 1.6 at most.
    assert!((0.2..0.4).contains(&off(&one)), "{}", off(&one));
    assert!((0.5..0.9).contains(&far(&one)), "{}", far(&one));
    assert!((1.2..1.8).contains(&off(&both)), "{}", off(&both));
    assert!((2.8..3.8).contains(&far(&both)), "{}", far(&both));
    assert!(off(&hip) > off(&one) * 1.4, "{}", off(&hip));
    for (went, wanted) in one.iter().chain(&hip).chain(&both) {
        let off = (went.up - wanted.up).abs() + (went.right - wanted.right).abs();
        assert!(off < 0.05, "{went:?} and not {wanted:?}");
    }
    // A chest is 65 cm high and 50 cm wide.
    let hits = |shots: &[(Sway, Sway)], metres: f32| {
        let half = [0.325 / metres, 0.25 / metres].map(f32::to_degrees);
        let in_it =
            |(went, _): &&(Sway, Sway)| went.up.abs() < half[0] && went.right.abs() < half[1];
        shots.iter().filter(in_it).count()
    };
    assert!(hits(&one, 25.0) > 180, "{}", hits(&one, 25.0));
    // With both, somebody near can still be shot, and nobody far off but by luck.
    assert!(hits(&both, 5.0) > 160, "{}", hits(&both, 5.0));
    assert!(hits(&both, 25.0) < 50, "{}", hits(&both, 25.0));
}

#[test]
fn lying_down_steadies_broken_arms() {
    let aimed_off = off(&shots(&mut raid(&NO_ARMS), AIM, 200));
    let posture = Posture::Prone;
    let mut lies = raid(&NO_ARMS);
    for _ in 0..STEP_RATE * 2 {
        lies.step(&Command { posture, ..AIM });
    }
    let prone = off(&shots(&mut lies, Command { posture, ..AIM }, 200));
    assert!((prone / aimed_off - 0.6).abs() < 0.05, "{prone}");
}

/// The steps until a gun is at the eye, and until it is loaded again.
fn handling(hurt: &[(Limb, u16)]) -> [usize; 2] {
    let mut raid = raid(hurt);
    let steps = |raid: &mut Raid, held: Command, is_done: fn(&Raid, &[Event]) -> bool| {
        let mut steps = 1..600;
        let done = steps.find(|_| {
            let events = raid.step(&held);
            is_done(raid, &events)
        });
        done.expect("it takes for ever")
    };
    let aims = steps(&mut raid, AIM, |raid, _| {
        raid.snapshot().players[0].hands.aimed() == 1.0
    });
    raid.restock(
        [magazine(150)],
        [0; backup_sim::player::KINDS],
        [None; 2],
        [None; 2],
    );
    let reload = Command {
        reload: true,
        ..STILL
    };
    raid.step(&reload);
    let is_in = |_: &Raid, events: &[Event]| {
        let is_in = |event: &Event| {
            matches!(
                event,
                Event::Handled {
                    stage: Stage::MagazineIn
                }
            )
        };
        events.iter().any(is_in)
    };
    [aims, steps(&mut raid, STILL, is_in)]
}

#[test]
fn hands_are_slower_with_one_arm_and_slowest_with_none() {
    let whole = handling(&[]);
    let one = Limb::ARMS.map(|arm| handling(&[(arm, 0)]));
    let both = handling(&NO_ARMS);
    assert_eq!(one[0], one[1]);
    for i in 0..2 {
        let slower = |steps: [usize; 2]| steps[i] as f32 / whole[i] as f32;
        assert!((1.15..1.45).contains(&slower(one[0])), "{one:?} {whole:?}");
        assert!((1.5..2.0).contains(&slower(both)), "{both:?} {whole:?}");
    }
}

#[test]
fn an_arm_that_breaks_does_not_take_the_eye_off_the_sights() {
    let mut raid = raid(&[]);
    for _ in 0..60 {
        raid.step(&AIM);
    }
    for left in [0, 40] {
        raid = raid.with_hurt(Limb::RightArm, left);
        for _ in 0..3 {
            raid.step(&AIM);
            assert_eq!(raid.snapshot().players[0].hands.aimed(), 1.0);
        }
    }
}

/// Walk for two seconds. Returns how fast that is in the end, and the footsteps.
fn walked(raid: &mut Raid, command: Command) -> (f32, usize) {
    let mut feet = 0;
    for _ in 0..STEP_RATE * 2 {
        let events = raid.step(&command);
        let foot = |event: &&Event| matches!(event, Event::Footstep { .. });
        feet += events.iter().filter(foot).count();
    }
    (raid.snapshot().players[0].velocity.length(), feet)
}

#[test]
fn broken_legs_walk_slowly_and_crawl_as_ever() {
    let hurt = [&NO_LEGS[..0], &NO_LEGS[..1], &NO_LEGS[1..], &NO_LEGS];
    for (posture, one, both) in [
        (Posture::Standing, 0.7, 0.45),
        (Posture::Crouching, 0.7, 0.45),
        (Posture::Prone, 1.0, 1.0),
    ] {
        let command = Command { posture, ..WALK };
        let speeds = hurt.map(|hurt| {
            let mut raid = raid(hurt);
            // To get down.
            walked(&mut raid, command);
            walked(&mut raid, command).0
        });
        for (speed, share) in speeds.into_iter().zip([1.0, one, one, both]) {
            let left = speed / speeds[0];
            assert!((left - share).abs() < 0.01, "{posture:?}: {left}");
        }
    }
    let sprint = Command {
        sprint: true,
        ..WALK
    };
    for hurt in &hurt[1..] {
        let mut raid = raid(hurt);
        walked(&mut raid, sprint);
        assert!(!raid.snapshot().players[0].running.sprints);
    }
}

/// Go on like this for so many seconds, or until it is the end. How far that is, what was lost,
/// and whether it was the end.
fn goes(raid: &mut Raid, command: Command, seconds: u32) -> (f32, u16, bool) {
    let before = raid.snapshot().players[0];
    let all = |health: Health| health.left.iter().sum::<u16>();
    let (mut lost, mut steps) = (0, 0);
    for _ in 0..STEP_RATE * seconds {
        for event in raid.step(&command) {
            match event {
                Event::Footstep { .. } => steps += 1,
                Event::Hobbled { wound } => {
                    assert_eq!((wound.limb, wound.stopped), (Limb::Torso, 0));
                    lost += wound.damage;
                }
                _ => {}
            }
        }
        if raid.snapshot().players[0].health.is_dead() {
            break;
        }
    }
    let now = raid.snapshot().players[0];
    // The last step can do more than there was left.
    let less = all(before.health) - all(now.health);
    assert!((less..less + 3).contains(&lost), "{less} {lost}");
    assert!(lost == 0 || lost == steps * 3, "every step, and only those");
    let far = (now.position - before.position).length();
    (far, lost, now.health.is_dead())
}

#[test]
fn walking_on_two_broken_legs_kills_after_a_while_and_not_without_warning() {
    let (far, lost, died) = goes(&mut raid(&NO_LEGS), WALK, 120);
    assert!(died && lost == 90, "{lost}");
    assert!((40.0..=60.0).contains(&far), "{far} m");
    // From where the chest heaves, there is still some way to go.
    let weak = [&NO_LEGS[..], &[(Limb::Torso, 22)]].concat();
    let (far, _, died) = goes(&mut raid(&weak), WALK, 120);
    assert!(died && (8.0..15.0).contains(&far), "{far} m");
}

#[test]
fn whoever_stands_or_crawls_or_has_a_good_leg_loses_nothing() {
    let crawl = Command {
        posture: Posture::Prone,
        ..WALK
    };
    let mut lies = raid(&NO_LEGS);
    for _ in 0..STEP_RATE * 2 {
        lies.step(&Command {
            forward: 0,
            ..crawl
        });
    }
    let (far, lost, _) = goes(&mut lies, crawl, 40);
    assert!(far > 20.0 && lost == 0, "{far} m, {lost}");
    assert_eq!(goes(&mut raid(&NO_LEGS), STILL, 20).1, 0);
    for leg in Limb::LEGS {
        let (far, lost, _) = goes(&mut raid(&[(leg, 0)]), WALK, 20);
        assert!(far > 40.0 && lost == 0, "{far} m, {lost}");
    }
    // Crouching is not crawling.
    let sneak = Command {
        posture: Posture::Crouching,
        ..WALK
    };
    assert!(goes(&mut raid(&NO_LEGS), sneak, 20).1 > 0);
}

/// Whether an enemy behind a wall, this far away, hears somebody walk along the other side.
fn is_heard(metres: f32, hurt: &[(Limb, u16)]) -> bool {
    let mut level = hall();
    level.fill([0, 0, 100], [20, 8, 101], Block::Concrete);
    let at = level.spawn - Vec3::new(0.0, 0.0, metres);
    let raid = Raid::new(level, 1, &loadout()).with_enemy_at(enemy(None), at, Turn(0));
    let mut raid = hurt
        .iter()
        .fold(raid, |raid, (limb, left)| raid.with_hurt(*limb, *left));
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
    assert!(is_heard(5.0, &[]) && !is_heard(8.0, &[]));
    for hurt in [&NO_LEGS[..1], &NO_LEGS[1..], &NO_LEGS] {
        assert!(is_heard(5.0, hurt) && is_heard(8.0, hurt));
        assert!(!is_heard(11.0, hurt));
    }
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
    for arm in Limb::ARMS {
        near(share(Some(80), 5.0, &[(arm, 0)]) / whole, 0.65);
    }
    near(share(Some(80), 5.0, &NO_ARMS) / whole, 0.3);
    near(share(Some(80), 5.0, &[(Limb::Torso, 20)]) / whole, 0.75);
    // An enemy has less than a person: 21 of 80 is not weak.
    assert_eq!(share(Some(80), 5.0, &[(Limb::Torso, 21)]), whole);
    // With a wrench.
    assert_eq!(share(None, 1.2, &[]), 1.0);
    near(share(None, 1.2, &NO_ARMS[..1]), 0.85);
    near(share(None, 1.2, &NO_ARMS), 0.6);
}

/// How far an enemy gets in so many seconds on its way to the player, how much it has lost by
/// then, and how often it was killed.
fn hunts(hurt: &[(Limb, u16)], seconds: u32) -> (f32, u16, usize) {
    let from = hall().spawn - Vec3::new(0.0, 0.0, 55.0);
    let kind = Kind {
        tracks: true,
        ..enemy(None)
    };
    let ahead = Turn::from_degrees(180.0);
    let raid = Raid::new(hall(), 1, &Loadout::default()).with_enemy_at(kind, from, ahead);
    let mut raid = hurt.iter().fold(raid, |raid, (limb, left)| {
        raid.with_hurt_enemies(*limb, *left)
    });
    let (mut lost, mut killed, mut died) = (0, 0, 0);
    for _ in 0..STEP_RATE * seconds {
        for event in raid.step(&STILL) {
            match event {
                Event::Wounded { wound, how, .. } => {
                    assert_eq!((how, wound.limb), (Harm::Walking, Limb::Torso));
                    lost += wound.damage;
                    killed += usize::from(wound.killed);
                }
                Event::Enemy { did: Did::Died, .. } => died += 1,
                _ => {}
            }
        }
    }
    let enemy = raid.snapshot().enemies[0].unwrap();
    assert_eq!(killed, died);
    assert_eq!(enemy.is_dead(), died == 1);
    ((enemy.position - from).length(), lost, died)
}

#[test]
fn an_enemy_limps_on_one_leg_and_bleeds_out_on_none() {
    let (whole, ..) = hunts(&[], 15);
    for leg in Limb::LEGS {
        let (far, lost, _) = hunts(&[(leg, 0)], 15);
        assert!((far / whole - 0.65).abs() < 0.03, "{far} and {whole}");
        assert_eq!(lost, 0);
    }
    let (far, lost, _) = hunts(&NO_LEGS, 15);
    assert!((far / whole - 0.4).abs() < 0.03, "{far} and {whole}");
    assert!(lost > 0 && lost < 80, "{lost}");
    let (far, lost, died) = hunts(&NO_LEGS, 60);
    assert!(died == 1 && lost == 80, "{lost}");
    assert!((30.0..38.0).contains(&far), "{far} m");
}

#[test]
fn shots_hit_the_side_that_they_go_to_from_in_front_and_from_behind() {
    // It stands 5 m ahead and faces the player, or away from them.
    for (degrees, right_of_view) in [(180.0, Limb::LeftArm), (0.0, Limb::RightArm)] {
        let at = hall().spawn - Vec3::new(0.0, 0.0, 5.0);
        let other = match right_of_view {
            Limb::LeftArm => Limb::RightArm,
            _ => Limb::LeftArm,
        };
        for (aside, arm) in [(0.3f32, right_of_view), (-0.3, other)] {
            let mut gun = loadout();
            let round = gun.weapons[0].as_mut().unwrap().rounds[0].as_mut().unwrap();
            round.damage = 10;
            let raid = Raid::new(hall(), 1, &gun);
            let mut raid = raid.with_enemy_at(enemy(None), at, Turn::from_degrees(degrees));
            let yaw = Turn::towards(aside, -5.0).unwrap();
            let pitch = Turn::from_degrees(-5.0);
            let mut hit = None;
            for step in 0..90 {
                raid.put_enemy(0, at);
                let fire = step == 60;
                for event in raid.step(&Command {
                    yaw,
                    pitch,
                    fire,
                    ..AIM
                }) {
                    if let Event::Wounded { wound, .. } = event {
                        hit = Some(wound.limb);
                    }
                }
                if step < 60 {
                    // Nothing turns it around.
                    assert!(hit.is_none());
                }
            }
            let facing = raid.snapshot().enemies[0].unwrap().facing;
            assert_eq!(hit, Some(arm), "{degrees} {aside}, now {facing:?}");
        }
    }
}

/// How often each limb of the player is hit by somebody who stands in this direction.
fn limbs_hit(degrees: f32) -> [usize; Limb::COUNT] {
    let mut level = Level::filled([40, 8, 40], Block::Air);
    level.spawn = Vec3::new(10.0, 0.0, 10.0);
    let (sin, cos) = Turn::from_degrees(degrees).sin_cos();
    let at = level.spawn + Vec3::new(sin, 0.0, -cos) * 6.0;
    let facing = Turn::from_degrees(degrees + 180.0);
    let kind = enemy(Some(100));
    let mut raid = Raid::new(level, 1, &Loadout::default()).with_enemy_at(kind, at, facing);
    let mut all = [0; Limb::COUNT];
    for _ in 0..STEP_RATE * 600 {
        for event in raid.step(&STILL) {
            if let Event::Hurt { wound, .. } = event {
                all[wound.limb as usize] += 1;
            }
        }
    }
    all
}

#[test]
fn the_player_is_hit_on_the_side_that_it_comes_from() {
    let [left, right] = [270.0, 90.0].map(limbs_hit);
    let [_, torso, arms @ ..] = left;
    assert!(torso > 100 && arms[0] > 50 && arms[2] > 30, "{left:?}");
    assert!(arms[1] + arms[3] <= 2, "{left:?}");
    assert!(right[2] + right[4] <= 2 && right[3] > 50, "{right:?}");
    // From the front and from behind it is either.
    for degrees in [0.0, 180.0] {
        let [_, _, a, b, c, d] = limbs_hit(degrees).map(|count| count as f32);
        assert!((0.6..1.6).contains(&(a / b)), "{a} {b}");
        assert!((0.6..1.6).contains(&(c / d)), "{c} {d}");
    }
}

#[test]
fn medicine_ends_all_of_it() {
    let hurt = [&NO_ARMS[..], &NO_LEGS, &[(Limb::Torso, 20)]].concat();
    let mut raid = raid(&hurt);
    let slow = walked(&mut raid, WALK).0;
    let player = raid.snapshot().players[0];
    assert!(player.heaves() && player.limps() && player.shakes());
    assert_ne!(player.injuries, Injuries::default());
    let mut before = player.sways();
    assert!(raid.treat(MEDKIT));
    for _ in 0..STEP_RATE * 2 {
        raid.step(&STILL);
        let sway = raid.snapshot().players[0].sways();
        let moved = (sway.up - before.up)
            .abs()
            .max((sway.right - before.right).abs());
        assert!(
            moved < 0.65,
            "it stops smoothly, and not by {moved} at once"
        );
        before = sway;
    }
    let player = raid.snapshot().players[0];
    assert!(!player.heaves() && !player.limps() && !player.shakes());
    assert_eq!(player.injuries, Injuries::default());
    assert!(walked(&mut raid, WALK).0 > slow * 1.8);
    // But for how finely a hit can be told.
    assert!(off(&shots(&mut raid, AIM, 10)) < 0.02);
}

#[test]
fn a_bandage_is_enough_for_a_chest_but_not_for_legs() {
    let mut raid = raid(&[(Limb::Torso, 10), (Limb::LeftLeg, 0)]);
    let bandage = Medicine {
        heals: 30,
        mends: false,
        takes: 30,
    };
    assert!(raid.treat(bandage));
    walked(&mut raid, STILL);
    let player = raid.snapshot().players[0];
    assert_eq!(player.health.left(Limb::Torso), 40);
    assert!(!player.heaves() && player.limps());
}

#[test]
fn a_head_with_nothing_left_is_death() {
    let raid = raid(&[(Limb::Head, 0)]);
    let player = raid.snapshot().players[0];
    assert!(player.health.is_dead() && !player.heaves());
    let mut weak = Health::default();
    weak.left[Limb::Head as usize] = 1;
    assert!(!weak.is_dead() && weak.is_weak(Limb::Head, &Health::PERSON));
}

#[test]
fn where_the_view_goes_is_where_the_shot_goes() {
    // Of what `shots` compares, once in the open: the direction itself.
    let mut raid = raid(&[(Limb::LeftArm, 0), (Limb::Torso, 5)]);
    for _ in 0..100 {
        raid.step(&AIM);
    }
    let Sway { up, right } = raid.snapshot().players[0].sways();
    let to = ahead(Turn::from_degrees(right), Turn::from_degrees(up));
    let events = raid.step(&Command { fire: true, ..AIM });
    let eye = raid.snapshot().players[0].eye();
    let hit = events.iter().find_map(|event| match event {
        Event::Struck { hit } => Some((hit.at - eye).normalized()),
        _ => None,
    });
    // What was seen a step ago.
    assert!((hit.unwrap() - to).length() < 0.004);
}
