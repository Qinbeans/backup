//! Grenades, what goes off, and what that does to whom.

mod launchers;

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, HitBox, HitBoxes, Kind, Mood, Tactics, Throws, Wits};
use backup_sim::explosives::{Burst, GRENADES, Grenade, Grenades, Splinters};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::party::MOST_PLAYERS;
use backup_sim::player::{Loadout, Posture};
use backup_sim::protocol::{By, Command, Did, Event, Harm, Why};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;
use backup_sim::wire::{Hears, Sends};

const FRAG: Grenade = Grenade {
    kind: 0,
    burst: Burst {
        damage: 110,
        wide: 35,
        splinters: Splinters {
            count: 400,
            damage: 34,
            penetration: 14,
            reach: 180,
        },
    },
    fuse: 270,
    wakes: 0,
    speed: 190,
};
const BLAST: Grenade = Grenade {
    kind: 1,
    burst: Burst {
        damage: 200,
        wide: 50,
        splinters: Splinters {
            count: 0,
            damage: 0,
            penetration: 0,
            reach: 0,
        },
    },
    ..FRAG
};
const IMPACT: Grenade = Grenade {
    kind: 2,
    fuse: 220,
    wakes: 60,
    ..FRAG
};

const THROW: Command = Command {
    throw: true,
    ..NOTHING
};
const NOTHING: Command = Command {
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
    under: false,
    throw: false,
    choose: false,
    light: false,
    goggles: false,
    weapon: 0,
};

/// Open ground, 60 metres to each side, with somebody in the middle of it.
fn field() -> Level {
    let mut level = Level::filled([120, 24, 120], Block::Air);
    level.fill([0, 0, 0], [120, 1, 120], Block::Concrete);
    level.spawn = Vec3::new(30.0, 0.5, 30.0);
    level
}

fn with(left: [u8; 3]) -> Loadout {
    let mut kinds = [None; GRENADES];
    let mut all = [0; GRENADES];
    for (i, grenade) in [FRAG, BLAST, IMPACT].into_iter().enumerate() {
        (kinds[i], all[i]) = (Some(grenade), left[i]);
    }
    Loadout {
        grenades: Grenades::new(kinds, all),
        ..Loadout::default()
    }
}

