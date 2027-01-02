//! How well somebody fights: who kneels, runs, gets behind something and listens, and who fumbles.

use backup_sim::enemies::{Attack, Faction, HitBox, HitBoxes, Kind, LOW, Mood, Tactics, Wits};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::{Loading, Loadout, Magazine, Mixed, Mode, ROUNDS, Recoil, Round, Weapon};
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const SECOND: u32 = 60;
const ALL: [Tactics; 5] = [
    Tactics::None,
    Tactics::Clumsy,
    Tactics::Trained,
    Tactics::Drilled,
    Tactics::Expert,
];

/// Somebody with a gun, who does no harm with it.
fn fighter(tactics: Tactics) -> Kind {
    let part = |limb, low: f32, high: f32| {
        let (from, to) = (Vec3::new(-0.2, low, -0.2), Vec3::new(0.2, high, 0.2));
        HitBox::new(limb, from, to)
    };
    Kind {
        faction: Some(Faction::Raiders),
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
        health: Health::new([200, 200, 200, 200, 200, 200], [Armour::default(); 4]),
        roams: 1.0,
        hunts: 2.4,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees: 40.0,
        sees_in_dark: true,
        hears: 10.0,
        tracks: false,
        startled: 20,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits {
            tactics,
            kneels: true,
            ..Wits::default()
        },
        mends: None,
        attack: Attack {
            reach: 20.0,
            wind_up: 30,
            recover: 45,
            damage: 0,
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

/// Open ground with the player at one end, and some walls that one can get behind near the other.
fn field(walls: bool) -> Level {
    let mut level = Level::filled([80, 14, 160], Block::Air);
    level.fill([0, 0, 0], [80, 1, 160], Block::Concrete);
    if walls {
        for x in [28, 48] {
            level.fill([x, 1, 80], [x + 6, 8, 82], Block::Concrete);
        }
    }
    level.spawn = Vec3::new(20.0, 0.5, 60.0);
    level
}

/// One of them 16 metres before the player, who looks at them.
fn facing(tactics: Tactics, walls: bool, seed: u64) -> Raid {
    let raid = Raid::new(field(walls), seed, &Loadout::default());
    let kind = fighter(tactics);
    raid.with_enemy_at(kind, Vec3::new(20.0, 0.5, 44.0), Turn::from_degrees(180.0))
}

/// What they do in so many seconds: the moods they were in, how often on one knee, how fast they were at
/// most, and how often they fumbled.
#[derive(Debug, Default)]
struct Seen {
    covering: u32,
    kneeling: u32,
    shots: u32,
    fumbled: u32,
    fastest: f32,
}

fn watch(raid: &mut Raid, seconds: u32) -> Seen {
    let mut seen = Seen::default();
    let mut before = raid.state().enemies[0].unwrap().position;
    for _ in 0..seconds * SECOND {
        for event in raid.step(&Command::default()) {
            if let Event::Enemy { did, .. } = event {
                seen.shots += u32::from(did == Did::Fired);
                seen.fumbled += u32::from(did == Did::Fumbled);
            }
        }
        let now = raid.state().enemies[0].unwrap();
        seen.covering += u32::from(now.mood == Mood::Covering);
        seen.kneeling += u32::from(now.kneels());
        let speed = (now.position - before).length() * SECOND as f32;
        seen.fastest = seen.fastest.max(speed);
        before = now.position;
    }
    seen
}

fn all_of(tactics: Tactics, walls: bool) -> Seen {
    let mut sum = Seen::default();
    for seed in 0..6 {
        let seen = watch(&mut facing(tactics, walls, seed), 30);
        sum.covering += seen.covering;
        sum.kneeling += seen.kneeling;
        sum.shots += seen.shots;
        sum.fumbled += seen.fumbled;
        sum.fastest = sum.fastest.max(seen.fastest);
    }
    sum
}

#[test]
fn who_has_learnt_more_is_behind_something_more_and_all_of_them_still_shoot() {
    let seen = ALL.map(|tactics| all_of(tactics, true));
    let [none, clumsy, trained, drilled, expert] = &seen;
    assert_eq!((none.covering, none.kneeling, none.fumbled), (0, 0, 0));
    assert_eq!(
        (clumsy.covering, clumsy.kneeling),
        (0, 0),
        "nobody hit them"
    );
    assert!(trained.covering > SECOND * 5, "{trained:?}");
    assert!(drilled.covering > trained.covering, "{seen:?}");
    assert!(expert.covering > trained.covering, "{seen:?}");
    assert!(seen.iter().all(|seen| seen.shots > 20), "{seen:?}");
}

#[test]
fn only_who_has_learnt_nothing_fumbles() {
    for tactics in ALL {
        let seen = all_of(tactics, false);
        match tactics {
            Tactics::Clumsy => assert!((5..60).contains(&seen.fumbled), "{seen:?}"),
            _ => assert_eq!(seen.fumbled, 0, "{tactics:?}"),
        }
    }
}

#[test]
fn they_run_to_get_behind_something_and_no_faster_than_the_player() {
    for tactics in [Tactics::Trained, Tactics::Drilled, Tactics::Expert] {
        let seen = all_of(tactics, true);
        assert!(seen.fastest > 2.4 * 1.3, "{tactics:?}: {seen:?}");
        assert!(seen.fastest < 5.4, "{tactics:?}: {seen:?}");
    }
    assert!(all_of(Tactics::Clumsy, true).fastest < 2.5);
}

#[test]
fn whoever_kneels_is_shot_over() {
    let mut raid = facing(Tactics::Expert, false, 1);
    let kneels = (0..SECOND * 20).any(|_| {
        raid.step(&Command::default());
        raid.state().enemies[0].unwrap().kneels()
    });
    assert!(kneels);
    let one = raid.state().enemies[0].unwrap();
    let ahead = Vec3::new(0.0, 0.0, -1.0);
    let met = |up: f32| {
        let from = one.position + Vec3::new(0.0, up, 5.0);
        (raid.first_met(0, from, ahead) - from).length() < 5.5
    };
    assert!(met(1.8 * LOW - 0.1), "their head");
    assert!(!met(1.8 * LOW + 0.1), "where it was before");
}

/// Somebody with a gun that is heard 36 metres away.
fn armed(is_muffled: bool) -> Loadout {
    let gun = Weapon {
        aim_steps: 10,
        draw: 1,
        stow: 1,
        magazine: Magazine {
            kind: 0,
            holds: 30,
            rounds: 30,
            round: 0,
            mixed: Mixed::NONE,
            change: 100,
            raise: 100,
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
        rounds: {
            let mut rounds = [None; ROUNDS];
            rounds[0] = Some(Round {
                kind: 0,
                pellets: 1,
                pattern: [0; 2],
                damage: 1,
                penetration: 20,
                kick: 100,
                speed: 360,
                noise: 36,
                muffled: is_muffled,
                slows: 0,
                traces: [0; 2],
                bursts: None,
            });
            rounds
        },
        seen: 200,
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

/// How far from the player somebody gets to who has only heard one shot of theirs, from 28 metres away.
fn off(tactics: Tactics, is_muffled: bool, seed: u64) -> f32 {
    let mut kind = fighter(tactics);
    kind.sees = 0.0;
    let raid = Raid::new(field(false), seed, &armed(is_muffled));
    let at = Vec3::new(20.0, 0.5, 32.0);
    let mut raid = raid.with_enemy_at(kind, at, Turn::from_degrees(180.0));
    for step in 0..SECOND * 40 {
        raid.step(&Command {
            // Not at them.
            yaw: Turn::from_degrees(90.0),
            fire: step == 30,
            ..Command::default()
        });
        let one = raid.state().enemies[0].unwrap();
        // It has looked there, and found nobody.
        if step > 60 && one.mood == Mood::Standing {
            return (one.position - raid.state().players[0].position).length();
        }
    }
    panic!("{tactics:?} {seed}: it never got there");
}

#[test]
fn who_has_learnt_more_hears_better_where_a_shot_came_from_and_a_silencer_helps() {
    let average = |tactics, is_muffled| {
        let all = (0..12).map(|seed| off(tactics, is_muffled, seed));
        all.sum::<f32>() / 12.0
    };
    let [none, clumsy, trained, drilled, expert] = ALL.map(|tactics| average(tactics, false));
    assert!(none < 1.0, "{none}");
    assert!(clumsy > trained && trained > drilled && drilled > expert);
    assert!((1.0..6.0).contains(&trained), "{trained}");
    let muffled = average(Tactics::Trained, true);
    assert!(muffled > trained * 1.8, "{muffled} and {trained}");
}

/// Shoot at them all the time, a little above their middle.
fn shooting_at(raid: &Raid, step: u32) -> Command {
    let one = raid.state().enemies[0].unwrap();
    let eye = raid.state().players[0].eye();
    let to = one.position + Vec3::new(0.0, 1.1, 0.0) - eye;
    let flat = (to.x * to.x + to.z * to.z).sqrt();
    Command {
        yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
        pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
        aiming: true,
        fire: step % 12 == 0,
        ..Command::default()
    }
}

/// Somebody with no more than their hands, who holds a place that the player is not in.
#[test]
fn whoever_holds_a_place_gets_out_of_the_way_of_shots_from_outside() {
    let kind = |keeps| {
        let mut kind = fighter(Tactics::Expert);
        (kind.keeps, kind.wits.kneels) = (keeps, false);
        (kind.attack.hits, kind.attack.reach) = (None, 2.0);
        kind
    };
    let at = Vec3::new(20.0, 0.5, 36.0);
    let raid = Raid::new(field(true), 3, &armed(false));
    let raid = raid.with_enemy_at(kind(10), at, Turn::default());
    let mut raid = raid.with_all_together();
    let mut covering = 0;
    for step in 0..SECOND * 20 {
        raid.step(&shooting_at(&raid, step));
        let one = raid.state().enemies[0].unwrap();
        assert!((one.position - at).length() < 12.0, "{:?}", one.position);
        covering += u32::from(one.mood == Mood::Covering);
    }
    // They know of it although nobody was to be seen or thrown off balance.
    assert!(covering > SECOND * 6, "{covering}");
}

#[test]
fn nobody_shoots_through_what_only_their_eyes_are_above() {
    let mut level = field(false);
    // Up to 1.5 metres, right before them, and they have to go round it.
    level.fill([32, 1, 86], [48, 4, 87], Block::Concrete);
    let mut shots = 0;
    for seed in 0..4 {
        let raid = Raid::new(level.clone(), seed, &Loadout::default());
        let mut kind = fighter(Tactics::Trained);
        kind.wits.kneels = false;
        let at = Vec3::new(20.0, 0.5, 42.5);
        let mut raid = raid.with_enemy_at(kind, at, Turn::from_degrees(180.0));
        for _ in 0..SECOND * 20 {
            let events = raid.step(&Command::default());
            let is_shot =
                |event: &Event| matches!(event, Event::Enemy { did, .. } if *did == Did::Fired);
            if !events.iter().any(is_shot) {
                continue;
            }
            let from = raid.state().enemies[0].unwrap().position + Vec3::new(0.0, 1.4, 0.0);
            let player = raid.state().players[0];
            let chest = player.position + Vec3::new(0.0, 1.2, 0.0);
            let is_free = [player.eye(), chest].map(|to| raid.level().is_seen(from, to));
            assert!(is_free.contains(&true), "{seed}: from {from:?}");
            shots += 1;
        }
    }
    assert!(shots > 20, "{shots}");
}

#[test]
fn friends_see_who_runs_and_who_creeps_as_well() {
    let mut raid = facing(Tactics::Expert, true, 2);
    let mut ran = 0;
    for _ in 0..SECOND * 30 {
        raid.step(&Command::default());
        let (is, seen) = (raid.state().enemies[0], raid.view(0).enemies[0]);
        let (is, Some(seen)) = (is.unwrap(), seen) else {
            continue;
        };
        assert_eq!(is.is_dashing(), seen.is_dashing());
        assert_eq!(is.is_creeping(), seen.is_creeping());
        ran += u32::from(is.is_dashing());
    }
    assert!(ran > 20, "{ran}");
}
