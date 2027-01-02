//! One enemy and one player in a room: finding each other, and fighting.

mod striking;

use backup_sim::enemies::{Attack, Enemy, HitBox, HitBoxes, Kind, Load, Mood, Spray, Wits};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::rooms::{dam, factory, forest, test_room};
use backup_sim::level::{BLOCK_SIZE, Block, Level, Paths};
use backup_sim::player::{Canted, Loading, Loadout, Magazine, Mixed, Mode, Recoil, Round, Weapon};
use backup_sim::protocol::MOST_ENEMIES;
use backup_sim::protocol::{Command, Did, Event, Harm, Snapshot};
use backup_sim::raid::{Flight, Flood, Hunt, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

fn bandit() -> Kind {
    let part = |limb, x: f32, low: f32, high: f32| {
        let (from, to) = (x - 0.1, x + 0.1);
        HitBox::new(limb, Vec3::new(from, low, -0.12), Vec3::new(to, high, 0.12))
    };
    let mut armour = [Armour::default(); 4];
    armour[Limb::Head as usize] = Armour {
        holds: 40,
        rating: 22,
    };
    Kind {
        faction: None,
        body: Body {
            half_width: 0.3,
            height: 1.8,
        },
        eyes: 1.6,
        boxes: HitBoxes::new([
            part(Limb::Head, 0.0, 1.5, 1.8),
            part(Limb::Torso, 0.0, 0.85, 1.5),
            part(Limb::LeftArm, -0.2, 0.8, 1.4),
            part(Limb::RightArm, 0.2, 0.8, 1.4),
            part(Limb::LeftLeg, -0.1, 0.0, 0.85),
            part(Limb::RightLeg, 0.1, 0.0, 0.85),
        ]),
        health: Health::new([35, 80, 30, 30, 35, 35], armour),
        roams: 0.9,
        hunts: 2.4,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees: 14.0,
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
            reach: 1.4,
            wind_up: 40,
            recover: 45,
            damage: 34,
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

/// With a gun that never misses.
fn loadout(damage: u16) -> Loadout {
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
        rounds: [
            Some(Round {
                kind: 0,
                pellets: 1,
                pattern: [0; 2],
                damage,
                penetration: 20,
                kick: 100,
                speed: 360,
                noise: 36,
                muffled: false,
                slows: 0,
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

fn hall() -> Level {
    let mut level = Level::filled([20, 6, 30], Block::Air);
    level.spawn = Vec3::new(5.0, 0.0, 12.0);
    level
}

/// Looking at a height of the enemy, from `Raid::snapshot`.
fn look_at(raid: &Raid, height: f32) -> Command {
    let now = raid.snapshot();
    let to = now.enemies[0].unwrap().position + Vec3::new(0.0, height, 0.0) - now.players[0].eye();
    let flat = Vec3::new(to.x, 0.0, to.z).length();
    // `towards` takes what is ahead as -z, and more to the right as +x: here that is up.
    Command {
        yaw: Turn::towards(to.x, to.z).unwrap(),
        pitch: Turn::towards(to.y, -flat).unwrap(),
        ..Command::default()
    }
}

/// Stand and fire at this height, a shot every ten steps, until it is dead.
fn shots_to_kill(height: f32, damage: u16) -> (u32, Vec<Event>) {
    let from = Vec3::new(5.0, 0.0, 4.0);
    let mut raid = Raid::new(hall(), 1, &loadout(damage));
    raid = raid.with_enemy_at(bandit(), from, Turn::from_degrees(180.0));
    let mut events = Vec::new();
    for shot in 1..20 {
        for step in 0..10 {
            let fire = step == 5;
            let command = look_at(&raid, height);
            events.extend(raid.step(&Command { fire, ..command }));
            if raid.snapshot().enemies[0].unwrap().is_dead() {
                return (shot, events);
            }
        }
    }
    panic!("it did not die: {:?}", raid.snapshot().enemies[0]);
}

#[test]
fn where_it_is_hit_matters() {
    let (head, events) = shots_to_kill(1.65, 40);
    assert_eq!(head, 2, "the helmet stops one");
    let wounds = events.iter().filter_map(|event| match event {
        Event::Wounded { wound, .. } => Some((wound.limb, wound.broke, wound.killed)),
        _ => None,
    });
    let expected = [(Limb::Head, true, false), (Limb::Head, false, true)];
    assert!(wounds.eq(expected), "{events:?}");
    let died = |e: &&Event| matches!(e, Event::Enemy { did: Did::Died, .. });
    assert_eq!(events.iter().filter(died).count(), 1);
    assert_eq!(shots_to_kill(1.2, 40).0, 2, "the body");
    assert!(shots_to_kill(0.4, 40).0 >= 3, "the legs");
}

/// It comes for whoever stands still, and three good hits are the end.
#[test]
fn it_finds_and_kills_whoever_does_nothing() {
    for seed in 0..12 {
        let mut raid = Raid::new(test_room(seed), seed, &loadout(40)).with_enemy(bandit());
        let start = raid.snapshot().enemies[0].unwrap();
        assert!((start.position - raid.level().spawn).length() > 5.0);
        // One shot, to call it.
        let mut events = Vec::new();
        for step in 0..60 * 40 {
            let fire = step == 5;
            events.extend(raid.step(&Command {
                fire,
                ..Command::default()
            }));
            let enemy = raid.snapshot().enemies[0].unwrap();
            let body = enemy.kind().body;
            assert!(!body.is_stuck(raid.level(), enemy.position), "{enemy:?}");
        }
        let hurt: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                Event::Hurt { wound, .. } => Some(*wound),
                _ => None,
            })
            .collect();
        assert!((2..=4).contains(&hurt.len()), "seed {seed}: {hurt:?}");
        assert!(hurt.iter().rev().skip(1).all(|wound| !wound.killed));
        assert!(raid.snapshot().players[0].health.is_dead(), "seed {seed}");
        // Nobody is left to hunt.
        let mood = raid.snapshot().enemies[0].unwrap().mood;
        assert!(matches!(mood, Mood::Standing | Mood::Roaming), "{mood:?}");
    }
}

#[test]
fn stepping_back_in_time_is_a_way_out() {
    let start = |back: bool| {
        let mut raid = Raid::new(hall(), 1, &loadout(40));
        let near = Vec3::new(5.0, 0.0, 10.8);
        raid = raid.with_enemy_at(bandit(), near, Turn::from_degrees(180.0));
        let mut warned = None;
        for step in 0..600 {
            let forward = if back && warned.is_some() { -1 } else { 0 };
            let command = Command {
                forward,
                ..Command::default()
            };
            for event in raid.step(&command) {
                match event {
                    Event::Enemy {
                        did: Did::WoundUp, ..
                    } => warned = warned.or(Some(step)),
                    Event::Enemy {
                        did: Did::Swung, ..
                    } => return raid.snapshot().players[0].health,
                    _ => {}
                }
            }
        }
        panic!("it never swung");
    };
    assert_ne!(start(false), Health::default());
    assert_eq!(start(true), Health::default());
}

#[test]
fn it_hears_steps_behind_a_wall_but_not_from_afar() {
    let mut level = hall();
    level.fill([0, 0, 14], [18, 6, 15], Block::Concrete);
    let hears = |z: f32| {
        let mut level = level.clone();
        level.spawn = Vec3::new(5.0, 0.0, 14.0);
        let mut raid = Raid::new(level, 1, &loadout(40));
        raid = raid.with_enemy_at(bandit(), Vec3::new(5.0, 0.0, z), Turn::default());
        // Along the wall, one way and the other.
        (0..60).any(|step| {
            let right = if step < 30 { 1 } else { -1 };
            let command = Command {
                right,
                ..Command::default()
            };
            raid.step(&command).iter().any(|event| {
                matches!(
                    event,
                    Event::Enemy {
                        did: Did::Noticed,
                        ..
                    }
                )
            })
        })
    };
    assert!(hears(10.0));
    assert!(!hears(3.0));
}

#[test]
fn a_fight_is_the_same_every_time() {
    let play = |seed: u64| -> Vec<u64> {
        let mut raid = Raid::new(test_room(seed), seed, &loadout(15)).with_enemy(bandit());
        let mut rng = Rng::new(seed);
        let mut command = Command::default();
        (0..60 * 60)
            .map(|_| {
                if rng.below(30) == 0 {
                    command = look_at(&raid, 1.0);
                    command.forward = rng.below(3) as i8 - 1;
                    command.right = rng.below(3) as i8 - 1;
                }
                command.fire = rng.below(20) == 0;
                raid.step(&command);
                raid.snapshot().checksum()
            })
            .collect()
    };
    for seed in 0..4 {
        assert_eq!(play(seed), play(seed));
    }
    assert_ne!(play(0), play(1));
}

#[test]
fn two_bodies_are_never_in_one_place() {
    let mut raid = Raid::new(hall(), 1, &loadout(1));
    let kind = Kind {
        sees: 0.0,
        sees_in_dark: false,
        hears: 0.0,
        ..bandit()
    };
    raid = raid.with_enemy_at(kind, Vec3::new(5.0, 0.0, 9.0), Turn::default());
    let apart = |raid: &Raid| {
        let now = raid.snapshot();
        (now.players[0].position - now.enemies[0].unwrap().position).length()
    };
    for _ in 0..200 {
        raid.step(&Command {
            forward: 1,
            ..Command::default()
        });
        assert!(apart(&raid) > 0.55, "{}", apart(&raid));
    }
    let _: Option<Enemy> = raid.snapshot().enemies[0];
}

/// One that shoots.
fn shooter() -> Kind {
    Kind {
        attack: Attack {
            reach: 11.0,
            wind_up: 42,
            recover: 50,
            damage: 26,
            penetration: 20,
            hits: Some(60),
            ..bandit().attack
        },
        ..bandit()
    }
}

#[test]
fn one_with_a_gun_shoots_from_afar_and_not_through_walls() {
    let play = |hides: bool| {
        let mut level = hall();
        if hides {
            // Up to the chest it is open on the left.
            level.fill([8, 0, 14], [18, 6, 15], Block::Concrete);
        }
        let mut raid = Raid::new(level, 3, &loadout(40));
        raid = raid.with_enemy_at(
            shooter(),
            Vec3::new(5.0, 0.0, 4.0),
            Turn::from_degrees(180.0),
        );
        let mut fired = 0;
        for _ in 0..60 * 8 {
            let events = raid.step(&Command::default());
            let shots = |e: &&Event| {
                matches!(
                    e,
                    Event::Enemy {
                        did: Did::Fired,
                        ..
                    }
                )
            };
            fired += events.iter().filter(shots).count();
            let apart = raid.snapshot().enemies[0].unwrap().position;
            if fired > 0 {
                let away = (apart - raid.snapshot().players[0].position).length();
                assert!(away > 3.0, "it stays away: {away}");
            }
        }
        (fired, raid.snapshot().players[0].health)
    };
    let (fired, health) = play(false);
    assert!(fired >= 4, "{fired}");
    assert_ne!(health, Health::default());
    let mut level = hall();
    level.fill([0, 0, 14], [20, 6, 15], Block::Concrete);
    let mut raid = Raid::new(level, 3, &loadout(40));
    raid = raid.with_enemy_at(
        shooter(),
        Vec3::new(5.0, 0.0, 4.0),
        Turn::from_degrees(180.0),
    );
    for _ in 0..60 * 8 {
        raid.step(&Command::default());
    }
    assert_eq!(raid.snapshot().players[0].health, Health::default());
}

fn flood(kinds: &[Kind]) -> Flood {
    Flood {
        who: kinds.to_vec(),
        every: 90,
    }
}

/// Kill both, and then do what `then` says with where the portal is.
fn after_both_are_dead(then: impl Fn(&Raid) -> Command, seconds: u32) -> (Raid, Vec<Event>) {
    let mut raid = Raid::new(test_room(1), 5, &loadout(200));
    let kinds = [bandit(), shooter()];
    let spawn = raid.level().spawn;
    for (kind, x) in kinds.into_iter().zip([2.0, 3.0]) {
        raid = raid.with_enemy_at(kind, spawn + Vec3::new(x, 0.0, 0.0), Turn::default());
    }
    raid = raid.with_flood(flood(&kinds), 60 * 20);
    let mut events = Vec::new();
    for step in 0..60 * seconds {
        let alive = |i: usize| !raid.snapshot().enemies[i].unwrap().is_dead();
        let command = match [0, 1].into_iter().find(|i| alive(*i)) {
            Some(i) => {
                let now = raid.snapshot();
                let to = now.enemies[i].unwrap().position - now.players[0].eye();
                let to = to + Vec3::new(0.0, 1.2, 0.0);
                Command {
                    yaw: Turn::towards(to.x, to.z).unwrap(),
                    pitch: Turn::towards(to.y, -Vec3::new(to.x, 0.0, to.z).length()).unwrap(),
                    fire: step % 10 == 5,
                    ..Command::default()
                }
            }
            None => then(&raid),
        };
        events.extend(raid.step(&command));
    }
    (raid, events)
}

fn count(events: &[Event], event: &Event) -> usize {
    events.iter().filter(|other| *other == event).count()
}

#[test]
fn a_portal_opens_once_both_are_dead_and_leads_out() {
    let (raid, events) = after_both_are_dead(
        |raid| {
            // Straight there: the test room has pillars, so along the way if there is one.
            let now = raid.snapshot();
            let Some(portal) = now.portals[0] else {
                return Command::default();
            };
            let kind = bandit();
            let mut paths = Paths::new(raid.level(), kind.body);
            let next = paths.next(raid.level(), now.players[0].position, portal.position);
            let to = next.unwrap_or(portal.position) - now.players[0].position;
            Command {
                yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
                forward: 1,
                ..Command::default()
            }
        },
        30,
    );
    assert_eq!(count(&events, &Event::PortalOpened), 1);
    assert_eq!(
        count(&events, &Event::Escaped),
        1,
        "{:?}",
        raid.snapshot().portals
    );
    assert!(raid.is_over());
    assert!(!raid.snapshot().players[0].health.is_dead());
}

#[test]
fn whoever_stays_is_killed_by_the_flood() {
    let (raid, events) = after_both_are_dead(|_| Command::default(), 90);
    assert_eq!(count(&events, &Event::FloodComes), 1);
    assert!(raid.snapshot().players[0].health.is_dead());
    let came = raid.snapshot().enemies.iter().flatten().count();
    assert!((4..=MOST_ENEMIES).contains(&came), "{came}");
    for enemy in raid.snapshot().enemies.iter().flatten() {
        assert!(!enemy.kind().body.is_stuck(raid.level(), enemy.position));
    }
}

#[test]
fn portals_open_in_different_places() {
    let place = |seed| {
        let mut raid = Raid::new(test_room(1), seed, &loadout(40)).with_enemy(bandit());
        raid = raid.with_flood(flood(&[bandit()]), 60 * 20);
        for _ in 0..60 * 60 {
            let command = look_at(&raid, 1.2);
            let fire = raid.snapshot().step % 10 == 5;
            raid.step(&Command { fire, ..command });
            if let Some(portal) = raid.snapshot().portals[0] {
                return Some(portal.position);
            }
        }
        None
    };
    let places: Vec<_> = (0..6).filter_map(place).collect();
    assert!(places.len() >= 3, "{places:?}");
    assert!(places.iter().any(|at| *at != places[0]), "{places:?}");
}

/// Look at whoever is alive and nearest, and fire once they are close.
fn shoot_all(raid: &Raid) -> Command {
    shoot_within(raid, 2.5)
}

fn shoot_within(raid: &Raid, metres: f32) -> Command {
    let now = raid.snapshot();
    let alive = now
        .enemies
        .iter()
        .flatten()
        .filter(|enemy| !enemy.is_dead());
    let to = alive.map(|enemy| enemy.position + Vec3::new(0.0, 1.2, 0.0) - now.players[0].eye());
    let nearest = to.min_by(|a, b| a.length().total_cmp(&b.length()));
    let Some(to) = nearest else {
        return Command::default();
    };
    Command {
        yaw: Turn::towards(to.x, to.z).unwrap(),
        pitch: Turn::towards(to.y, -Vec3::new(to.x, 0.0, to.z).length()).unwrap(),
        fire: to.length() < metres && now.step % 10 == 5,
        ..Command::default()
    }
}

/// Harmless ones who come by themselves.
fn visitor() -> Kind {
    let bandit = bandit();
    Kind {
        tracks: true,
        attack: Attack {
            damage: 0,
            penetration: 0,
            ..bandit.attack
        },
        ..bandit
    }
}

#[test]
fn waves_follow_each_other_with_a_way_out_between_them() {
    let wave = |count| Wave {
        who: vec![visitor(); count],
        together: 2,
        every: 60 * 3,
        lasts: 60 * 300,
        hunt: None,
    };
    let mut loadout = loadout(200);
    if let Some(gun) = &mut loadout.weapons[0] {
        gun.magazine.rounds = 250;
        gun.magazine.holds = 250;
    }
    let mut raid = Raid::new(test_room(1), 5, &loadout);
    raid = raid.with_waves(vec![wave(5), wave(2), wave(7)]);
    raid = raid.with_flood(flood(&[bandit()]), 60 * 60);
    let mut told = Vec::new();
    for _ in 0..60 * 60 * 5 {
        let command = shoot_all(&raid);
        let step = raid.snapshot().step;
        for event in raid.step(&command) {
            match event {
                Event::WaveComes { .. }
                | Event::PortalOpened
                | Event::PortalCloses
                | Event::PortalClosed
                | Event::FloodComes => told.push((step, event)),
                _ => {}
            }
        }
        if raid.snapshot().step == 60 {
            let there = raid.snapshot().enemies.iter().flatten().count();
            assert_eq!(there, 2, "the others come later");
        }
    }
    use Event::{FloodComes, PortalClosed, PortalCloses, PortalOpened, WaveComes};
    let mut expected = Vec::new();
    for number in 1..=3 {
        expected.extend([
            WaveComes { number },
            PortalOpened,
            PortalCloses,
            PortalClosed,
        ]);
    }
    expected.push(FloodComes);
    assert!(told.iter().map(|(_, e)| e).eq(&expected), "{told:?}");
    for portal in told.chunks_exact(4) {
        assert_eq!(portal[3].0 - portal[1].0, 60 * 60, "a minute");
    }
    assert_eq!(raid.in_waves(), 14);
}

#[test]
fn a_wave_does_not_last_for_ever() {
    let hidden = Wave {
        who: vec![Kind {
            sees: 0.0,
            sees_in_dark: false,
            hears: 0.0,
            ..bandit()
        }],
        together: 1,
        every: 1,
        lasts: 60 * 20,
        hunt: None,
    };
    let mut raid = Raid::new(test_room(1), 5, &loadout(200)).with_waves(vec![hidden]);
    raid = raid.with_flood(flood(&[bandit()]), 60 * 60);
    let opened = (0..60 * 30).find(|_| {
        let events = raid.step(&Command::default());
        events.contains(&Event::PortalOpened)
    });
    assert_eq!(opened, Some(60 * 20));
    assert!(!raid.snapshot().enemies[0].unwrap().is_dead());
}

/// Waves that are over after so many kills, with fewer who come than have to be killed.
fn hunts(kinds: &[Kind], hunts: &[Hunt]) -> Raid {
    let mut loadout = loadout(200);
    if let Some(gun) = &mut loadout.weapons[0] {
        gun.magazine.rounds = 250;
        gun.magazine.holds = 250;
    }
    let wave = |hunt: &Hunt| Wave {
        who: kinds.to_vec(),
        together: 2,
        every: 60 * 2,
        lasts: u32::MAX,
        hunt: Some(*hunt),
    };
    let raid = Raid::new(test_room(1), 5, &loadout);
    let raid = raid.with_waves(hunts.iter().map(wave).collect());
    raid.with_flood(flood(&[bandit()]), 60 * 20)
}

#[test]
fn a_wave_can_be_over_after_so_many_kills() {
    let kills = [6, 5];
    let all = kills.map(|kills| Hunt { kills, most: 3 });
    let mut raid = hunts(&[visitor(); 4], &all);
    let (mut told, mut killed) = (Vec::new(), 0);
    for _ in 0..60 * 60 * 6 {
        let before = raid.snapshot();
        let events = raid.step(&shoot_within(&raid, 6.0));
        let now = raid.snapshot();
        let new = |i: usize| {
            let of = |one: &Snapshot| one.enemies[i].map(|one| (one.before(), one.number()));
            of(&now).is_some_and(|new| of(&before) != Some(new))
        };
        if now.wave < 2 {
            let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
            assert!(alive.count() <= 3);
            assert!(!before.is_open() || !(0..8).any(new), "nobody comes then");
        }
        for event in events {
            match event {
                Event::Wounded { wound, .. } if wound.killed && !before.is_open() => killed += 1,
                Event::PortalOpened => {
                    assert_eq!(
                        (now.kills_left, killed),
                        (None, kills[usize::from(now.wave)])
                    );
                    told.push(event);
                }
                Event::PortalClosed => killed = 0,
                Event::WaveComes { .. } | Event::FloodComes => told.push(event),
                _ => {}
            }
        }
        if told.last() == Some(&Event::FloodComes) {
            break;
        }
        if let Some(left) = now.kills_left {
            assert_eq!(left + killed, kills[usize::from(now.wave)]);
        }
    }
    use Event::{FloodComes, PortalOpened, WaveComes};
    let waves = [1, 2].map(|number| [WaveComes { number }, PortalOpened]);
    let expected: Vec<_> = waves.into_iter().flatten().chain([FloodComes]).collect();
    assert_eq!(told, expected);
    // Six were killed of a wave of four, so some had the same number.
    let first = raid.snapshot().enemies;
    let came: u16 = first[..4]
        .iter()
        .flatten()
        .map(|one| one.before() + 1)
        .sum();
    assert!(came >= 6, "{came}");
}

#[test]
fn whoever_has_lost_the_player_makes_room_for_another() {
    let long = 260;
    let mut level = Level::filled([20, 12, long], Block::Air);
    level.fill([0, 0, 0], [20, 1, long], Block::Concrete);
    // Nobody sees through that, and one can go around it.
    level.fill([0, 1, 60], [16, 12, 61], Block::Concrete);
    level.spawn = Vec3::new(3.0, 0.5, 3.0);
    let hidden = Kind {
        sees: 0.0,
        sees_in_dark: false,
        hears: 0.0,
        ..bandit()
    };
    let wave = Wave {
        who: vec![hidden; 3],
        together: 1,
        every: 60,
        lasts: u32::MAX,
        hunt: Some(Hunt { kills: 5, most: 1 }),
    };
    let mut raid = Raid::new(level, 5, &loadout(200)).with_waves(vec![wave]);
    raid = raid.with_flood(flood(&[bandit()]), 60 * 60);
    let go = |raid: &mut Raid, steps: u32| {
        (0..steps).for_each(|_| drop(raid.step(&Command::default())));
        let now = raid.snapshot();
        let all = now.enemies.iter().flatten().copied();
        all.collect::<Vec<_>>()
    };
    // It goes to where the player was, and stays the only one.
    let there = go(&mut raid, 60 * 90);
    assert_eq!((there.len(), there[0].before()), (1, 0));
    // In plain sight it stays, however far that is.
    raid.put_enemy(0, Vec3::new(9.0, 0.5, 28.0));
    assert_eq!(go(&mut raid, 60 * 3)[0].before(), 0);
    let far = Vec3::new(3.0, 0.5, 125.0);
    raid.put_enemy(0, far);
    let there = go(&mut raid, 60 * 2);
    assert_eq!((there.len(), there[0].before()), (1, 1), "somebody else");
    assert!((there[0].position - far).length() > 5.0);
}

#[test]
fn a_burst_is_several_shots() {
    let mut raid = Raid::new(hall(), 3, &loadout(40));
    let mut kind = shooter();
    (kind.attack.shots, kind.attack.between, kind.attack.damage) = (4, 5, 1);
    let at = Vec3::new(5.0, 0.0, 4.0);
    raid = raid.with_enemy_at(kind, at, Turn::from_degrees(180.0));
    let mut shots = Vec::new();
    for step in 0..60 * 6 {
        for event in raid.step(&Command::default()) {
            if let Event::Enemy {
                did: Did::Fired, ..
            } = event
            {
                shots.push(step);
            }
        }
    }
    let apart: Vec<i32> = shots.windows(2).map(|two| two[1] - two[0]).collect();
    assert_eq!(apart[..3], [5, 5, 5], "{apart:?}");
    assert!(apart[3] > 60, "{apart:?}");
}

/// A long room, with one who looks the other way, this far off, and a gun heard this far.
fn room(distance: f32, noise: u8) -> Raid {
    let mut level = Level::filled([20, 6, 60], Block::Air);
    level.spawn = Vec3::new(5.0, 0.0, 28.0);
    let mut loadout = loadout(10);
    if let Some(round) = loadout.weapons[0]
        .as_mut()
        .and_then(|w| w.rounds[0].as_mut())
    {
        round.noise = noise;
    }
    let at = Vec3::new(5.0, 0.0, 28.0 - distance);
    let mut raid = Raid::new(level, 1, &loadout).with_enemy_at(bandit(), at, Turn(0));
    for _ in 0..5 {
        raid.step(&Command::default());
    }
    raid
}

/// Fire once at them.
fn shot_at(distance: f32, noise: u8) -> (Raid, Vec<Event>) {
    let mut raid = room(distance, noise);
    let command = look_at(&raid, 1.2);
    let events = raid.step(&Command {
        fire: true,
        ..command
    });
    (raid, events)
}

#[test]
fn a_bullet_takes_a_while_to_get_there() {
    let is_hit = |event: &Event| matches!(event, Event::Wounded { .. });
    let (_, near) = shot_at(3.0, 36);
    assert!(near.iter().any(is_hit), "{near:?}");
    // 360 metres a second are 6 in each step.
    let (mut raid, far) = shot_at(20.0, 36);
    assert!(!far.iter().any(is_hit), "{far:?}");
    assert!(raid.snapshot().flying.iter().any(Option::is_some));
    let steps = (1..).find(|_| raid.step(&Command::default()).iter().any(is_hit));
    assert_eq!(steps, Some(3));
    assert!(raid.snapshot().flying.iter().all(Option::is_none));
}

#[test]
fn a_quiet_shot_is_not_heard_from_afar_but_a_hit_is_felt() {
    // It is hit, so it knows even of a shot that is not heard.
    let (mut raid, _) = shot_at(10.0, 5);
    raid.step(&Command::default());
    raid.step(&Command::default());
    let enemy = raid.snapshot().enemies[0].unwrap();
    assert!(
        enemy.mood != Mood::Standing && enemy.mood != Mood::Roaming,
        "{enemy:?}"
    );
    // A shot the other way, at the wall behind.
    let miss = |noise| {
        let mut raid = room(10.0, noise);
        raid.step(&Command {
            fire: true,
            yaw: Turn::from_degrees(180.0),
            ..Command::default()
        });
        raid.step(&Command::default());
        raid.snapshot().enemies[0].unwrap().mood
    };
    assert_eq!(miss(36), Mood::Startled);
    assert!(matches!(miss(5), Mood::Standing | Mood::Roaming));
}

/// Whoever has a torch on is seen from further off, and only then.
#[test]
fn a_light_gives_one_away() {
    const SEES: f32 = 6.0;
    let noticed = |light: bool, away: f32| {
        let mut raid = Raid::new(hall(), 1, &loadout(40));
        let far = raid.level().spawn - Vec3::new(0.0, 0.0, away);
        let short_sighted = Kind {
            sees: SEES,
            sees_in_dark: false,
            ..bandit()
        };
        raid = raid.with_enemy_at(short_sighted, far, Turn::from_degrees(180.0));
        (0..20).any(|_| {
            raid.step(&Command {
                light,
                ..Command::default()
            });
            assert_eq!(raid.snapshot().players[0].hands.is_lit(), light);
            let mood = raid.snapshot().enemies[0].unwrap().mood;
            !matches!(mood, Mood::Standing | Mood::Roaming)
        })
    };
    assert!(noticed(false, SEES * 0.8) && noticed(true, SEES * 0.8));
    assert!(!noticed(false, SEES * 1.5) && noticed(true, SEES * 1.5));
}

#[test]
fn a_laser_ends_at_whoever_is_in_its_way() {
    let mut raid = Raid::new(hall(), 1, &loadout(40));
    let from = Vec3::new(5.0, 1.2, 12.0);
    let ahead = Vec3::new(0.0, 0.0, -1.0);
    let wall = raid.first_met(0, from, ahead);
    assert!((wall.z).abs() < 0.01, "{wall:?}");
    raid = raid.with_enemy_at(
        bandit(),
        Vec3::new(5.0, 0.0, 6.0),
        Turn::from_degrees(180.0),
    );
    let met = raid.first_met(0, from, ahead);
    assert!((5.8..6.5).contains(&met.z), "{met:?}");
}

/// They come from out of sight and not from near by, and find whoever waits for them. The way
/// out is not far, and the flood gets there.
fn they_come_from_afar_and_get_there(map: fn(u64) -> Level, near: f32, far: f32) {
    let harmless = |tracks| {
        let mut kind = Kind { tracks, ..bandit() };
        kind.attack.damage = 0;
        kind
    };
    for seed in 0..6 {
        let wave = Wave {
            lasts: 60 * 60,
            hunt: None,
            ..Wave::at_once(vec![harmless(false); 3])
        };
        let flood = Flood {
            who: vec![harmless(true)],
            every: 120,
        };
        let mut raid = Raid::new(map(seed), seed, &loadout(40));
        raid = raid.with_waves(vec![wave]).with_flood(flood, 60 * 20);
        let eye = raid.snapshot().players[0].eye();
        let (mut noticed, mut way_out, mut reached) = (None, None, None);
        for step in 0..60 * 150 {
            let events = raid.step(&Command::default());
            let now = raid.snapshot();
            if step == 0 {
                let all: Vec<Enemy> = now.enemies.iter().flatten().copied().collect();
                assert_eq!(all.len(), 3, "seed {seed}");
                for enemy in all {
                    let away = (enemy.position - now.players[0].position).length();
                    assert!((near..far).contains(&away), "seed {seed}: {away} m");
                    let head = enemy.position + Vec3::new(0.0, 1.6, 0.0);
                    assert!(!raid.level().is_open(eye, head), "seed {seed}: seen");
                }
            }
            if events.iter().any(|e| {
                matches!(
                    e,
                    Event::Enemy {
                        did: Did::Noticed,
                        ..
                    }
                )
            }) {
                noticed.get_or_insert(step / 60);
            }
            if let Some(portal) = now.portals[0] {
                way_out.get_or_insert((portal.position - now.players[0].position).length());
            }
            let swung =
                |e: &Event| matches!(e, Event::Enemy { did: Did::Swung, who, .. } if *who >= 3);
            if events.iter().any(swung) {
                reached.get_or_insert(step / 60);
            }
        }
        assert!(noticed.is_some_and(|s| s < 60), "seed {seed}: {noticed:?}");
        assert!(
            way_out.is_some_and(|m| m < 40.0),
            "seed {seed}: {way_out:?}"
        );
        assert!(reached.is_some_and(|s| s < 140), "seed {seed}: {reached:?}");
    }
}

#[test]
fn in_the_forest_they_come_from_afar_and_get_there() {
    they_come_from_afar_and_get_there(forest, 20.0, 45.0);
}

#[test]
fn on_the_dam_they_come_from_afar_and_get_there() {
    they_come_from_afar_and_get_there(dam, 12.0, 60.0);
}

/// Around the cars, up all the stairs and through the water.
#[test]
fn on_the_dam_they_get_to_the_player_from_every_place() {
    let mut hunter = Kind {
        tracks: true,
        hunts: 3.0,
        ..bandit()
    };
    hunter.attack.damage = 0;
    for seed in 0..2 {
        let level = dam(seed);
        for &from in &level.arrivals.places {
            let raid = Raid::new(level.clone(), seed, &loadout(40));
            let mut raid = raid.with_enemy_at(hunter, from, Turn::default());
            let swung = |e: &Event| {
                matches!(
                    e,
                    Event::Enemy {
                        did: Did::Swung,
                        ..
                    }
                )
            };
            let took = (0..60 * 90).find(|_| raid.step(&Command::default()).iter().any(swung));
            let now = raid.snapshot().enemies[0].map(|enemy| enemy.position);
            assert!(took.is_some(), "seed {seed}: from {from:?}, now at {now:?}");
        }
    }
}

/// From where every raid begins, with stairs, slopes and doors on the way.
#[test]
fn one_can_walk_out_of_every_map_in_time() {
    let mut harmless = bandit();
    harmless.attack.damage = 0;
    for (name, map) in [
        ("factory", factory as fn(u64) -> Level),
        ("forest", forest),
        ("dam", dam),
    ] {
        for seed in 0..5 {
            let wave = Wave {
                lasts: 30,
                hunt: None,
                ..Wave::at_once(vec![harmless])
            };
            let flood = Flood {
                who: vec![harmless],
                every: 600,
            };
            let mut raid = Raid::new(map(seed), seed, &loadout(40));
            raid = raid.with_waves(vec![wave]).with_flood(flood, 60 * 60);
            let body = backup_sim::player::BODY;
            let mut paths = Paths::new(raid.level(), body);
            let mut has_left = false;
            for _ in 0..60 * 61 {
                let now = raid.snapshot();
                let mut command = Command::default();
                if let Some(portal) = now.portals[0] {
                    let next = paths.next(raid.level(), now.players[0].position, portal.position);
                    let to = next.unwrap_or(portal.position) - now.players[0].position;
                    command.forward = 1;
                    command.yaw = Turn::towards(to.x, to.z).unwrap_or_default();
                }
                if raid.step(&command).contains(&Event::Escaped) {
                    has_left = true;
                    break;
                }
            }
            assert!(has_left, "{name} {seed}: still there");
        }
    }
}

/// One who shoots, never misses and begins at once.
fn quick_shot() -> Kind {
    let attack = Attack {
        reach: 20.0,
        wind_up: 1,
        hits: Some(200),
        shots: 3,
        between: 6,
        ..bandit().attack
    };
    Kind {
        startled: 1,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack,
        ..bandit()
    }
}

/// With a player who does nothing in the hall, for so many steps.
fn watch(raid: &mut Raid, steps: u32) -> Vec<Event> {
    (0..steps)
        .flat_map(|_| raid.step(&Command::default()))
        .collect()
}

fn hits_friend(event: &&Event) -> bool {
    matches!(event, Event::Crossfire { .. })
}

#[test]
fn nobody_begins_to_shoot_with_a_friend_in_the_way() {
    let behind = Turn::from_degrees(180.0);
    let ahead = Vec3::new(5.0, 0.0, 8.0);
    // He sees nobody, as he looks the other way, and does not hear a thing.
    let deaf = Kind {
        hears: 0.0,
        ..bandit()
    };
    let mut raid = Raid::new(hall(), 1, &loadout(10))
        .with_enemy_at(deaf, ahead, Turn(0))
        .with_enemy_at(quick_shot(), Vec3::new(5.0, 0.0, 4.0), behind);
    let events = watch(&mut raid, 40);
    let acts = |event: &&Event| {
        matches!(
            event,
            Event::Enemy {
                who: 1,
                did: Did::Noticed,
                ..
            }
        )
    };
    assert!(events.iter().any(|event| acts(&event)), "{events:?}");
    assert_eq!(events.iter().filter(hits_friend).count(), 0);
    let fires = |event: &Event| {
        matches!(
            event,
            Event::Enemy {
                did: Did::Fired,
                ..
            }
        )
    };
    assert!(!events.iter().any(fires), "{events:?}");
    let now = raid.snapshot().enemies[1].unwrap().position;
    assert!(now.z > 4.2, "he comes closer meanwhile: {now:?}");
}

#[test]
fn whoever_walks_into_a_burst_is_hit_and_it_is_nobodys_kill() {
    let behind = Turn::from_degrees(180.0);
    let weak = Kind {
        health: Health::new([1; 6], [Armour::default(); 4]),
        hears: 0.0,
        ..bandit()
    };
    let slow = Kind {
        attack: Attack {
            wind_up: 30,
            ..quick_shot().attack
        },
        ..quick_shot()
    };
    let place = Vec3::new(5.0, 0.0, 8.0);
    let from = Vec3::new(5.0, 0.0, 4.0);
    // Winding up already when the other one gets there.
    let mut raid = Raid::new(hall(), 1, &loadout(10))
        .with_enemy_at(slow, from, behind)
        .with_enemy_at(weak, Vec3::new(9.0, 0.0, 8.0), Turn(0));
    let winds = |event: &Event| {
        matches!(
            event,
            Event::Enemy {
                did: Did::WoundUp,
                ..
            }
        )
    };
    let steps = (0..200).find(|_| watch(&mut raid, 1).iter().any(winds));
    assert!(steps.is_some());
    raid.put_enemy(1, place);
    let events = watch(&mut raid, 40);
    let hit = events.iter().find(hits_friend);
    let Some(Event::Crossfire { who, by, wound, .. }) = hit else {
        panic!("{events:?}");
    };
    assert_eq!((*who, *by, wound.killed), (1, 0, true));
    let died = |event: &&Event| {
        matches!(
            event,
            Event::Enemy {
                who: 1,
                did: Did::Died,
                ..
            }
        )
    };
    assert_eq!(events.iter().filter(died).count(), 1);
    assert!(raid.snapshot().enemies[1].unwrap().is_dead());
    // The dead are in nobody's way: the next ones get to the player.
    let is_wounded = |event: &Event| matches!(event, Event::Wounded { .. });
    assert!(!events.iter().any(is_wounded), "it is not the player's");
    let hurts = |event: &Event| {
        matches!(
            event,
            Event::Hurt {
                how: Harm::Shot,
                ..
            }
        )
    };
    assert!(events.iter().any(hurts), "{events:?}");
}

#[test]
fn fire_burns_everybody_who_stands_in_it() {
    let spray = Spray {
        reach: 6.0,
        lasts: 60,
        every: 10,
        wide: 0.9,
        turns: 100,
    };
    let burner = Kind {
        startled: 1,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: 5.0,
            wind_up: 20,
            spray: Some(spray),
            damage: 5,
            ..bandit().attack
        },
        ..bandit()
    };
    let deaf = Kind {
        hears: 0.0,
        ..bandit()
    };
    let mut raid = Raid::new(hall(), 1, &loadout(10))
        .with_enemy_at(burner, Vec3::new(5.0, 0.0, 7.5), Turn::from_degrees(180.0))
        .with_enemy_at(deaf, Vec3::new(9.0, 0.0, 9.0), Turn(0));
    let winds = |event: &Event| {
        matches!(
            event,
            Event::Enemy {
                did: Did::WoundUp,
                ..
            }
        )
    };
    assert!((0..200).any(|_| watch(&mut raid, 1).iter().any(winds)));
    // Beside the way to the player, but in the flames.
    raid.put_enemy(1, Vec3::new(5.6, 0.0, 10.0));
    let events = watch(&mut raid, 80);
    let burnt = events.iter().filter(hits_friend).count();
    assert!((2..=6).contains(&burnt), "{burnt}");
    let hurts = |event: &Event| {
        matches!(
            event,
            Event::Hurt {
                how: Harm::Fire,
                ..
            }
        )
    };
    assert!(events.iter().any(hurts), "and the player too");
}

/// How far above or below the middle of the sights a level shot at this speed hits a wall, and
/// after how many steps.
fn hits_wall(distance: f32, speed: u16) -> (f32, usize) {
    let flight = Flight { speed, slows: 0 };
    flies_to_wall(distance, flight, Turn(0), 0)
}

/// The same with a scope that is set so many steps further.
fn hits_wall_set(distance: f32, flight: Flight, further: u32) -> f32 {
    flies_to_wall(distance, flight, Turn(0), further).0
}

/// The same for one that the air slows, with the gun held up by an angle.
fn flies_to_wall(distance: f32, flight: Flight, pitch: Turn, further: u32) -> (f32, usize) {
    flies_from(distance, flight, pitch, further, false)
}

/// The same with the eye at the main sight, or at the second one.
fn flies_from(
    distance: f32,
    flight: Flight,
    pitch: Turn,
    further: u32,
    second: bool,
) -> (f32, usize) {
    let long = (distance / BLOCK_SIZE) as i32;
    let mut level = Level::filled([20, 60, long + 4], Block::Air);
    level.fill([0, 0, 0], [20, 60, 2], Block::Concrete);
    level.spawn = Vec3::new(5.0, 0.0, distance + 2.0 * BLOCK_SIZE);
    let mut loadout = loadout(10);
    let gun = loadout.weapons[0].as_mut().unwrap();
    gun.ranges = 8;
    gun.canted = Some(Canted {
        aim_steps: 20,
        spread: 0,
    });
    let round = gun.rounds[0].as_mut().unwrap();
    (round.speed, round.slows) = (flight.speed, flight.slows);
    let mut raid = Raid::new(level, 1, &loadout);
    for _ in 0..5 {
        raid.step(&Command::default());
    }
    let aiming = further > 0;
    let mut set = |elevate, times| {
        for _ in 0..times {
            raid.step(&Command {
                aiming,
                elevate,
                ..Command::default()
            });
        }
    };
    set(0, if aiming { 60 } else { 0 });
    set(1, further);
    if second {
        for step in 0..30 {
            raid.step(&Command {
                aiming,
                canted: step == 0,
                ..Command::default()
            });
        }
        assert!(raid.snapshot().players[0].hands.canted() == 1.0);
    }
    let eye = raid.snapshot().players[0].eye().y;
    let (sin, cos) = pitch.sin_cos();
    for step in 0..300 {
        let events = raid.step(&Command {
            fire: step == 0,
            pitch,
            aiming,
            ..Command::default()
        });
        for event in events {
            if let Event::Struck { hit } = event {
                return (hit.at.y - eye - distance * sin / cos, step);
            }
        }
    }
    panic!("it never got there");
}

#[test]
fn bullets_fall_and_the_slow_ones_more() {
    // By 9.81 / 2 * t^2, and the sights make up for that at 50 metres.
    for speed in [308, 665] {
        let (at_zero, _) = hits_wall(50.0, speed);
        assert!(at_zero.abs() < 0.005, "{speed}: {at_zero}");
        let (before, _) = hits_wall(25.0, speed);
        assert!((0.005..0.05).contains(&before), "{speed}: {before}");
    }
    let ((quick, soon), (slow, late)) = (hits_wall(100.0, 665), hits_wall(100.0, 308));
    assert!((quick + 0.055).abs() < 0.01, "{quick}");
    assert!((slow + 0.259).abs() < 0.01, "{slow}");
    // Ten steps are a sixth of a second.
    assert_eq!((soon, late), (9, 19));
}

/// It is set for 50 metres for good, however far the scope beside it is set.
#[test]
fn a_second_sight_hits_near_and_misses_far_off() {
    let flight = Flight {
        speed: 910,
        slows: 0,
    };
    let at = |metres| flies_from(metres, flight, Turn(0), 5, true).0;
    for near in [5.0, 25.0, 50.0] {
        assert!(at(near).abs() < 0.03, "{near}: {}", at(near));
    }
    assert!((at(300.0) - hits_wall_set(300.0, flight, 0)).abs() < 0.01);
    assert!(at(300.0) < -0.4);
}

#[test]
fn a_rifle_reaches_across_a_whole_map() {
    // The match round of 7.62: 71 centimetres low at 300 metres, 2.4 metres at 500, 7.9 at 800. The gun
    // is held up by one degree, so that no ground is in the way.
    let flight = Flight {
        speed: 790,
        slows: 1_047,
    };
    for (metres, low, seconds) in [
        (100.0, 0.04, 0.13),
        (300.0, 0.71, 0.43),
        (500.0, 2.40, 0.78),
        (800.0, 7.86, 1.44),
    ] {
        let (at, steps) = flies_to_wall(metres, flight, Turn::from_degrees(1.0), 0);
        assert!((at + low).abs() < 0.03 + low * 0.03, "{metres}: {at}");
        let late = steps as f32 / 60.0 - seconds;
        assert!(late.abs() < 0.03, "{metres}: {steps} steps");
    }
}

#[test]
fn a_scope_that_is_set_for_far_off_hits_there() {
    // With and without what the air takes from it.
    for (speed, slows) in [(612, 0), (910, 0), (838, 1_321)] {
        let flight = Flight { speed, slows };
        let usual = hits_wall_set(300.0, flight, 0);
        assert!(usual < -0.4, "{speed}: {usual}");
        let set = hits_wall_set(300.0, flight, 5);
        assert!(set.abs() < 0.02, "{speed}: {set}");
        // Halfway there it is above the line.
        let near = hits_wall_set(150.0, flight, 5);
        assert!(near > 0.1, "{speed}: {near}");
    }
}

#[test]
fn what_flies_far_does_less() {
    let does = |distance: f32, low: f32| {
        let mut level = Level::filled([20, 12, 640], Block::Air);
        level.spawn = Vec3::new(5.0, 0.0, 310.0);
        let mut loadout = loadout(40);
        let round = loadout.weapons[0].as_mut().unwrap().rounds[0].as_mut();
        let round = round.unwrap();
        (round.speed, round.slows) = (838, 1_321);
        let at = Vec3::new(5.0, 0.0, 310.0 - distance);
        let mut raid = Raid::new(level, 1, &loadout).with_enemy_at(bandit(), at, Turn(0));
        for _ in 0..5 {
            raid.step(&Command::default());
        }
        let command = look_at(&raid, 1.2 + low);
        let mut events = raid.step(&Command {
            fire: true,
            ..command
        });
        events.extend((0..60).flat_map(|_| raid.step(&command)));
        events.iter().find_map(|event| match event {
            Event::Wounded { wound, .. } => Some(wound.damage + wound.stopped),
            _ => None,
        })
    };
    // As much as ever this near, and an eighth less at 300 metres.
    assert_eq!((does(10.0, 0.0), does(45.0, 0.0)), (Some(40), Some(40)));
    assert_eq!(does(300.0, 0.66), Some(35));
}

#[test]
fn nobody_slips_through_between_two_steps() {
    // At every distance somebody can stand, by a centimetre each.
    for i in 0..120 {
        let distance = 9.0 + i as f32 * 0.01;
        let is_hit = |event: &Event| matches!(event, Event::Wounded { .. });
        let mut raid = room(distance, 36);
        let command = look_at(&raid, 1.2);
        let mut events = raid.step(&Command {
            fire: true,
            ..command
        });
        for _ in 0..6 {
            events.extend(raid.step(&command));
        }
        assert_eq!(events.iter().filter(|e| is_hit(e)).count(), 1, "{distance}");
    }
}

/// A quiet shot flies this far beside somebody 60 metres away, who looks the other way. Whether they
/// notice it, and where they are ten seconds later.
fn flies_past(beside: f32, traces: [u16; 2], wall: bool) -> (bool, f32) {
    let mut level = Level::filled([120, 12, 200], Block::Air);
    level.spawn = Vec3::new(30.0, 0.0, 90.0);
    if wall {
        level.fill([55, 0, 40], [57, 12, 100], Block::Concrete);
    }
    let mut loadout = loadout(40);
    let round = loadout.weapons[0].as_mut().unwrap().rounds[0].as_mut();
    let round = round.unwrap();
    (round.traces, round.noise) = (traces, 1);
    let at = Vec3::new(30.0 - beside, 0.0, 30.0);
    let mut raid = Raid::new(level, 1, &loadout).with_enemy_at(bandit(), at, Turn(0));
    for _ in 0..5 {
        raid.step(&Command::default());
    }
    let mut events = raid.step(&Command {
        fire: true,
        ..Command::default()
    });
    events.extend((0..600).flat_map(|_| raid.step(&Command::default())));
    let noticed = |event: &Event| matches!(event, Event::Enemy { did, .. } if *did == Did::Noticed);
    let now = raid.snapshot().enemies[0].unwrap().position;
    (events.iter().any(noticed), (now - at).length())
}

#[test]
fn a_tracer_shows_whoever_it_flies_past_where_it_came_from() {
    let glows = [15, 800];
    assert!(!flies_past(5.0, [0; 2], false).0, "any other is not seen");
    let (noticed, went) = flies_past(5.0, glows, false);
    assert!(noticed && went > 10.0, "{went}");
    assert!(!flies_past(20.0, glows, false).0, "too far away");
    assert!(!flies_past(5.0, glows, true).0, "behind a wall");
    assert!(!flies_past(5.0, [15, 40], false).0, "it has burnt out");
}

#[test]
fn a_tracer_of_a_player_is_among_what_flies_and_one_of_an_enemy_is_told() {
    let mut loadout = loadout(40);
    let round = loadout.weapons[0].as_mut().unwrap().rounds[0].as_mut();
    let round = round.unwrap();
    // Slow, so that it has not come to a wall before anybody looks.
    (round.traces, round.speed) = ([15, 800], 60);
    let mut kind = shooter();
    // Two that do 10 and one that glows and does 30, over and over.
    let load = |round, damage| Load {
        round,
        damage,
        penetration: 90,
        speed: 900,
        glows: round == 7,
    };
    kind.attack.holds = 6;
    for (at, one) in [load(1, 10), load(1, 10), load(7, 30)]
        .into_iter()
        .enumerate()
    {
        kind.attack.pattern[at] = Some(one);
    }
    kind.attack.shots = 6;
    let from = Vec3::new(5.0, 0.0, 4.0);
    let raid = Raid::new(hall(), 1, &loadout);
    let mut raid = raid.with_enemy_at(kind, from, Turn::from_degrees(180.0));
    let events = raid.step(&Command {
        fire: true,
        pitch: Turn::from_degrees(60.0),
        ..Command::default()
    });
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Fired { .. }))
    );
    let flying = raid.snapshot().flying.into_iter().flatten().next();
    assert_eq!(flying.and_then(|volley| volley.tracer()), Some(0));
    let fired = |event: &Event| matches!(event, Event::Enemy { did, .. } if *did == Did::Fired);
    let mut lines = Vec::new();
    while lines.len() < 6 {
        let events = raid.step(&Command::default());
        if events.iter().any(fired) {
            let is_line = |event: &Event| matches!(event, Event::Traced { round: 7, .. });
            lines.push(events.iter().any(is_line));
            let left = raid.snapshot().enemies[0].unwrap().left();
            assert_eq!(usize::from(left), 6 - lines.len());
        }
    }
    // The last one in the magazine is the first that comes out.
    assert_eq!(lines, [true, false, false, true, false, false]);
}
