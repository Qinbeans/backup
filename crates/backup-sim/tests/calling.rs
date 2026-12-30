//! A machine that sees a player calls others to where that was.

use backup_sim::enemies::{
    Attack, Calls, Enemy, Faction, HitBox, HitBoxes, Kind, Mood, PATTERN, Wits,
};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::player::Loadout;
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;
use backup_sim::wire::{Hears, Sends, read_told, write_told};

const TAKES: u16 = 150;
const EVERY: u16 = 600;
const STARTLED: u16 = 20;
/// Steps after which it has called for certain, with the time to notice somebody.
const CALLED: usize = (TAKES + STARTLED + 10) as usize;

/// Somebody with bare hands who hears nothing and does not see far.
fn bandit() -> Kind {
    let part = |limb, low: f32, high: f32| {
        let (from, to) = (Vec3::new(-0.2, low, -0.2), Vec3::new(0.2, high, 0.2));
        HitBox::new(limb, from, to)
    };
    Kind {
        faction: Some(Faction::Bandits),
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
        sees: 3.0,
        sees_in_dark: false,
        hears: 0.1,
        tracks: false,
        startled: STARTLED,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: 1.2,
            wind_up: 30,
            recover: 45,
            damage: 1,
            limbs: Attack::LIMBS,
            penetration: 0,
            hits: None,
            shots: 1,
            between: 8,
            noise: 0,
            is_muffled: false,
            holds: 0,
            reload: 0,
            pattern: [None; PATTERN],
            spray: None,
            charge: None,
            quake: None,
            stamp: None,
            current: None,
        },
    }
}

/// It always knows where the player is, and hardly moves.
fn mast() -> Kind {
    Kind {
        faction: None,
        sees: 20.0,
        tracks: true,
        hunts: 0.01,
        calls: Some(Calls {
            side: Faction::Bandits,
            within: 25.0,
            takes: TAKES,
            every: EVERY,
        }),
        ..bandit()
    }
}

/// A hall of 50 m with a wall across it, which has a way past it. The player is on one side with the machine,
/// and whoever is called on the other.
fn hall() -> Level {
    let mut level = Level::filled([40, 8, 100], Block::Air);
    level.fill([0, 0, 40], [34, 8, 41], Block::Concrete);
    // Somewhere to hide.
    level.fill([24, 0, 24], [25, 8, 34], Block::Concrete);
    level.spawn = at(8.0, 15.0);
    level
}

fn at(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z)
}

const HIDDEN: [f32; 2] = [15.0, 15.0];

fn raid(others: &[(Kind, Vec3)]) -> Raid {
    let raid = Raid::new(hall(), 1, &Loadout::default());
    let raid = raid.with_enemy_at(mast(), at(8.0, 7.0), Turn::from_degrees(180.0));
    others.iter().fold(raid, |raid, (kind, at)| {
        raid.with_enemy_at(*kind, *at, Turn::from_degrees(180.0))
    })
}

fn one(raid: &Raid, who: usize) -> Enemy {
    raid.state().enemies[who].unwrap()
}

/// Who did this, and after how many steps.
fn watch(raid: &mut Raid, steps: usize, what: Did) -> Vec<(usize, u8)> {
    let mut all = Vec::new();
    for step in 0..steps {
        for event in raid.step(&Command::default()) {
            match event {
                Event::Enemy { who, did, .. } if did == what => all.push((step, who)),
                _ => {}
            }
        }
    }
    all
}

fn is_after_somebody(raid: &Raid, who: usize) -> bool {
    matches!(one(raid, who).mood, Mood::Startled | Mood::Hunting)
}

#[test]
fn it_calls_after_a_sign_and_not_before() {
    let mut raid = raid(&[(bandit(), at(8.0, 24.0))]);
    let signs = watch(&mut raid, 60, Did::Signalled);
    assert_eq!(signs.len(), 1, "{signs:?}");
    assert_eq!(one(&raid, 0).mood, Mood::Calling);
    let left = signs[0].0 + usize::from(TAKES) - 60;
    assert_eq!(watch(&mut raid, left, Did::Called), []);
    assert!(!is_after_somebody(&raid, 1));
    assert_eq!(watch(&mut raid, 1, Did::Called), [(0, 0)]);
    assert!(is_after_somebody(&raid, 1));
}

