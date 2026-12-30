//! Launchers: how they are loaded, where their rounds go off, and enemies who have one.

use backup_sim::enemies::Launches;
use backup_sim::explosives::{Bursting, Explosive};
use backup_sim::player::{Begins, Loading, Magazine, Mixed, Mode, Recoil, Round, Weapon};

use super::*;

pub const HE: Round = Round {
    kind: 3,
    pellets: 1,
    pattern: [0; 2],
    damage: 80,
    penetration: 10,
    kick: 100,
    speed: 76,
    noise: 30,
    muffled: false,
    slows: 0,
    traces: [0; 2],
    bursts: Some(Bursting {
        burst: Burst {
            damage: 130,
            wide: 40,
            splinters: Splinters {
                count: 300,
                damage: 30,
                penetration: 12,
                reach: 130,
            },
        },
        wakes: 11,
    }),
};
/// Six rounds: five in the drum beside the one before the barrel.
pub const DRUM: Weapon = Weapon {
    aim_steps: 20,
    draw: 20,
    stow: 20,
    magazine: Magazine {
        kind: 3,
        holds: 5,
        rounds: 6,
        round: 3,
        mixed: Mixed::NONE,
        change: 100,
        raise: 100,
        id: None,
    },
    loading: Loading::Shells { each: 60, pump: 0 },
    selector: [Some(Mode::Semi), None, None, None],
    between_shots: 24,
    recoil: Recoil {
        up: 0,
        side: 0,
        recover: 10,
    },
    spread: [0; 2],
    rounds: [Some(HE), None, None, None, None],
    check: 30,
    settings: 1,
    ranges: 1,
    finds: 0,
    seen: 100,
    grip: 0,
    barrel: 0,
    is_whole: true,
    fold: None,
    again: None,
    canted: None,
    magnifier: None,
    swing: None,
    grams: 5900,
};
const SINGLE: Weapon = Weapon {
    magazine: Magazine {
        holds: 0,
        rounds: 1,
        ..DRUM.magazine
    },
    ..DRUM
};
const FIRE: Command = Command {
    fire: true,
    ..NOTHING
};

pub fn armed(weapons: [Option<Weapon>; 2], under: Option<Weapon>, loose: u16) -> Loadout {
    let mut loadout = Loadout {
        weapons,
        under: [under, None],
        begins: [Begins::Full; 2],
        ..Loadout::default()
    };
    loadout.shells[3] = loose;
    loadout
}

/// Pull, let go and wait. Returns how many shots there were.
fn shoot(raid: &mut Raid, times: u32) -> usize {
    let mut shots = 0;
    for _ in 0..times {
        let mut events = go(raid, FIRE, 2);
        events.extend(go(raid, NOTHING, 28));
        let is_shot = |event: &&Event| matches!(event, Event::Fired { .. });
        shots += events.iter().filter(is_shot).count();
        let empties = events.iter().any(|event| matches!(event, Event::Ejected));
        assert!(!empties, "what was fired stays in the drum");
    }
    shots
}

#[test]
fn a_drum_has_six_and_is_loaded_one_by_one() {
    let mut raid = Raid::new(field(), 1, &armed([Some(DRUM), None], None, 9));
    go(&mut raid, NOTHING, 30);
    assert_eq!(shoot(&mut raid, 8), 6);
    let reload = Command {
        reload: true,
        ..NOTHING
    };
    go(&mut raid, reload, 3);
    go(&mut raid, NOTHING, 61);
    let loaded = |raid: &Raid| {
        let hands = raid.snapshot().players[0].hands;
        let own = hands.loaded(0).unwrap();
        let rounds = own.magazine.unwrap().rounds;
        (own.chambered, rounds, hands.shells(3))
    };
    assert_eq!(loaded(&raid), (true, 0, 8), "the first is ready at once");
    go(&mut raid, NOTHING, 400);
    assert_eq!(loaded(&raid), (true, 5, 3));
}

#[test]
fn a_single_barrel_holds_one() {
    let mut raid = Raid::new(field(), 1, &armed([Some(SINGLE), None], None, 2));
    go(&mut raid, NOTHING, 30);
    assert_eq!(shoot(&mut raid, 3), 1);
    let reload = Command {
        reload: true,
        ..NOTHING
    };
    go(&mut raid, reload, 3);
    go(&mut raid, NOTHING, 200);
    let hands = raid.snapshot().players[0].hands;
    assert_eq!(hands.shells(3), 1, "and takes no second");
    assert_eq!(shoot(&mut raid, 3), 1);
}

