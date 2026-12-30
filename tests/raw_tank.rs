//! Raw Tank, the boss of the Quarry: what stops a shot and what does not, his drill, his tank, and whether somebody alone
//! can beat him.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup::content::pack::Protection;
use backup::content::placeholders;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Kind, Mood};
use backup_sim::health::{Armour, Limb, Medicine, Region, Wound};
use backup_sim::level::{Block, Level, Paths};
use backup_sim::player::BODY;
use backup_sim::protocol::{Command, Did, Event, Harm};
use backup_sim::raid::{Boss, Place, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// As in the pack.
const MEDKIT: Medicine = Medicine {
    heals: 130,
    mends: true,
    takes: 300,
};
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

fn hall() -> Level {
    let mut level = Level::filled([60, 8, 60], Block::Air);
    level.fill([0, 0, 0], [60, 1, 60], Block::Rock);
    level.spawn = Vec3::new(15.0, 0.5, 20.0);
    level
}

fn kit(gun: &'static str, magazine: &'static str, round: &'static str) -> Kit {
    Kit {
        weapons: [Some(placeholders::new_gun(gun).unwrap()), None],
        magazines: vec![(magazine, round); 6],
        ..Kit::default()
    }
}

fn mk4() -> Kit {
    kit("weapons/mk4", "core:stanag_magazine", "core:5_56_green_tip")
}

/// The middle of what is on his back.
fn tank(one: &Enemy) -> Vec3 {
    one.position - one.ahead() * 0.45 + Vec3::new(0.0, 1.55, 0.0)
}

/// He stands so far north of the player, and looks at them or away.
fn raid(level: Level, away: f32, looks: bool) -> Raid {
    let at = level.spawn - Vec3::new(0.0, 0.0, away);
    let facing = Turn::from_degrees(if looks { 180.0 } else { 0.0 });
    let raid = Raid::new(level, 3, &mk4().rules().unwrap());
    raid.with_enemy_at(kind("raw_tank"), at, facing)
}

/// The first shot at this height of him.
fn shot(height: f32, looks: bool, wanted: impl Fn(Mood) -> bool) -> (Wound, bool) {
    let mut raid = raid(hall(), 5.0, looks);
    let mut waits = 0;
    for step in 0..STEP_RATE * 12 {
        raid.wear(PROOF, [Armour::default(); 2]);
        let now = raid.state();
        let (one, eye) = (now.enemies[0].unwrap(), now.players[0].eye());
        waits = if wanted(one.mood) { waits + 1 } else { 0 };
        let to = one.position + Vec3::new(0.0, height, 0.0) - eye;
        let flat = Vec3::new(to.x, 0.0, to.z).length();
        let events = raid.step(&Command {
            yaw: Turn::towards(to.x, to.z).unwrap(),
            pitch: Turn::towards(to.y, -flat).unwrap(),
            aiming: true,
            fire: waits > 0 && step > 30 && step % 2 == 0,
            ..Command::default()
        });
        for event in events {
            if let Event::Wounded { wound, weak, .. } = event {
                return (wound, weak);
            }
        }
    }
    panic!("he was not hit at {height}");
}

#[test]
fn the_bucket_stops_nearly_all_in_front_and_his_tank_is_weak() {
    let (front, _) = shot(1.3, true, |mood| mood == Mood::Startled);
    assert!(front.stopped > front.damage * 10, "{front:?}");
    let (back, is_weak) = shot(1.55, false, |_| true);
    assert!(is_weak && back.damage >= 80, "{back:?}");
}

#[test]
fn nothing_covers_him_while_he_drills() {
    for mood in [Mood::Bracing, Mood::Quaking] {
        let (open, _) = shot(1.3, true, |now| now == mood);
        assert!(open.damage >= 40, "{mood:?}: {open:?}");
        assert_eq!(open.limb, Limb::Torso);
    }
}

/// What a shock did: steps from the warning to it, the wounds, and whether the eye left the sights.
#[derive(Debug, Default)]
struct Shock {
    warned: u32,
    wounds: Vec<Wound>,
    shaken: bool,
}

/// The first one. `moves` is what the player does so many steps after the warning.
fn shock(level: Level, away: f32, moves: impl Fn(u32) -> Command) -> Shock {
    let mut raid = raid(level, away, true);
    let mut shock = Shock::default();
    let (mut braced, mut quaked) = (None, None);
    for step in 0..STEP_RATE * 12 {
        let since = braced.map_or(0, |braced| step - braced);
        let command = match braced {
            Some(_) => moves(since),
            None => Command {
                aiming: true,
                ..Command::default()
            },
        };
        let before = raid.state().players[0].hands.aimed();
        for event in raid.step(&command) {
            match event {
                Event::Enemy {
                    did: Did::Braced, ..
                } => braced = Some(step),
                Event::Enemy {
                    did: Did::Quaked, ..
                } => {
                    quaked.get_or_insert(step);
                    shock.warned = since;
                }
                Event::Hurt {
                    how: Harm::Quake,
                    wound,
                    ..
                } => {
                    shock.wounds.push(wound);
                    shock.shaken = before == 1.0 && raid.state().players[0].hands.aimed() < 0.2;
                }
                _ => {}
            }
        }
        if quaked.is_some_and(|quaked| step - quaked > STEP_RATE) {
            return shock;
        }
    }
    panic!("no shock from {away} m: {shock:?}");
}

fn aims(_: u32) -> Command {
    Command {
        aiming: true,
        ..Command::default()
    }
}

#[test]
fn a_shock_comes_after_a_warning_and_gets_the_legs_once() {
    for away in [3.0, 6.0] {
        let shock = shock(hall(), away, aims);
        assert!(shock.warned >= STEP_RATE, "{shock:?}");
        assert_eq!(shock.wounds.len(), 1, "{shock:?}");
        assert_eq!(shock.wounds[0].limb.region(), Region::Legs, "{shock:?}");
        assert!(shock.shaken, "{shock:?}");
    }
}

/// Aside, back out of its reach, or up in the air at the right moment.
#[test]
fn one_gets_out_of_its_way() {
    let runs = |right: i8, forward: i8| {
        move |_: u32| Command {
            right,
            forward,
            // Whoever sprints does so ahead.
            sprint: right == 0,
            yaw: Turn::from_degrees(if right == 0 { 180.0 } else { 0.0 }),
            ..Command::default()
        }
    };
    let aside = shock(hall(), 4.0, runs(1, 0));
    assert!(aside.wounds.is_empty(), "aside: {aside:?}");
    let back = shock(hall(), 6.0, runs(0, 1));
    assert!(back.wounds.is_empty(), "back: {back:?}");
    let jumps = |since: u32| Command {
        jump: since >= 80,
        ..Command::default()
    };
    let over = shock(hall(), 5.0, jumps);
    assert!(over.wounds.is_empty(), "over it: {over:?}");
}

/// He begins when somebody is on the ground before him. They get behind a wall during the warning, or up on something.
#[test]
fn walls_and_whatever_is_higher_keep_it_off() {
    let mut level = hall();
    level.fill([32, 1, 34], [40, 5, 36], Block::Concrete);
    let behind = shock(level, 6.0, |since| Command {
        right: i8::from(since < 40),
        ..Command::default()
    });
    assert!(behind.wounds.is_empty(), "{behind:?}");
    let mut level = hall();
    level.fill([32, 1, 38], [36, 2, 42], Block::Crate);
    let on_it = shock(level, 5.0, |since| Command {
        right: i8::from(since < 28),
        ..Command::default()
    });
    assert!(on_it.wounds.is_empty(), "{on_it:?}");
}

/// Steps from his warnings to his blows.
#[test]
fn without_air_he_only_strikes_and_takes_longer_for_it() {
    let takes = |shoots: bool| {
        let mut raid = raid(hall(), 3.5, !shoots);
        let (mut leaked, mut braced, mut wound_up, mut took) = (false, 0, 0, None);
        for step in 0..STEP_RATE * 40 {
            raid.wear(PROOF, [Armour::default(); 2]);
            let now = raid.state();
            let (one, eye) = (now.enemies[0].unwrap(), now.players[0].eye());
            let to = tank(&one) - eye;
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            let loaded = now.players[0]
                .hands
                .loaded(0)
                .and_then(|loaded| loaded.magazine);
            let is_empty = loaded.is_none_or(|magazine| magazine.rounds == 0);
            let is_behind = one.ahead().dot(to) > 0.0;
            let events = raid.step(&Command {
                yaw: Turn::towards(to.x, to.z).unwrap(),
                pitch: Turn::towards(to.y, -flat).unwrap(),
                fire: shoots && !leaked && !is_empty && is_behind && step % 5 == 0,
                reload: is_empty && step % 20 == 10,
                // Round and behind him.
                right: -i8::from(shoots && !leaked),
                forward: i8::from(shoots && !leaked)
                    * (i8::from(flat > 3.5) - i8::from(flat < 2.5)),
                aiming: false,
                ..Command::default()
            });
            for event in events {
                let Event::Enemy { did, .. } = event else {
                    continue;
                };
                match did {
                    Did::Leaked => leaked = true,
                    Did::Braced => braced += u32::from(leaked),
                    Did::WoundUp => wound_up = step,
                    Did::Swung if leaked == shoots => {
                        took.get_or_insert(step - wound_up);
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(leaked, shoots, "the tank");
        assert_eq!(raid.state().enemies[0].unwrap().leaks(), shoots);
        assert_eq!(braced, 0, "he drilled without air");
        took.expect("he struck")
    };
    let (whole, broken) = (takes(false), takes(true));
    assert!(broken * 10 >= whole * 13, "{whole} and {broken} steps");
}

/// Once with the fifth wave and once more with the last, each time with one of each of his guards.
#[test]
fn he_only_comes_in_the_quarry() {
    let maps = maps::open().unwrap();
    for id in ["factory", "forest", "dam", "carpathia", "moor", "quarry"] {
        let map = maps.get(maps::Id::of(id).unwrap().number()).unwrap();
        let raid = map.raid().unwrap();
        for chance in 0..10 {
            let cast = Cast::of_raid(&raid, 0, chance).unwrap();
            let his = (0..cast.most()).filter(|who| cast.npc(*who).id.starts_with("raw_tank"));
            let his: Vec<usize> = his.collect();
            if id != "quarry" {
                assert!(his.is_empty(), "{id} {chance}");
                continue;
            }
            assert_eq!(his.len(), 10, "{chance}");
            assert_eq!(his[0], cast.first_boss());
            for five in his.chunks(5) {
                assert_eq!(cast.npc(five[0]).id, ALL.0);
                let with: BTreeSet<_> =
                    five[1..].iter().map(|i| cast.npc(*i).id.as_str()).collect();
                assert_eq!(with, ALL.1.iter().copied().collect(), "one of each");
            }
        }
        assert!(id != "quarry" || raid.boss.unwrap().comes == [5, 10]);
    }
}

/// What somebody alone does about him.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    /// Keeps so many metres away and goes round him, and shoots when it does something.
    Circles(f32),
    /// Stands there and shoots.
    Stands,
    /// Meets them further off, gets out of sight when one of them takes aim, to load and to treat wounds, and
    /// never lets him come near.
    Peeks,
}

#[derive(Clone, Copy, Debug)]
struct Fight {
    won: bool,
    died: bool,
    took: f32,
    fired: u32,
    leaked: Option<f32>,
    shocks: u32,
    blows: u32,
    /// How many of those with him are dead, and what the last hit on the player was.
    guards: usize,
    last: Option<Harm>,
    /// How long he wanted to go on and did not, at most.
    stood: f32,
}

/// One of them, as each takes a while.
fn quarry() -> Level {
    static ONE: OnceLock<Level> = OnceLock::new();
    let build = || {
        let maps = maps::open().unwrap();
        let map = maps.get(maps::Id::of("quarry").unwrap().number());
        map.unwrap().build(1).unwrap()
    };
    ONE.get_or_init(build).clone()
}

/// Whom somebody meets, and those who come with them.
type Whom<'a> = (&'a str, &'a [&'a str]);
const ALONE: Whom = ("raw_tank", &[]);
const ALL: Whom = (
    "raw_tank",
    &[
        "raw_tank_guard_mk4",
        "raw_tank_guard_giselle",
        "raw_tank_guard_saba",
        "raw_tank_guard_mk7",
    ],
);

fn fight((boss, guards): Whom, chance: u64, plan: Plan, kit: &Kit) -> Fight {
    let level = quarry();
    // On the bottom of the pit.
    let middle = Vec3::new(160.0, 12.0, 160.0);
    let mut ways = Paths::new(&level, BODY);
    let raid = Raid::new(level, chance, &kit.rules().unwrap());
    // Somewhere down there, and he is in sight.
    let near = |at: &Vec3| (*at - middle).length() < 45.0 && (at.y - 12.0).abs() < 1.1;
    let places: Vec<Vec3> = ways.places().filter(near).collect();
    let from = places[(chance as usize * 7919 + 101) % places.len()];
    let up = Vec3::new(0.0, 1.6, 0.0);
    let is = kind(boss);
    let is_there = |at: &&Vec3| {
        let away = (**at - from).length();
        let is_far = plan == Plan::Peeks;
        let within = if is_far { 28.0..40.0 } else { 10.0..16.0 };
        within.contains(&away)
            && !is.body.is_stuck(raid.level(), **at)
            && (is_far || raid.level().is_seen(from + up, **at + up))
    };
    let at = *places.iter().find(is_there).unwrap();
    let beside = |at: &&Vec3, to: Vec3| (2.0..7.0).contains(&(**at - to).length());
    let around: Vec<Vec3> = places
        .iter()
        .filter(|one| beside(one, at) && (**one - from).length() > 9.0)
        .copied()
        .collect();
    let mut raid = raid.with_enemy_at(is, at, Turn::default());
    for (i, id) in guards.iter().enumerate() {
        let at = around[i * around.len() / guards.len()];
        raid = raid.with_enemy_at(kind(id), at, Turn::default());
    }
    if !guards.is_empty() {
        raid = raid.with_all_together();
    }
    raid.put_player(0, from);
    let mut result = Fight {
        won: false,
        died: false,
        took: 0.0,
        fired: 0,
        leaked: None,
        shocks: 0,
        blows: 0,
        guards: 0,
        last: None,
        stood: 0.0,
    };
    let (mut side, mut stood, mut waits, mut medkits) = (1i8, 0, 0, 3u8);
    let mut goal = from;
    for step in 0..STEP_RATE * 240 {
        let now = raid.snapshot();
        let (boss, player) = (now.enemies[0].unwrap(), now.players[0]);
        let sees = |one: &Enemy| raid.level().is_seen(player.eye(), one.middle());
        // First whoever of them is nearest of those who can be seen.
        let guards = now.enemies[1..].iter().flatten();
        result.guards = guards.clone().filter(|one| one.is_dead()).count();
        let seen = guards.filter(|one| !one.is_dead() && sees(one));
        let away = |one: &&Enemy| (one.position - player.position).length();
        let nearest = seen.min_by(|a, b| away(a).total_cmp(&away(b)));
        let one = nearest.copied().unwrap_or(boss);
        let is_boss = nearest.is_none();
        let body = boss.kind().body;
        assert!(!body.is_stuck(raid.level(), boss.position), "{chance}");
        result.took = step as f32 / STEP_RATE as f32;
        (result.won, result.died) = (boss.is_dead() && nearest.is_none(), player.health.is_dead());
        if result.won || result.died {
            break;
        }
        let loaded = player.hands.loaded(0).and_then(|loaded| loaded.magazine);
        let is_empty = loaded.is_none_or(|magazine| magazine.rounds == 0);
        // The tank if that is seen, or else his chest.
        let back =
            is_boss && one.kind().air > 0 && one.ahead().dot(player.position - one.position) < 0.0;
        let to = if back { tank(&one) } else { one.middle() } - player.eye();
        let flat = Vec3::new(to.x, 0.0, to.z).length();
        let is_seen = raid.level().is_seen(player.eye(), one.middle());
        stood = if player.velocity.length() < 0.5 {
            stood + 1
        } else {
            0
        };
        if stood > 20 {
            (side, stood) = (-side, 0);
        }
        let moves = plan == Plan::Peeks || matches!(plan, Plan::Circles(_));
        if plan == Plan::Peeks && step % 10 == 0 {
            let level = raid.level();
            let all = || now.enemies.iter().flatten().filter(|one| !one.is_dead());
            let off = |at: Vec3| (at - boss.position).length();
            let aims = |one: &Enemy| one.mood == Mood::WindingUp && one.since > 25 && sees(one);
            let is_weak =
                is_empty || player.treating.is_some() || player.health.left(Limb::Torso) < 60;
            let is_near = !boss.is_dead() && off(player.position) < 9.0;
            let hidden = |at: Vec3| all().all(|one| !level.is_seen(one.position + up, at + up));
            if is_weak || is_near || all().any(aims) {
                let good = |at: &&Vec3| {
                    let far = (**at - player.position).length();
                    far < 14.0 && (boss.is_dead() || off(**at) > 11.0) && hidden(**at)
                };
                let near = places.iter().filter(good);
                let near = near.min_by(|a, b| {
                    let far = |at: &Vec3| (*at - player.position).length();
                    far(a).total_cmp(&far(b))
                });
                goal = near
                    .copied()
                    .unwrap_or(player.position * 2.0 - boss.position);
            } else if sees(&one) {
                goal = player.position;
            } else {
                goal = one.position;
            }
        }
        let far = match plan {
            // He cannot drill any more, and is easier to get round from near.
            Plan::Circles(_) if one.leaks() => 2.0,
            Plan::Circles(far) => far,
            Plan::Stands | Plan::Peeks => flat,
        };
        if player.health.left(Limb::Torso) < 45 && medkits > 0 && player.treating.is_none() {
            medkits -= u8::from(raid.treat(MEDKIT));
        }
        let mut command = Command {
            yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
            pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
            aiming: !moves,
            // Not at the bucket.
            fire: is_seen
                && !is_empty
                && (back || !is_boss || one.kind().air == 0 || !one.is_covered() || !moves)
                && step % 14 == 0,
            reload: is_empty && step % 20 == 10,
            right: if moves { side } else { 0 },
            forward: i8::from(flat > far + 1.0) - i8::from(flat < far - 1.0),
            ..Command::default()
        };
        if plan == Plan::Peeks {
            (command.right, command.forward) = (0, 0);
            let next = ways.next(raid.level(), player.position, goal);
            let way = next.unwrap_or(goal) - player.position;
            let way = Vec3::new(way.x, 0.0, way.z);
            if way.length() > 0.15 && (goal - player.position).length() > 0.3 {
                if !is_seen || is_empty {
                    // Then they run, and look where they go.
                    command.yaw = Turn::towards(way.x, way.z).unwrap_or_default();
                    command.sprint = true;
                }
                let (sin, cos) = command.yaw.sin_cos();
                let part = |v: f32| i8::from(v > 0.38) - i8::from(v < -0.38);
                let way = way.normalized();
                command.forward = part(way.dot(Vec3::new(sin, 0.0, -cos)));
                command.right = part(way.dot(Vec3::new(cos, 0.0, sin)));
            }
        }
        for event in raid.step(&command) {
            match event {
                Event::Fired { .. } => result.fired += 1,
                Event::Hurt { how, .. } => {
                    result.last = Some(how);
                    result.shocks += u32::from(how == Harm::Quake);
                    result.blows += u32::from(how == Harm::Blow);
                }
                Event::Enemy {
                    did: Did::Leaked, ..
                } => result.leaked = Some(result.took),
                _ => {}
            }
        }
        let after = raid.state().enemies[0].unwrap();
        let goes = (after.position - boss.position).length() > 1e-4 || after.facing != boss.facing;
        let hunts = after.mood == Mood::Hunting && !after.is_flinching();
        waits = if hunts && !goes { waits + 1 } else { 0 };
        result.stood = result.stood.max(waits as f32 / STEP_RATE as f32);
    }
    result
}

#[test]
fn one_person_who_goes_round_him_wins_and_one_who_stands_there_does_not() {
    let kit = mk4();
    let all: Vec<Fight> = (0..8)
        .map(|chance| {
            fight(
                ALONE,
                chance,
                Plan::Circles([5.0, 9.0][chance as usize % 2]),
                &kit,
            )
        })
        .collect();
    let won = all.iter().filter(|fight| fight.won);
    assert!(won.clone().count() >= 5, "{all:#?}");
    assert!(won.clone().all(|fight| fight.took > 10.0), "{all:#?}");
    assert!(all.iter().all(|fight| fight.stood < 5.0), "{all:#?}");
    let stood: Vec<Fight> = (0..4)
        .map(|chance| fight(ALONE, chance, Plan::Stands, &kit))
        .collect();
    let died = stood.iter().filter(|fight| fight.died).count();
    assert!(died >= 3, "{stood:#?}");
}

/// The best that there is: the heavy helmet, and level IV plates in a carrier.
fn good_gear() -> Kit {
    let armour = |holds, rating| Armour { holds, rating };
    let none = Armour::default();
    Kit {
        magazines: vec![("core:stanag_magazine", "core:5_56_armour_piercing"); 10],
        armour: Protection {
            armour: [armour(70, 30), armour(80, 26), none, none],
            plates: [armour(150, 50); 2],
        },
        ..mk4()
    }
}

/// Twenty raids against each of them in the pit, by the same script with the same gear: it aims without a
/// mistake, goes round them, and thinks of nothing else.
#[test]
#[ignore = "only prints numbers"]
fn how_hard_each_boss_is() {
    let kit = good_gear();
    let all = [
        ALL,
        ALONE,
        ("rick", &[][..]),
        ("breaker_a", &[]),
        ("breaker_b", &[]),
        ("gunner_a", &[]),
        ("gunner_b", &[]),
    ];
    std::thread::scope(|scope| {
        for whom in all {
            let kit = &kit;
            scope.spawn(move || {
                let far = |chance| Plan::Circles([5.0, 9.0][chance as usize % 2]);
                for peeks in [false, true] {
                let plan = |chance| if peeks { Plan::Peeks } else { far(chance) };
                let fights = (0..20).map(|chance| fight(whom, chance, plan(chance), kit));
                let fights: Vec<Fight> = fights.collect();
                let won: Vec<_> = fights.iter().filter(|fight| fight.won).collect();
                let died: Vec<_> = fights.iter().filter(|fight| fight.died).collect();
                let mean = |all: &[&Fight]| all.iter().map(|f| f.took).sum::<f32>() / all.len().max(1) as f32;
                let by = [Harm::Shot, Harm::Blow, Harm::Quake].map(|how| died.iter().filter(|f| f.last == Some(how)).count());
                let guards = fights.iter().map(|f| f.guards).sum::<usize>() as f32 / 20.0;
                println!(
                    "{} with {}, {}: won {} in {:.0} s, died {} after {:.0} s, {guards:.1} guards, by {by:?}",
                    whom.0, whom.1.len(), if peeks { "peeks" } else { "goes round" },
                    won.len(), mean(&won), died.len(), mean(&died)
                );
                }
            });
        }
    });
}

/// Whoever runs in and around them is dead soon, and whoever uses cover, takes their time and stays out of his way
/// can win, though not each time.
#[test]
fn with_his_guards_he_is_beaten_from_cover_or_not_at_all() {
    let kit = good_gear();
    let rushes = (0..6).map(|chance| fight(ALL, chance, Plan::Circles(9.0), &kit));
    assert!(rushes.clone().all(|fight| !fight.won), "{rushes:#?}");
    let mut peeks = (0..20).map(|chance| fight(ALL, chance, Plan::Peeks, &kit));
    assert!(peeks.any(|fight| fight.won), "nobody can");
}

/// They come with him, out of the same place, and go where he goes.
#[test]
fn his_guards_come_and_stay_with_him() {
    let kinds = std::iter::once(kind(ALL.0)).chain(ALL.1.iter().map(|id| kind(id)));
    let boss = Boss::new(kinds.collect(), vec![1], Place::Anywhere);
    let mut raid = Raid::new(quarry(), 5, &good_gear().rules().unwrap())
        .with_waves(vec![Wave::at_once(Vec::new())])
        .with_boss(boss);
    let mut far = Vec::new();
    for step in 0..STEP_RATE * 60 {
        raid.wear(PROOF, [Armour::default(); 2]);
        raid.step(&Command::default());
        let state = raid.state();
        let all: Vec<Enemy> = state.enemies.iter().flatten().copied().collect();
        if all.len() < 5 {
            assert!(step < STEP_RATE * 6, "{} of them came", all.len());
            continue;
        }
        for one in &all[1..] {
            let away = (one.position - all[0].position).length();
            assert!(!far.is_empty() || away < 12.0, "{away} m from him at first");
            assert!(away < 45.0, "{away} m from him after {step} steps");
            far.push(away);
        }
    }
    let mean = far.iter().sum::<f32>() / far.len() as f32;
    assert!(mean < 20.0, "{mean} m on average");
}
