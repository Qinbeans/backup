//! Those who hold a place together, and the one they guard: how near they stay, what makes them move,
//! and how one gets away from shells that come down behind a wall.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{
    Attack, Enemy, Faction, HitBox, HitBoxes, Kind, Lobs, Mends, Mood, Role, Stalks, Wits,
};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::{Loading, Loadout, Magazine, Mode, Recoil, Round, Weapon};
use backup_sim::protocol::{Command, Did, Event, Harm};
use backup_sim::raid::{Boss, Flood, MOST_OF_FLOOD, Place, Raid, Roamer, Roamers, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// The place that they hold, and where a player stands who is far from it.
const PLACE: Vec3 = Vec3::new(60.0, 0.5, 60.0);
const FAR: Vec3 = Vec3::new(60.0, 0.5, 170.0);
const KEEPS: u8 = 40;
const FLIES: u16 = 156;
const LOBS: Lobs = Lobs {
    from: 9.0,
    to: 75.0,
    wind_up: 96,
    flies: FLIES,
    every: 330,
    wide: 5.0,
    damage: 40,
    aside: 1.0,
};

/// Somebody with a rifle, or, if they lead, with a tube.
fn kind(role: Role, sees: f32) -> Kind {
    let leads = matches!(role, Role::Leader { .. });
    let part = |limb, low: f32, high: f32| {
        let (from, to) = (Vec3::new(-0.2, low, -0.2), Vec3::new(0.2, high, 0.2));
        HitBox::new(limb, from, to)
    };
    Kind {
        sees_in_dark: false,
        faction: Some(Faction::Solenya),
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
        hunts: 3.0,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees,
        hears: 9.0,
        tracks: false,
        startled: 20,
        flees: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        stalks: Some(Stalks {
            role,
            notices: 90,
            hears_shots: 400,
            leaves_after: 1,
            speed: 900,
            holds: 30,
            reloads: 150,
        }),
        attack: Attack {
            reach: if leads { 2.9 } else { 70.0 },
            wind_up: 50,
            recover: 40,
            damage: 5,
            limbs: Attack::LIMBS,
            penetration: 0,
            hits: (!leads).then_some(70),
            shots: 3,
            between: 8,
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

fn guard(sees: f32) -> Kind {
    kind(Role::Guard { keeps: KEEPS }, sees)
}

fn leader(sees: f32) -> Kind {
    let role = Role::Leader {
        keeps: 18,
        lobs: LOBS,
    };
    kind(role, sees)
}

/// Flat land with some blocks to hide behind around the place.
fn land(player: Vec3) -> Level {
    let mut level = Level::filled([240, 80, 400], Block::Air);
    level.fill([0; 3], [240, 1, 400], Block::Grass);
    for (x, z) in [(100, 90), (130, 100), (150, 130), (90, 140), (120, 150)] {
        level.fill([x, 1, z], [x + 8, 6, z + 3], Block::Rock);
    }
    level.has_sky = true;
    level.spawn = player;
    level.arrivals.places = vec![Vec3::new(10.0, 0.5, 190.0)];
    level.guarded = Some((PLACE, 45.0));
    level
}

/// Several guards, and whoever leads them, in the place that is theirs.
fn camp(player: Vec3, seed: u64, sees: f32) -> Raid {
    let one = |kind| Roamer {
        kind,
        party: 3,
        holds: true,
    };
    let who = vec![
        one(leader(sees)),
        one(guard(sees)),
        one(guard(sees)),
        one(guard(sees)),
    ];
    Raid::new(land(player), seed, &loadout()).with_roamers(Roamers::new(who, 600))
}

/// One leader alone, with the player so far to the south.
fn alone(away: f32, seed: u64) -> Raid {
    let at = PLACE + Vec3::new(0.0, 0.0, 25.0);
    let level = land(at + Vec3::new(0.0, 0.0, away));
    let raid = Raid::new(level, seed, &Loadout::default());
    raid.with_enemy_at(leader(120.0), at, Turn::from_degrees(180.0))
}

/// How far each of them is from the middle.
fn away(raid: &Raid) -> Vec<f32> {
    let all = raid.state().enemies.iter().flatten();
    all.map(|one| (one.position - PLACE).length()).collect()
}

/// Something loud to shoot with.
fn loadout() -> Loadout {
    let gun = Weapon {
        aim_steps: 12,
        draw: 27,
        stow: 21,
        magazine: Magazine {
            kind: 0,
            holds: 15,
            rounds: 15,
            round: 0,
            mixed: Default::default(),
            id: None,
            change: 100,
            raise: 100,
        },
        loading: Loading::Magazines {
            out: 30,
            back_in: 42,
            slide_forward: 18,
        },
        selector: [Some(Mode::Semi), None, None, None],
        between_shots: 4,
        recoil: Recoil {
            up: 250,
            side: 60,
            recover: 11,
        },
        spread: [400, 30],
        rounds: [
            Some(Round {
                kind: 0,
                pellets: 1,
                pattern: [0; 2],
                damage: 40,
                penetration: 20,
                kick: 100,
                speed: 360,
                noise: 36,
                muffled: false,
                slows: 1_300,
                traces: [0; 2],
                bursts: None,
            }),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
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
        grams: 700,
    };
    Loadout {
        weapons: [Some(gun), None],
        ..Loadout::default()
    }
}

/// One shot, as soon as the gun is in the hand.
fn shoots(raid: &mut Raid) {
    let fires = |step| Command {
        fire: step == 60,
        ..Command::default()
    };
    let is_shot = |event: &Event| matches!(event, Event::Fired { .. });
    let shots = (0..90).filter(|step| raid.step(&fires(*step)).iter().any(is_shot));
    assert_eq!(shots.count(), 1);
}

#[test]
fn they_begin_in_their_place_and_stay_there_while_it_is_quiet() {
    for seed in 0..6 {
        let mut raid = camp(FAR, seed, 30.0);
        assert_eq!(away(&raid).len(), 4, "{seed}");
        for _ in 0..STEP_RATE * 60 {
            raid.step(&Command::default());
            let away = away(&raid);
            assert!(away.iter().all(|far| *far < 24.0), "{seed}: {away:?}");
        }
    }
}

#[test]
fn a_shot_far_away_wakes_them_and_draws_nobody_away() {
    for seed in 0..6 {
        let mut raid = camp(FAR, seed, 30.0);
        shoots(&mut raid);
        let woken = |one: &Enemy| matches!(one.mood, Mood::Hunting | Mood::Searching);
        let (mut woke, mut furthest) = (false, 0.0f32);
        for _ in 0..STEP_RATE * 60 {
            raid.step(&Command::default());
            let all = raid.state().enemies.iter().flatten();
            woke |= all.clone().any(woken);
            furthest = away(&raid).into_iter().fold(furthest, f32::max);
        }
        assert!(woke, "{seed}: nobody heard it");
        assert!(furthest < f32::from(KEEPS) + 20.0, "{seed}: {furthest}");
        assert!(raid.state().players[0].health.left == Health::PERSON);
    }
}

#[test]
fn they_spread_out_when_it_gets_loud() {
    let apart = |raid: &Raid| {
        let all: Vec<Vec3> = (raid.state().enemies.iter().flatten())
            .filter(|one| !one.leads())
            .map(|one| one.position)
            .collect();
        let middle = all.iter().fold(Vec3::ZERO, |sum, at| sum + *at) * (1.0 / all.len() as f32);
        all.iter().map(|at| (*at - middle).length()).sum::<f32>() / all.len() as f32
    };
    let (mut before, mut after) = (0.0, 0.0);
    for seed in 0..12 {
        let mut raid = camp(FAR, seed, 30.0);
        before += apart(&raid);
        shoots(&mut raid);
        for _ in 0..STEP_RATE * 10 {
            raid.step(&Command::default());
        }
        after += apart(&raid);
    }
    assert!(after > before * 1.3, "{before} and {after}");
}

#[test]
fn they_shoot_at_whoever_they_see_without_coming_for_them() {
    let player = PLACE + Vec3::new(0.0, 0.0, 55.0);
    let (mut shots, mut hurt) = (0, 0);
    for seed in 0..4 {
        let mut raid = camp(player, seed, 120.0);
        for _ in 0..STEP_RATE * 40 {
            for event in raid.step(&Command::default()) {
                match event {
                    Event::Enemy {
                        did: Did::Fired, ..
                    } => shots += 1,
                    Event::Hurt { .. } => hurt += 1,
                    _ => {}
                }
            }
            let near = raid.state().enemies.iter().flatten();
            let near = near.map(|one| (one.position - player).length());
            let near = near.fold(f32::MAX, f32::min);
            assert!(near > 8.0, "{seed}: one came as near as {near}");
        }
    }
    assert!(shots > 20 && hurt > 3, "{shots} shots, {hurt} hits");
}

/// Where shells came down and how often they hurt the player, who does this in every step.
fn shelled(mut raid: Raid, seconds: u32, does: impl Fn(u32) -> Command) -> (Vec<Vec3>, u32) {
    let (mut burst, mut hurt, mut due) = (Vec::new(), 0, None);
    for step in 0..STEP_RATE * seconds {
        raid.wear([proof(); 4], [Armour::default(); 2]);
        for event in raid.step(&does(step)) {
            match event {
                Event::Lobbed { flies, .. } => {
                    assert!(due.is_none(), "one at a time");
                    due = Some(step + u32::from(flies));
                }
                Event::Burst { at, .. } => {
                    let due = due.take().expect("it was heard before");
                    assert!(step.abs_diff(due) <= 1, "{step} and not {due}");
                    burst.push(at);
                }
                Event::Hurt {
                    how: Harm::Blast, ..
                } => hurt += 1,
                _ => {}
            }
        }
    }
    (burst, hurt)
}

fn proof() -> Armour {
    Armour {
        holds: 9999,
        rating: 250,
    }
}

#[test]
fn shells_find_whoever_stays_and_miss_whoever_keeps_moving() {
    let (mut stays, mut moves, mut all) = (0, 0, 0);
    for seed in 0..5 {
        let (burst, hurt) = shelled(alone(35.0, seed), 40, |_| Command::default());
        all += burst.len() as u32;
        stays += hurt;
        let (_, hurt) = shelled(alone(35.0, seed), 40, |step| Command {
            right: if step / 420 % 2 == 0 { 1 } else { -1 },
            sprint: true,
            ..Command::default()
        });
        moves += hurt;
    }
    assert!(all >= 15, "{all} shells");
    assert!(stays * 10 >= all * 8, "{stays} of {all}");
    assert!(moves * 3 <= stays, "{moves} and {stays}");
}

#[test]
fn a_roof_keeps_them_off() {
    let mut level = land(PLACE + Vec3::new(0.0, 0.0, 60.0));
    // Over the player, and open to all sides.
    level.fill([104, 7, 224], [136, 8, 256], Block::Concrete);
    let at = PLACE + Vec3::new(0.0, 0.0, 25.0);
    let raid = Raid::new(level, 2, &Loadout::default());
    let raid = raid.with_enemy_at(leader(120.0), at, Turn::from_degrees(180.0));
    let (burst, hurt) = shelled(raid, 40, |_| Command::default());
    assert!(!burst.is_empty() && hurt == 0, "{burst:?}, {hurt}");
    assert!(burst.iter().all(|at| at.y > 3.0), "{burst:?}");
}

#[test]
fn whoever_is_close_is_struck_at_and_not_shelled() {
    let mut raid = alone(5.0, 3);
    let (mut shells, mut blows) = (0, 0);
    for _ in 0..STEP_RATE * 25 {
        raid.wear([proof(); 4], [Armour::default(); 2]);
        for event in raid.step(&Command::default()) {
            match event {
                Event::Lobbed { .. } => shells += 1,
                Event::Hurt {
                    how: Harm::Blow, ..
                } => blows += 1,
                _ => {}
            }
        }
    }
    assert!(shells == 0 && blows >= 3, "{shells} and {blows}");
}

#[test]
fn it_is_the_same_every_time() {
    let run = || {
        let mut raid = camp(PLACE + Vec3::new(0.0, 0.0, 50.0), 9, 120.0);
        for step in 0..STEP_RATE * 60 {
            raid.step(&Command {
                right: i8::from(step % 300 < 60),
                fire: step % 90 == 0,
                ..Command::default()
            });
        }
        raid.state().checksum()
    };
    assert_eq!(run(), run());
}

/// The number of the boss: one comes in each of six waves, and nobody can be of the flood.
const BOSS: usize = 6 + MOST_OF_FLOOD;

/// Six short waves of one who sees nobody, with a boss and two guards.
fn with_boss(comes: Vec<u8>, place: Place, player: Vec3) -> Raid {
    let wave = Wave {
        who: vec![guard(0.0)],
        together: 1,
        every: STEP_RATE,
        lasts: STEP_RATE * 10,
        hunt: None,
    };
    let flood = Flood {
        who: vec![guard(0.0)],
        every: STEP_RATE * 1000,
    };
    Raid::new(land(player), 3, &loadout())
        .with_waves(vec![wave; 6])
        .with_flood(flood, STEP_RATE * 3)
        .with_boss(Boss::new(
            vec![leader(0.0), guard(0.0), guard(0.0)],
            comes,
            place,
        ))
}

/// Those with the numbers of the boss and their guards who are there.
fn of_boss(raid: &Raid) -> Vec<(usize, bool)> {
    let all = raid.state().enemies.iter().enumerate().skip(BOSS);
    all.filter_map(|(i, one)| Some((i - BOSS, one.as_ref()?.is_dead())))
        .collect()
}

fn kill(raid: &mut Raid, who: &[usize]) {
    let mut state = raid.snapshot();
    for i in who {
        state.enemies[BOSS + i].as_mut().unwrap().mood = Mood::Dead;
    }
    raid.show(&state);
}

/// Until this wave has gone on for so many seconds.
fn until(raid: &mut Raid, wave: u8, seconds: u32) -> Vec<Event> {
    let mut told = Vec::new();
    for _ in 0..STEP_RATE * 200 {
        let now = raid.state();
        if now.wave + 1 == wave && now.wave_since >= STEP_RATE * seconds && !now.is_open() {
            return told;
        }
        let events = raid.step(&Command::default());
        told.extend(
            events
                .into_iter()
                .filter(|e| matches!(e, Event::BossComes { .. })),
        );
    }
    panic!("no wave {wave}");
}

#[test]
fn a_boss_comes_again_if_they_were_killed_with_those_who_were_killed() {
    let mut raid = with_boss(vec![2, 5], Place::Anywhere, PLACE);
    let before = raid.state().checksum();
    assert!(until(&mut raid, 2, 1).is_empty() && of_boss(&raid).is_empty());
    let first = BOSS as u8;
    let told = until(&mut raid, 2, 8);
    let (who, again) = (first, false);
    assert_eq!(told, [Event::BossComes { who, again }]);
    assert_eq!(of_boss(&raid), [(0, false), (1, false), (2, false)]);
    assert_ne!(
        raid.state().returns,
        with_boss(vec![2, 5], Place::Anywhere, PLACE)
            .state()
            .returns
    );
    assert_ne!(before, raid.state().checksum());
    // One of the guards lives on, and goes with the next.
    kill(&mut raid, &[0, 2]);
    let told = until(&mut raid, 5, 8);
    let (who, again) = (first + 3, true);
    assert_eq!(told, [Event::BossComes { who, again }]);
    let there = [(0, true), (1, false), (2, true), (3, false), (5, false)];
    assert_eq!(of_boss(&raid), there, "the bodies stay");
}

#[test]
fn a_boss_who_lives_is_not_there_twice() {
    let mut raid = with_boss(vec![2, 5], Place::Anywhere, PLACE);
    until(&mut raid, 2, 8);
    kill(&mut raid, &[1]);
    assert!(until(&mut raid, 6, 8).is_empty());
    assert_eq!(of_boss(&raid).len(), 3);
}

/// From the beginning, far off and unannounced, and around a place of the level.
#[test]
fn a_boss_can_roam_or_hold_a_place() {
    let mut raid = with_boss(vec![0, 4], Place::Anywhere, PLACE);
    assert_eq!(of_boss(&raid).len(), 3, "they are there at once");
    let player = raid.state().players[0].position;
    let boss = raid.state().enemies[BOSS].unwrap();
    assert!((boss.position - player).length() > 40.0);
    assert!(until(&mut raid, 1, 9).is_empty());
    let mut raid = with_boss(vec![2], Place::At(PLACE), FAR);
    until(&mut raid, 5, 1);
    let boss = raid.state().enemies[BOSS].unwrap();
    assert!(
        (boss.position - PLACE).length() < 25.0,
        "{:?}",
        boss.position
    );
}

/// One who treats their wounds, and a player who has just hit them once, 16 metres to the south. There are
/// rocks to the north.
fn hurt(times: u8) -> (Raid, Vec3) {
    let (at, player) = (Vec3::new(57.0, 0.5, 60.0), Vec3::new(57.0, 0.5, 76.0));
    let wide = HitBox::new(
        Limb::Torso,
        Vec3::new(-1.2, 0.0, -0.2),
        Vec3::new(1.2, 2.4, 0.2),
    );
    let kind = Kind {
        boxes: HitBoxes::new([wide]),
        health: Health::new([35, 400, 30, 30, 35, 35], [Armour::default(); 4]),
        stalks: None,
        hunts: 0.5,
        mends: Some(Mends {
            below: 99,
            times,
            takes: 200,
            gets: 5,
            spoils: 30,
            speed: 4.0,
            within: 24.0,
        }),
        ..guard(120.0)
    };
    let mut raid = Raid::new(land(player), 3, &loadout());
    raid = raid.with_enemy_at(kind, at, Turn::from_degrees(180.0));
    shoots(&mut raid);
    assert!(torso(&raid) < 400, "the shot went past");
    (raid, player)
}

fn torso(raid: &Raid) -> u16 {
    raid.state().enemies[0].unwrap().health.left(Limb::Torso)
}

/// Until it kneels, if it does within so many seconds.
fn kneels(raid: &mut Raid, seconds: u32) -> bool {
    let knelt = |event: &Event| {
        matches!(
            event,
            Event::Enemy {
                did: Did::Knelt,
                ..
            }
        )
    };
    (0..seconds * STEP_RATE).any(|_| raid.step(&Command::default()).iter().any(knelt))
}

#[test]
fn whoever_is_badly_hurt_treats_it_out_of_sight_and_only_so_often() {
    let (mut raid, player) = hurt(1);
    let before = torso(&raid);
    assert!(kneels(&mut raid, 12), "it never got there");
    let one = raid.state().enemies[0].unwrap();
    let (eye, head) = (
        player + Vec3::new(0.0, 1.6, 0.0),
        one.position + Vec3::new(0.0, 1.6, 0.0),
    );
    assert!(!raid.level().is_seen(eye, head), "{:?}", one.position);
    assert_eq!(torso(&raid), before, "not before it is done");
    assert!(!kneels(&mut raid, 20), "once is enough");
    assert_eq!(torso(&raid), before + 20);
}

#[test]
fn whoever_comes_after_it_spoils_that() {
    let (mut raid, _) = hurt(1);
    assert!(kneels(&mut raid, 12));
    let at = raid.state().enemies[0].unwrap().position;
    raid.put_player(0, at + Vec3::new(0.0, 0.0, 3.0));
    let before = torso(&raid);
    let fires = |step| Command {
        fire: step == 0,
        ..Command::default()
    };
    for step in 0..30 {
        raid.step(&fires(step));
    }
    assert!(torso(&raid) < before, "the shot went past");
    let mood = raid.state().enemies[0].unwrap().mood;
    assert_ne!(mood, Mood::Mending);
    let before = torso(&raid);
    assert!(!kneels(&mut raid, 20), "it had its chance");
    assert_eq!(torso(&raid), before);
}