/// It takes one of the loose rounds with it, which counts as one of those until it is fired.
#[test]
fn one_key_goes_to_the_launcher_under_a_gun_and_back() {
    let rifle = Weapon {
        rounds: [
            Some(Round {
                bursts: None,
                kind: 1,
                ..HE
            }),
            None,
            None,
            None,
            None,
        ],
        ..DRUM
    };
    let mut raid = Raid::new(field(), 1, &armed([Some(rifle), None], Some(SINGLE), 2));
    let under = Command {
        under: true,
        ..NOTHING
    };
    go(&mut raid, NOTHING, 30);
    let hands = |raid: &Raid| raid.snapshot().players[0].hands;
    assert_eq!(
        (hands(&raid).shells(3), hands(&raid).is_under()),
        (2, false)
    );
    go(&mut raid, under, 2);
    go(&mut raid, NOTHING, 30);
    assert!(hands(&raid).is_under());
    assert_eq!(shoot(&mut raid, 1), 1);
    assert_eq!(hands(&raid).shells(3), 1);
    go(&mut raid, under, 2);
    go(&mut raid, NOTHING, 20);
    assert!(!hands(&raid).is_under());
    let without = armed([Some(rifle), None], None, 2);
    let mut raid = Raid::new(field(), 1, &without);
    go(&mut raid, NOTHING, 30);
    let events = go(&mut raid, under, 2);
    let why = Why::NoLauncher;
    assert!(events.contains(&Event::Refused { why }), "{events:?}");
}

fn where_it_ends(near: i32, pitch: Turn) -> Option<Vec3> {
    let mut level = field();
    level.fill(
        [40, 1, 60 - near * 2 - 1],
        [80, 20, 60 - near * 2],
        Block::Concrete,
    );
    let mut raid = Raid::new(level, 1, &armed([Some(DRUM), None], None, 0));
    go(&mut raid, NOTHING, 30);
    let mut events = go(&mut raid, Command { pitch, ..FIRE }, 2);
    events.extend(go(&mut raid, NOTHING, 500));
    assert!(raid.snapshot().live.iter().all(Option::is_none));
    events.into_iter().find_map(|event| match event {
        Event::Exploded { at, .. } => Some(at),
        _ => None,
    })
}

#[test]
fn a_round_only_goes_off_after_some_metres() {
    assert_eq!(where_it_ends(8, Turn(0)), None);
    let at = where_it_ends(20, Turn(0)).expect("it goes off");
    assert!((at.z - 10.0).abs() < 0.2, "{at:?}");
}

fn launcher(is_flat: bool, backs_off: bool) -> Kind {
    walker(Wits {
        evades: true,
        throws: None,
        launches: Some(Launches {
            round: HE,
            carries: 3,
            is_flat,
            from: 14.0,
            to: 50.0,
            wind_up: 90,
            waits: 200,
            backs_off,
        }),
    })
}

/// Returns when it was heard to raise it and when it went off, and what whoever does this has lost.
fn under_fire(kind: Kind, does: Command) -> (Vec<[u32; 2]>, u32) {
    let at = Vec3::new(30.0, 0.5, 6.0);
    let mut raid = Raid::new(field(), 5, &with([0; 3])).with_enemy_at(kind, at, Turn(0x8000));
    let whole = left(&raid);
    let (mut raised, mut all) = (0, Vec::new());
    for step in 0..320 {
        let command = if raised > 0 { does } else { NOTHING };
        for event in raid.step(&command) {
            match event {
                Event::Enemy {
                    did: Did::Levelled, ..
                } => raised = step,
                Event::Exploded { what, by, .. } => {
                    assert_eq!((what, by), (Explosive::Round(3), By::Enemy(0)));
                    all.push([raised, step]);
                }
                _ => {}
            }
        }
        if all.len() == 1 {
            break;
        }
    }
    (all, whole - left(&raid))
}

fn left(raid: &Raid) -> u32 {
    let health = raid.snapshot().players[0].health;
    Limb::ALL
        .iter()
        .map(|&limb| u32::from(health.left(limb)))
        .sum()
}