#[test]
fn whoever_hides_in_time_is_not_betrayed() {
    let mut raid = raid(&[(bandit(), at(8.0, 24.0))]);
    watch(&mut raid, CALLED - 40, Did::Called);
    assert_eq!(one(&raid, 0).mood, Mood::Calling);
    raid.put_player(0, at(HIDDEN[0], HIDDEN[1]));
    assert_eq!(watch(&mut raid, 400, Did::Called), []);
}

#[test]
fn they_go_to_the_place_and_not_to_the_player() {
    let mut raid = raid(&[(bandit(), at(8.0, 24.0))]);
    assert_eq!(watch(&mut raid, CALLED, Did::Called).len(), 1);
    // Gone behind the wall at the very moment.
    raid.put_player(0, at(HIDDEN[0], HIDDEN[1]));
    let (mut to_place, mut to_player) = (f32::MAX, f32::MAX);
    for _ in 0..60 * 20 {
        raid.step(&Command::default());
        let there = one(&raid, 1).position;
        to_place = to_place.min((there - at(8.0, 15.0)).length());
        to_player = to_player.min((there - at(HIDDEN[0], HIDDEN[1])).length());
        if to_place < 0.3 {
            break;
        }
    }
    assert!(to_place < 0.3, "{to_place} m from the place");
    assert!(to_player > 3.0, "{to_player} m from the player");
}

#[test]
fn only_its_side_comes_and_only_from_near() {
    let raider = Kind {
        faction: Some(Faction::Raiders),
        ..bandit()
    };
    let nobodys = Kind {
        faction: None,
        ..bandit()
    };
    let others = [
        (bandit(), at(8.0, 24.0)),
        (bandit(), at(8.0, 40.0)),
        (nobodys, at(4.0, 26.0)),
        // Out of sight of the first, or they would fight.
        (raider, at(12.0, 26.0)),
    ];
    let mut raid = raid(&others);
    let called = watch(&mut raid, CALLED, Did::Called);
    assert_eq!(called.len(), 1);
    let after = [1, 2, 3, 4].map(|who| is_after_somebody(&raid, who));
    assert_eq!(after, [true, false, false, false]);
    assert_eq!(raid.state().enemies.iter().flatten().count(), 5);
}

#[test]
fn it_does_not_call_again_at_once() {
    let mut raid = raid(&[]);
    let called = watch(&mut raid, 60 * 40, Did::Called);
    assert!(called.len() > 1, "{called:?}");
    for two in called.windows(2) {
        let apart = two[1].0 - two[0].0;
        assert!(apart >= usize::from(EVERY + TAKES), "{apart}");
    }
}

/// Also if it is not the first of the players whom it sees.
#[test]
fn it_calls_to_whomever_it_sees() {
    let mut raid = raid(&[(bandit(), at(8.0, 24.0))]).with_player(&Loadout::default());
    raid.put_player(0, at(HIDDEN[0], HIDDEN[1]));
    raid.put_player(1, at(5.0, 15.0));
    let mut step = || {
        raid.step_all(&[
            Some(Command::default()),
            Some(Command::default()),
            None,
            None,
        ])
    };
    let is_call = |did| {
        matches!(
            did,
            Event::Enemy {
                did: Did::Called,
                ..
            }
        )
    };
    let calls = (0..CALLED * 3).any(|_| step().iter().any(|told| is_call(told.event)));
    assert!(calls);
    assert_eq!(one(&raid, 1).foe(), backup_sim::enemies::Foe::Player(1));
}

/// Whoever plays from elsewhere sees the sign as well.
#[test]
fn the_sign_arrives_over_a_connection() {
    let mut raid = raid(&[]);
    let (mut sends, mut hears) = (Sends::new(), Hears::new());
    let mut signs = 0;
    for _ in 0..CALLED {
        let told = raid.step_all(&[Some(Command::default()), None, None, None]);
        let step = raid.state().step;
        let heard = read_told(&write_told(step, &told)).unwrap();
        assert_eq!(heard, (step, told));
        let view = raid.view(0);
        let seen = hears.view(&sends.view(&view, 0)).unwrap();
        assert_eq!(*seen.view, view);
        let one = seen.view.enemies[0].unwrap();
        assert_eq!(one.kind().calls, mast().calls);
        signs += u16::from(one.mood == Mood::Calling);
    }
    assert_eq!(signs, TAKES);
}