/// Somebody who only stands there.
fn target() -> Kind {
    let part = |limb, x: f32, low: f32, high: f32| {
        let (from, to) = (x - 0.1, x + 0.1);
        HitBox::new(limb, Vec3::new(from, low, -0.12), Vec3::new(to, high, 0.12))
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
        health: Health::new([9000; 6], [Armour::default(); 4]),
        air: 0,
        roams: 0.0,
        hunts: 0.0,
        keeps: 0,
        turns: 0,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: u16::MAX,
        sees: 0.0,
        sees_in_dark: false,
        hears: 0.0,
        tracks: false,
        startled: 30,
        flees: None,
        stalks: None,
        calls: None,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: 0.1,
            wind_up: 40,
            recover: 45,
            damage: 1,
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

/// Hold the command for so many steps.
fn go(raid: &mut Raid, command: Command, steps: u32) -> Vec<Event> {
    (0..steps).flat_map(|_| raid.step(&command)).collect()
}

fn burst(events: &[Event]) -> Option<Vec3> {
    events.iter().find_map(|event| match event {
        Event::Exploded { at, .. } => Some(*at),
        _ => None,
    })
}

/// Throw one and wait until it has gone off. Returns where, and what happened.
fn throw(raid: &mut Raid, command: Command, held: u32) -> (Vec3, Vec<Event>) {
    let thrown = Command {
        throw: true,
        ..command
    };
    let mut events = go(raid, thrown, held);
    events.extend(go(raid, command, 420));
    (burst(&events).expect("it goes off"), events)
}

/// Look down at one's feet, or up.
fn pitched(degrees: f32) -> Command {
    Command {
        pitch: Turn::from_degrees(degrees),
        ..NOTHING
    }
}

/// What somebody with this body has lost.
fn lost(raid: &Raid, who: usize) -> u32 {
    let one = raid.snapshot().enemies[who].unwrap();
    let whole = one.kind().health.left.iter().map(|left| u32::from(*left));
    let left: u32 = one.health.left.iter().map(|left| u32::from(*left)).sum();
    whole.sum::<u32>() - left
}

/// Have one of these cooked until it goes off in the hand, somewhere else than whoever holds it: put
/// them away in time. Returns what each target lost.
fn beside(level: Level, grenade: usize, kinds: &[Kind], far: &[Vec3]) -> Vec<u32> {
    let mut left = [0; 3];
    left[grenade] = 1;
    let at = level.spawn;
    let mut raid = Raid::new(level, 7, &with(left));
    for (kind, away) in kinds.iter().zip(far) {
        raid = raid.with_enemy_at(*kind, at + *away, Turn(0));
    }
    // At one's feet, and gently.
    let (there, _) = throw(&mut raid, pitched(-85.0), 5);
    assert!((there - at).length() < 1.6, "{there:?}");
    (0..kinds.len()).map(|who| lost(&raid, who)).collect()
}

#[test]
fn a_tap_throws_it_gently_and_a_held_key_far() {
    let away = |held| {
        let mut raid = Raid::new(field(), 1, &with([1, 0, 0]));
        let (at, events) = throw(&mut raid, pitched(15.0), held);
        let kinds: Vec<_> = (events.iter())
            .filter(|e| matches!(e, Event::Pinned { .. } | Event::Thrown { .. }))
            .collect();
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert_eq!(raid.snapshot().players[0].grenades.left(0), 0);
        (at - Vec3::new(30.0, 0.5, 30.0)).length()
    };
    let (gently, far) = (away(4), away(80));
    assert!((3.0..13.0).contains(&gently), "{gently}");
    assert!((25.0..45.0).contains(&far), "{far}");
}

#[test]
fn it_hurts_less_further_out_and_not_at_all_far_away() {
    let far = [2.0, 4.0, 8.0, 14.0, 25.0].map(|z| Vec3::new(0.0, 0.0, -z));
    // Each alone, or one would stand before the next.
    let lost = far.map(|far| beside(field(), 0, &[target()], &[far])[0]);
    println!("frag: {lost:?}");
    assert!(lost[0] > lost[1] && lost[1] > lost[2], "{lost:?}");
    assert!(lost[2] > 0 && lost[4] == 0, "{lost:?}");
    let blast = far.map(|far| beside(field(), 1, &[target()], &[far])[0]);
    println!("blast: {blast:?}");
    assert!(blast[0] > blast[1] && blast[1] > 0, "{blast:?}");
    assert_eq!(blast[2..], [0; 3], "it does not get far");
}

#[test]
fn a_wall_and_somebody_else_give_cover() {
    let there = Vec3::new(0.0, 0.0, -4.0);
    let mut walled = field();
    walled.fill([50, 1, 55], [70, 6, 56], Block::Concrete);
    for grenade in [0, 1] {
        let open = beside(field(), grenade, &[target()], &[there])[0];
        let behind = beside(walled.clone(), grenade, &[target()], &[there])[0];
        assert!(open > 0 && behind == 0, "{grenade}: {open} {behind}");
    }
    // A low one covers the legs, and not the head.
    let mut low = field();
    low.fill([50, 1, 55], [70, 3, 56], Block::Crate);
    let half = beside(low, 1, &[target()], &[there])[0];
    let open = beside(field(), 1, &[target()], &[there])[0];
    assert!(half <= open, "{half} {open}");
    let near = there * 0.5;
    let both = beside(field(), 0, &[target(), target()], &[near, there]);
    let alone = beside(field(), 0, &[target()], &[there])[0];
    assert!(both[1] < alone, "{both:?} {alone}");
}

#[test]
fn a_blast_is_worse_in_a_small_room() {
    let there = Vec3::new(0.0, 0.0, -2.0);
    let mut room = field();
    room.fill([54, 1, 54], [67, 7, 67], Block::Concrete);
    room.fill([55, 1, 55], [66, 6, 66], Block::Air);
    let open = beside(field(), 1, &[target()], &[there])[0];
    let inside = beside(room, 1, &[target()], &[there])[0];
    assert!(inside > open * 5 / 4, "{inside} {open}");
}

#[test]
fn armour_counts_as_against_shots() {
    let there = Vec3::new(0.0, 0.0, -3.0);
    let worn = |rating| {
        let armour = Armour {
            holds: 5000,
            rating,
        };
        Kind {
            health: Health::new([9000; 6], [armour; 4]),
            ..target()
        }
    };
    let [bare, soft, hard] =
        [target(), worn(5), worn(30)].map(|kind| beside(field(), 0, &[kind], &[there])[0]);
    println!("bare {bare}, soft {soft}, hard {hard}");
    assert!(bare > soft && soft > hard, "{bare} {soft} {hard}");
    assert!(hard < bare / 4, "only what the blast does is left");
    // Of a blast it takes a part, whatever it is rated.
    let [bare, hard] = [target(), worn(50)].map(|kind| beside(field(), 1, &[kind], &[there])[0]);
    assert!(hard > bare / 3 && hard < bare, "{bare} {hard}");
}

#[test]
fn whoever_throws_it_is_hurt_too_and_so_are_friends() {
    let loadout = with([1, 0, 0]);
    let mut raid = Raid::new(field(), 3, &loadout).with_player(&loadout);
    let near = raid.snapshot().players[0].position + Vec3::new(1.5, 0.0, -1.0);
    raid.put_player(1, near);
    let mut told = Vec::new();
    for step in 0..460 {
        let command = Command {
            throw: step < 5,
            ..pitched(-80.0)
        };
        let mut commands = [None; MOST_PLAYERS];
        (commands[0], commands[1]) = (Some(command), Some(NOTHING));
        told.extend(raid.step_all(&commands));
    }
    for who in [0, 1] {
        let by_the_first = |event: &Event| {
            matches!(
                event,
                Event::Hurt {
                    by: By::Player(0),
                    how: Harm::Blast | Harm::Splinter,
                    ..
                }
            )
        };
        let mut own = told.iter().filter(|told| told.who == Some(who));
        assert!(own.any(|told| by_the_first(&told.event)), "{who}");
        assert!(raid.snapshot().players[who].health.is_dead(), "{who}");
    }
}

/// A friend gets to know of all of it over the wire: how it is held and thrown, far or not, how it flies
/// and that it goes off, but not how many are left.
#[test]
fn a_friend_sees_a_throw_from_the_pin_to_the_bang() {
    for (held, is_far) in [(6, false), (60, true)] {
        let loadout = with([2, 0, 0]);
        let mut raid = Raid::new(field(), 3, &loadout).with_player(&loadout);
        let (mut sends, mut hears) = (Sends::new(), Hears::new());
        let (mut arms, mut flown, mut told) = (Vec::new(), 0, Vec::new());
        for step in 1..=500 {
            let throws = Command {
                throw: step <= held,
                ..NOTHING
            };
            let all = raid.step_all(&[Some(throws), Some(NOTHING), None, None]);
            told.extend(all.iter().filter(|one| raid.is_for(1, one)).copied());
            let seen = hears.view(&sends.view(&raid.view(1), step)).unwrap();
            let theirs = |raid: &backup_sim::protocol::Snapshot| raid.players[0].grenades;
            let (there, here) = (theirs(&seen.view), theirs(raid.state()));
            assert_eq!(there.throwing(), here.throwing(), "step {step}");
            assert_eq!(there.left(0), 0);
            arms.extend(there.throwing());
            flown += u32::from(seen.view.live.iter().any(Option::is_some));
        }
        assert!(arms.iter().any(|one| one.is_held() && one.is_pulled()));
        assert!(
            arms.iter()
                .any(|one| !one.is_held() && one.is_far == is_far)
        );
        assert!(flown > 200, "{flown}");
        let is_told = |what: fn(&Event) -> bool| told.iter().any(|one| what(&one.event));
        assert!(is_told(|event| matches!(event, Event::Pinned { .. })));
        assert!(is_told(|event| matches!(event, Event::Thrown { .. })));
        assert!(is_told(|event| matches!(event, Event::Exploded { .. })));
    }
}

#[test]
fn an_impact_grenade_goes_off_where_it_lands() {
    let mut raid = Raid::new(field(), 1, &with([0, 0, 1]));
    let mut events = go(
        &mut raid,
        Command {
            throw: true,
            ..pitched(25.0)
        },
        80,
    );
    let mut steps = 0;
    while burst(&events).is_none() {
        events = raid.step(&pitched(25.0));
        steps += 1;
        assert!(steps < 400);
    }
    let bounced = events.iter().any(|e| matches!(e, Event::Bounced { .. }));
    assert!(!bounced && steps > 60, "{steps}");
    assert!(steps < u32::from(IMPACT.fuse), "{steps}");
    // Right at one's feet it is not armed yet, and only goes off by its fuse.
    let mut raid = Raid::new(field(), 1, &with([0, 0, 1]));
    let (at, events) = throw(&mut raid, pitched(-80.0), 4);
    assert!(events.iter().any(|e| matches!(e, Event::Bounced { .. })));
    assert!((at - Vec3::new(30.0, 0.5, 30.0)).length() < 3.0);
}

#[test]
fn it_can_be_cooked_and_too_long_is_too_long() {
    let cook = Command {
        fire: true,
        ..THROW
    };
    let until = |cooks: u32| {
        let mut raid = Raid::new(field(), 1, &with([1, 0, 0]));
        go(&mut raid, THROW, 60);
        let cooked = go(&mut raid, cook, 1);
        assert!(cooked.contains(&Event::Cooks { kind: 0 }));
        go(&mut raid, THROW, cooks);
        for step in 1..500 {
            if burst(&raid.step(&pitched(30.0))).is_some() {
                return (step, raid);
            }
        }
        panic!("it never goes off");
    };
    let (short, _) = until(150);
    let (long, _) = until(5);
    assert_eq!(long - short, 145);
    let mut raid = Raid::new(field(), 1, &with([1, 0, 0]));
    go(&mut raid, THROW, 60);
    go(&mut raid, cook, 1);
    let events = go(&mut raid, THROW, 280);
    assert!(burst(&events).is_some());
    assert!(raid.is_over(), "nobody lives through that");
}

#[test]
fn the_pin_can_go_back_in() {
    let mut raid = Raid::new(field(), 1, &with([1, 0, 0]));
    go(&mut raid, THROW, 60);
    let aim = Command {
        aiming: true,
        ..THROW
    };
    assert!(raid.step(&aim).contains(&Event::Unpinned { kind: 0 }));
    let events = go(&mut raid, NOTHING, 400);
    assert!(burst(&events).is_none());
    assert_eq!(raid.snapshot().players[0].grenades.left(0), 1);
}

#[test]
fn another_kind_can_be_chosen_and_without_any_it_is_said() {
    let mut raid = Raid::new(field(), 1, &with([1, 0, 2]));
    let choose = Command {
        choose: true,
        ..NOTHING
    };
    let events = go(&mut raid, choose, 10);
    assert_eq!(events, [Event::GrenadeChosen { kind: 2, left: 2 }]);
    go(&mut raid, NOTHING, 1);
    let events = go(&mut raid, choose, 1);
    assert_eq!(events, [Event::GrenadeChosen { kind: 0, left: 1 }]);
    let mut raid = Raid::new(field(), 1, &with([0; 3]));
    let events = go(&mut raid, THROW, 20);
    let why = Why::NoGrenades;
    assert_eq!(events, [Event::Refused { why }]);
}

/// Bouncing off everything that there is, over and over.
#[test]
fn the_same_throws_give_the_same_raid() {
    let play = || {
        let level = backup_sim::level::rooms::test_room(3);
        let mut raid = Raid::new(level, 9, &with([3, 3, 3]));
        for i in 0..4u8 {
            let at = Vec3::new(3.0 + f32::from(i) * 3.0, 0.5, 3.0);
            raid = raid.with_enemy_at(target(), at, Turn(0));
        }
        let mut sums = Vec::new();
        for step in 0..3000u32 {
            let command = Command {
                throw: step % 90 < 60,
                choose: step % 180 == 0,
                yaw: Turn((step * 97) as u16),
                pitch: Turn::from_degrees(10.0),
                right: 1,
                ..NOTHING
            };
            raid.step(&command);
            sums.push(raid.snapshot().checksum());
        }
        (sums, (0..4).map(|who| lost(&raid, who)).sum::<u32>())
    };
    let first = play();
    assert_eq!(first, play());
    assert!(first.1 > 0);
}

/// Somebody who comes after the player.
fn walker(wits: Wits) -> Kind {
    Kind {
        hunts: 2.4,
        roams: 1.0,
        turns: 900,
        sees: 40.0,
        hears: 10.0,
        tracks: true,
        startled: 1,
        health: Health::new([35, 80, 30, 30, 35, 35], [Armour::default(); 4]),
        wits,
        ..target()
    }
}

#[test]
fn an_enemy_runs_from_one_and_most_get_away() {
    let mut level = field();
    // Something to get behind.
    level.fill([54, 1, 36], [58, 5, 37], Block::Concrete);
    level.fill([64, 1, 36], [68, 5, 37], Block::Concrete);
    let hurt = |evades| {
        let wits = Wits {
            evades,
            throws: None,
            launches: None,
            ..Wits::default()
        };
        let mut raid = Raid::new(level.clone(), 5, &with([1, 0, 0])).with_enemy_at(
            walker(wits),
            Vec3::new(30.0, 0.5, 14.0),
            Turn(0x8000),
        );
        let (at, events) = throw(&mut raid, pitched(20.0), 6);
        let scared = events.iter().any(|event| {
            matches!(
                event,
                Event::Enemy {
                    did: Did::Scared,
                    ..
                }
            )
        });
        let who = raid.snapshot().enemies[0].unwrap();
        println!("{at:?} {:?} {:?}", who.position, who.mood);
        assert_eq!(scared, evades, "{at:?}");
        lost(&raid, 0)
    };
    let (stays, runs) = (hurt(false), hurt(true));
    println!("stays {stays}, runs {runs}");
    assert!(runs < stays, "{runs} {stays}");
}

/// Whoever was down on a knee gets up to run.
#[test]
fn nobody_runs_from_one_on_their_knee() {
    let wits = Wits {
        evades: true,
        kneels: true,
        tactics: Tactics::Expert,
        ..Wits::default()
    };
    let mut kind = walker(wits);
    (kind.attack.hits, kind.attack.reach) = (Some(10), 30.0);
    let mut knelt = 0;
    for seed in 0..8 {
        let raid = Raid::new(field(), seed, &with([1, 0, 0]));
        let at = Vec3::new(30.0, 0.5, 14.0);
        let mut raid = raid.with_enemy_at(kind, at, Turn(0x8000));
        // Not before they are down to shoot.
        for _ in 0..STEP_RATE * 10 {
            go(&mut raid, NOTHING, 1);
            if raid.snapshot().enemies[0].unwrap().kneels() {
                break;
            }
        }
        go(
            &mut raid,
            Command {
                throw: true,
                ..pitched(20.0)
            },
            6,
        );
        for _ in 0..STEP_RATE * 6 {
            let before = raid.snapshot().enemies[0].unwrap();
            go(&mut raid, NOTHING, 1);
            let now = raid.snapshot().enemies[0].unwrap();
            knelt += u32::from(now.kneels());
            let went = (now.position - before.position).length() * STEP_RATE as f32;
            assert!(
                went < 1.5 || !now.kneels() || now.is_dead(),
                "{seed}: {went}"
            );
        }
    }
    assert!(knelt > 0);
}

fn thrower() -> Kind {
    walker(Wits {
        evades: true,
        throws: Some(Throws {
            grenade: FRAG,
            carries: 1,
            from: 8.0,
            to: 28.0,
            after: STEP_RATE as u16 * 4,
            wind_up: 80,
            every: 30,
            percent: 50,
        }),
        launches: None,
        ..Wits::default()
    })
}

/// Nobody can come nearer than the wall that somebody hides behind.
#[test]
fn whoever_hides_for_long_has_one_thrown_at_them_with_a_warning() {
    let mut level = field();
    level.fill([0, 1, 50], [120, 7, 51], Block::Concrete);
    let kind = Kind {
        hunts: 0.01,
        ..thrower()
    };
    let at = Vec3::new(30.0, 0.5, 12.0);
    let mut raid = Raid::new(level, 5, &with([0; 3])).with_enemy_at(kind, at, Turn(0x8000));
    let mut when = [None; 3];
    let mut spot = None;
    for step in 0..3000u32 {
        for event in raid.step(&NOTHING) {
            let place = match event {
                Event::Enemy {
                    did: Did::Pinned, ..
                } => 0,
                Event::Enemy {
                    did: Did::Threw, ..
                } => 1,
                Event::Exploded { at, by, .. } => {
                    assert_eq!(by, By::Enemy(0));
                    spot = Some(at);
                    2
                }
                _ => continue,
            };
            assert_eq!(when[place], None, "it had only one");
            when[place] = Some(step);
        }
    }
    let [pinned, threw, burst] = when.map(|when| when.expect("it happens"));
    assert!(pinned >= STEP_RATE * 4, "{pinned}");
    assert_eq!(threw - pinned, 80);
    assert!(burst - threw > STEP_RATE * 2, "there is time to run");
    let away = (spot.unwrap() - raid.snapshot().players[0].position).length();
    assert!(away < 6.0, "{away}");
    assert_eq!(raid.snapshot().enemies[0].unwrap().grenades(), 0);
}

#[test]
fn whoever_dies_with_the_pin_out_drops_it() {
    let mut raid = Raid::new(field(), 1, &with([1, 0, 0]));
    go(&mut raid, THROW, 60);
    raid = raid.with_hurt(Limb::Torso, 0);
    let events = go(&mut raid, THROW, 5);
    assert!(events.is_empty() && raid.is_over());
    assert!(raid.snapshot().live.iter().any(Option::is_some));
    assert_ne!(Mood::Throwing, Mood::Hunting);
}

/// Steps in a row in which somebody who saw the player neither moved, turned nor attacked.
fn longest_still(raid: &mut Raid, steps: u32) -> u32 {
    let (mut now, mut longest) = (0, 0);
    for _ in 0..steps {
        let before = raid.snapshot().enemies[0].unwrap();
        raid.step(&NOTHING);
        let after = raid.snapshot().enemies[0].unwrap();
        let is_same = after.position == before.position
            && after.facing == before.facing
            && matches!(after.mood, Mood::Hunting | Mood::Ducking);
        now = if is_same && !after.is_dead() {
            now + 1
        } else {
            0
        };
        longest = longest.max(now);
    }
    longest
}

#[test]
fn whoever_got_away_from_one_does_not_just_stand_there() {
    let wits = Wits {
        evades: true,
        ..Wits::default()
    };
    let mut level = field();
    // Something to get behind.
    level.fill([54, 1, 20], [66, 5, 21], Block::Concrete);
    for (x, z) in [(30.0, 12.0), (30.0, 9.0), (28.0, 7.0), (33.0, 5.0)] {
        let at = Vec3::new(x, 0.5, z);
        let mut raid = Raid::new(level.clone(), 5, &with([1, 0, 0])).with_enemy_at(
            walker(wits),
            at,
            Turn(0x8000),
        );
        let tap = Command {
            throw: true,
            ..pitched(20.0)
        };
        go(&mut raid, tap, 6);
        let longest = longest_still(&mut raid, 420);
        println!("{x} {z}: {longest}");
        assert!(longest < 125, "it did nothing for {longest} steps");
    }
}

/// How far one rolls on this, and how often it is heard on the way.
fn rolls_on(block: Block) -> (f32, usize) {
    let mut level = field();
    level.fill([0, 0, 0], [120, 1, 120], block);
    let mut raid = Raid::new(level, 1, &with([1, 0, 0]));
    let (at, events) = throw(&mut raid, pitched(5.0), 6);
    let mut speeds = events.iter().filter_map(|event| match event {
        Event::Rolled { speed, surface, .. } => {
            assert_eq!(*surface, block.surface());
            Some(*speed)
        }
        _ => None,
    });
    let first = speeds.next().unwrap_or(0.0);
    let rest: Vec<_> = speeds.collect();
    assert!(rest.iter().all(|speed| *speed <= first));
    let start = Vec3::new(30.0, 0.5, 30.0);
    ((at - start).length(), rest.len())
}

#[test]
fn it_rolls_further_on_concrete_than_on_soil() {
    let (hard, soft) = (rolls_on(Block::Concrete), rolls_on(Block::Grass));
    println!("concrete {hard:?}, grass {soft:?}");
    assert!(hard.0 > soft.0 + 1.0 && hard.1 > 8 && soft.1 * 2 < hard.1);
}