#[test]
fn an_enemy_fires_one_after_a_warning_and_whoever_runs_gets_away() {
    let run = Command {
        right: 1,
        sprint: true,
        ..NOTHING
    };
    for is_flat in [false, true] {
        let kind = Kind {
            hunts: 0.01,
            ..launcher(is_flat, false)
        };
        let (stays, runs) = (under_fire(kind, NOTHING), under_fire(kind, run));
        println!("flat {is_flat}: stays {stays:?}, runs {runs:?}");
        let [raised, burst] = stays.0[0];
        assert!(burst - raised >= 90 + 18, "{stays:?}");
        assert!(stays.1 > 60 && runs.1 * 4 < stays.1, "{stays:?} {runs:?}");
    }
}

/// What flies straight at somebody would hit them, and what comes down from above does not.
#[test]
fn an_enemy_fires_none_through_one_of_its_own() {
    for is_flat in [false, true] {
        let still = |kind| Kind {
            hunts: 0.01,
            ..kind
        };
        let own = still(walker(Wits::default()));
        let mut raid = Raid::new(field(), 5, &with([0; 3]))
            .with_enemy_at(
                still(launcher(is_flat, false)),
                Vec3::new(30.0, 0.5, 6.0),
                Turn(0x8000),
            )
            .with_enemy_at(own, Vec3::new(30.0, 0.5, 12.0), Turn(0x8000));
        let fires = (0..320).any(|_| {
            let events = raid.step(&NOTHING);
            events.into_iter().any(|event| {
                matches!(
                    event,
                    Event::Enemy {
                        who: 0,
                        did: Did::Launched,
                        ..
                    }
                )
            })
        });
        assert_eq!(fires, !is_flat);
    }
}

/// It has nothing to do there with a launcher, so it gets away, or comes with what else it has.
#[test]
fn an_enemy_fires_none_at_somebody_who_is_near() {
    for backs_off in [false, true] {
        let at = Vec3::new(30.0, 0.5, 22.0);
        let kind = Kind {
            hunts: 2.0,
            ..launcher(false, backs_off)
        };
        let mut raid = Raid::new(field(), 5, &with([0; 3])).with_enemy_at(kind, at, Turn(0x8000));
        let mut far = 8.0;
        for _ in 0..600 {
            // Then there is nobody left to get away from.
            if raid.is_over() {
                break;
            }
            for event in raid.step(&NOTHING) {
                let is = matches!(
                    event,
                    Event::Enemy {
                        did: Did::Levelled,
                        ..
                    }
                );
                assert!(!is || far > 13.5, "from {far}");
            }
            let now = raid.snapshot();
            let one = now.enemies[0].unwrap();
            far = (one.position - now.players[0].position).length();
        }
        assert_eq!(far > 12.0, backs_off, "{far}");
    }
}

/// The same seed and the same commands are the same raid, down to the last splinter.
#[test]
fn the_same_happens_twice() {
    let run = || {
        let at = Vec3::new(30.0, 0.5, 6.0);
        let loadout = armed([Some(DRUM), None], None, 9);
        let raid = Raid::new(field(), 7, &loadout);
        let mut raid = raid.with_enemy_at(launcher(false, true), at, Turn(0x8000));
        shoot(&mut raid, 6);
        go(&mut raid, NOTHING, 400);
        raid.snapshot().checksum()
    };
    assert_eq!(run(), run());
}

/// Somebody, a wall behind them, and nothing at all in the sky.
#[test]
fn a_range_finder_measures_whoever_and_whatever_is_there() {
    let finder = Weapon { finds: 600, ..DRUM };
    let mut level = field();
    level.has_sky = true;
    level.fill([0, 1, 10], [120, 24, 11], Block::Concrete);
    let sees = |enemy: Option<f32>, up: f32| {
        let mut raid = Raid::new(level.clone(), 5, &armed([Some(finder), None], None, 6));
        if let Some(away) = enemy {
            let at = Vec3::new(30.0, 0.5, 30.0 - away);
            raid = raid.with_enemy_at(target(), at, Turn(0x8000));
        }
        let aims = Command {
            aiming: true,
            pitch: Turn::from_degrees(up),
            ..NOTHING
        };
        go(&mut raid, aims, 60);
        let hands = raid.snapshot().players[0].hands;
        (hands.range().unwrap(), hands.is_lost())
    };
    // The wall is 24.5 metres away.
    let wall = sees(None, 0.0);
    assert!(matches!(wall, (24 | 25, false)), "{wall:?}");
    assert_eq!(sees(Some(12.0), 0.0), (12, false));
    assert!(matches!(sees(Some(12.0), 12.0), (25, false)), "over them");
    assert_eq!(sees(Some(12.0), 60.0), (50, true));
}
