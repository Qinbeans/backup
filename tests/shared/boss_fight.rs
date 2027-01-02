//! A fight of one player against any boss with their guards on a map, by a script: to compare how hard they are.
//! Whoever tests a boss takes this with `#[path = "shared/boss_fight.rs"] mod boss_fight;`.
#![allow(dead_code, reason = "not every test uses all of it")]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup::content::pack::Protection;
use backup::content::placeholders;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Kind, Mood, Serves};
use backup_sim::health::{Armour, Limb, Medicine};
use backup_sim::level::{Level, Paths};
use backup_sim::player::BODY;
use backup_sim::protocol::{By, Command, Did, Event, Harm};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// As in the pack.
const MEDKIT: Medicine = Medicine {
    heals: 130,
    mends: true,
    takes: 300,
};
const UP: Vec3 = Vec3::new(0.0, 1.6, 0.0);
/// From when a launcher is raised until its round has come down, in steps.
const LANDS: u32 = STEP_RATE * 4;

/// A boss, by the id in the pack, those who guard them, and the map that is theirs.
#[derive(Clone, Copy, Debug)]
pub struct Whom {
    pub map: &'static str,
    pub boss: &'static str,
    pub guards: &'static [&'static str],
    /// How far from the player they begin, in metres. The first is for whoever stands there or goes round them, and
    /// then they are in sight, and the second for whoever fights from cover.
    pub away: [[f32; 2]; 2],
}

/// The usual distances.
pub const AWAY: [[f32; 2]; 2] = [[10.0, 16.0], [28.0, 40.0]];

pub fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

pub fn kit(gun: &'static str, magazine: &'static str, round: &'static str) -> Kit {
    Kit {
        weapons: [Some(placeholders::new_gun(gun).unwrap()), None],
        magazines: vec![(magazine, round); 6],
        ..Kit::default()
    }
}

pub fn mk4() -> Kit {
    kit("weapons/mk4", "core:stanag_magazine", "core:5_56_green_tip")
}

/// The middle of his back, and of what is on it.
pub fn back(one: &Enemy) -> Vec3 {
    one.position - one.ahead() * 0.45 + Vec3::new(0.0, 1.55, 0.0)
}

/// Whether shots at the front of it are lost.
fn hides(one: &Enemy) -> bool {
    let kind = one.kind();
    let mut parts = kind.boxes.iter();
    kind.air > 0 || parts.any(|part| part.serves == Serves::Cover)
}

/// What somebody alone does about him.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    /// Keeps so many metres away and goes round him, and shoots when it does something.
    Circles(f32),
    /// Stands there and shoots.
    Stands,
    /// Meets them further off, gets out of sight when one of them takes aim, to load and to treat wounds, and
    /// never lets him come near.
    Peeks,
}

#[derive(Clone, Copy, Debug)]
pub struct Fight {
    pub won: bool,
    pub died: bool,
    pub took: f32,
    pub fired: u32,
    pub leaked: Option<f32>,
    pub shocks: u32,
    pub blows: u32,
    /// How many of those with the boss are dead, what the last hit on the player was, and whether it was one of
    /// the boss.
    pub guards: usize,
    pub last: Option<Harm>,
    pub by_boss: bool,
    /// How long the boss wanted to go on and did not, at most.
    pub stood: f32,
    /// How often the boss knelt down out of sight, and how often that came to anything.
    pub knelt: u32,
    pub mended: u32,
}

/// A map as it is with the first seed, one of each, as each takes a while.
pub fn level(map: &str) -> Level {
    static ALL: OnceLock<Mutex<BTreeMap<String, Arc<OnceLock<Level>>>>> = OnceLock::new();
    let one = {
        let mut all = ALL.get_or_init(Mutex::default).lock().unwrap();
        all.entry(map.to_owned()).or_default().clone()
    };
    let build = || {
        let maps = maps::open().unwrap();
        let map = maps.get(maps::Id::of(map).unwrap().number());
        map.unwrap().build(1).unwrap()
    };
    one.get_or_init(build).clone()
}

/// Where they fight: on the bottom of the pit, in the turbine hall, in the camp, or anywhere on the map.
fn is_there(map: &str, level: &Level, at: Vec3) -> bool {
    let middle = Vec3::new(160.0, 12.0, 160.0);
    let hall = Vec3::new(63.5, 3.5, 36.0);
    match (map, level.guarded) {
        ("quarry", _) => (at - middle).length() < 45.0 && (at.y - middle.y).abs() < 1.1,
        ("dam", _) => (at - hall).length() < 22.0 && at.z > 31.0 && at.z < 41.0,
        (_, Some((camp, _))) => (at - camp).length() < 60.0,
        _ => true,
    }
}

/// The best that there is: the heavy helmet, and level IV plates in a carrier.
pub fn good_gear() -> Kit {
    let armour = |holds, rating| Armour { holds, rating };
    let none = Armour::default();
    Kit {
        magazines: vec![("core:stanag_magazine", "core:5_56_armour_piercing"); 10],
        armour: Protection {
            armour: [armour(70, 30), armour(80, 26), none, none],
            plates: [armour(150, 50), armour(150, 50), Default::default()],
        },
        ..mk4()
    }
}

/// One raid, which ends after four minutes.
pub fn fight(whom: &Whom, chance: u64, plan: Plan, kit: &Kit) -> Fight {
    let level = level(whom.map);
    let mut ways = Paths::new(&level, BODY);
    let raid = Raid::new(level, chance, &kit.rules().unwrap());
    let within = |at: &Vec3| is_there(whom.map, raid.level(), *at);
    let places: Vec<Vec3> = ways.places().filter(within).collect();
    let is = kind(whom.boss);
    let is_far = plan == Plan::Peeks;
    // By chance, and always the same for the same one.
    let from = |i: usize| (chance as usize * 7919 + 101 + i * 1301) % places.len();
    let [least, most] = whom.away[usize::from(is_far)];
    let boss_from = |from: Vec3| {
        let fits = |at: &&Vec3| {
            (least..most).contains(&(**at - from).length())
                && (is_far || raid.level().is_seen(from + UP, **at + UP))
                && (raid.level().guarded.is_none() || raid.level().is_guarded(**at))
                && (at.y - from.y).abs() < 8.0
                && !is.body.is_stuck(raid.level(), **at)
        };
        let begins = (chance as usize * 104_729) % places.len();
        let mut all = places[begins..].iter().chain(&places[..begins]);
        all.find(fits).copied()
    };
    let mut starts = (0..200).map(|i| places[from(i)]);
    let (from, at) = starts
        .find_map(|from| Some((from, boss_from(from)?)))
        .expect("nowhere on the map");
    let beside = |one: &&Vec3| {
        (2.0..7.0).contains(&(**one - at).length())
            && (one.y - at.y).abs() < 2.0
            && (**one - from).length() > 9.0
    };
    let around: Vec<Vec3> = places.iter().filter(beside).copied().collect();
    let mut raid = raid.with_enemy_at(is, at, Turn::default());
    for (i, id) in whom.guards.iter().enumerate() {
        let at = around[i * around.len() / whom.guards.len()];
        raid = raid.with_enemy_at(kind(id), at, Turn::default());
    }
    let mut raid = raid.with_all_together();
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
        by_boss: false,
        stood: 0.0,
        knelt: 0,
        mended: 0,
    };
    let (mut side, mut stood, mut waits, mut medkits) = (1i8, 0, 0, 3u8);
    let mut goal = from;
    // Where something may come down, and until when.
    let mut lobbed: Option<(Vec3, u32)> = None;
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
        (result.won, result.died) = (
            now.enemies.iter().flatten().all(Enemy::is_dead),
            player.health.is_dead(),
        );
        if result.won || result.died {
            break;
        }
        let loaded = player.hands.loaded(0).and_then(|loaded| loaded.magazine);
        let is_empty = loaded.is_none_or(|magazine| magazine.rounds == 0);
        // His back if that is seen, or else his chest.
        let is_behind =
            is_boss && hides(&one) && one.ahead().dot(player.position - one.position) < 0.0;
        let to = if is_behind { back(&one) } else { one.middle() } - player.eye();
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
            let aims = |one: &Enemy| {
                let raises = matches!(one.mood, Mood::WindingUp | Mood::Levelling);
                raises && one.since > 25 && sees(one)
            };
            let lobs = |one: &Enemy| {
                let launches = one.kind().wits.launches;
                one.mood == Mood::Levelling && launches.is_some_and(|own| !own.is_flat)
            };
            lobbed = lobbed.filter(|(_, until)| step < *until);
            if lobbed.is_none() && all().any(lobs) {
                lobbed = Some((player.position, step + LANDS));
            }
            let is_safe = |at: Vec3| lobbed.is_none_or(|(there, _)| (at - there).length() > 7.0);
            let is_weak =
                is_empty || player.treating.is_some() || player.health.left(Limb::Torso) < 60;
            let is_near = !boss.is_dead() && off(player.position) < 9.0;
            let hidden = |at: Vec3| all().all(|one| !level.is_seen(one.position + UP, at + UP));
            if is_weak || is_near || !is_safe(player.position) || all().any(aims) {
                let far = |at: &Vec3| (*at - player.position).length();
                let good = |at: &&Vec3| far(at) < 14.0 && (boss.is_dead() || off(**at) > 11.0);
                let mut near: Vec<&Vec3> = places.iter().filter(good).collect();
                near.sort_by(|a, b| far(a).total_cmp(&far(b)));
                // The nearest where none of them sees somebody.
                goal = near
                    .into_iter()
                    .find(|at| hidden(**at) && is_safe(**at))
                    .copied()
                    .unwrap_or(player.position * 2.0 - boss.position);
            } else if sees(&one) {
                goal = player.position;
            } else {
                goal = one.position;
            }
        }
        let far = match plan {
            // No current comes any more, and he is easier to get round from near.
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
                && (is_behind || !is_boss || !hides(&one) || !one.is_covered() || !moves)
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
                Event::Hurt { how, by, .. } => {
                    result.by_boss = matches!(by, By::Enemy(0));
                    result.last = Some(how);
                    result.shocks += u32::from(how == Harm::Quake);
                    result.blows += u32::from(how == Harm::Blow);
                }
                Event::Enemy {
                    did: Did::Leaked, ..
                } => result.leaked = Some(result.took),
                Event::Enemy {
                    who: 0,
                    did: Did::Knelt,
                    ..
                } => result.knelt += 1,
                _ => {}
            }
        }
        let after = raid.state().enemies[0].unwrap();
        let left = |one: &Enemy| one.health.left(Limb::Torso);
        result.mended += u32::from(left(&after) > left(&boss));
        let goes = (after.position - boss.position).length() > 1e-4 || after.facing != boss.facing;
        let hunts = after.mood == Mood::Hunting && !after.is_flinching();
        waits = if hunts && !goes { waits + 1 } else { 0 };
        result.stood = result.stood.max(waits as f32 / STEP_RATE as f32);
    }
    result
}

/// How twenty raids ended.
#[derive(Clone, Debug)]
pub struct Measure {
    pub won: usize,
    pub died: usize,
    /// The one in the middle, in seconds.
    pub wins_after: f32,
    pub dies_after: f32,
    /// How many died of the boss, and not of a guard.
    pub by_boss: usize,
    /// How many of the guards were dead in the end, on average.
    pub guards: f32,
    /// How often a boss knelt down, and how often that came to anything, in all of them.
    pub knelt: u32,
    pub mended: u32,
}

pub const RAIDS: u64 = 20;

/// Twenty raids by the same script with the same gear. It aims without a mistake, and thinks of nothing else.
pub fn measure(whom: &Whom, plan: Plan, kit: &Kit) -> Measure {
    let fights: Vec<Fight> = (0..RAIDS)
        .map(|chance| fight(whom, chance, plan, kit))
        .collect();
    let middle = |is: fn(&Fight) -> bool| {
        let mut all: Vec<f32> = fights
            .iter()
            .filter(|one| is(one))
            .map(|one| one.took)
            .collect();
        all.sort_by(f32::total_cmp);
        all.get(all.len() / 2).copied().unwrap_or(f32::NAN)
    };
    let count = |is: fn(&Fight) -> bool| fights.iter().filter(|one| is(one)).count();
    let one = Measure {
        won: count(|one| one.won),
        died: count(|one| one.died),
        wins_after: middle(|one| one.won),
        dies_after: middle(|one| one.died),
        by_boss: count(|one| one.died && one.by_boss),
        guards: fights.iter().map(|one| one.guards).sum::<usize>() as f32 / RAIDS as f32,
        knelt: fights.iter().map(|one| one.knelt).sum(),
        mended: fights.iter().map(|one| one.mended).sum(),
    };
    println!(
        "{} on {} with {} guards, {plan:?}: won {} after {:.0} s, died {} after {:.0} s, {} of the boss, {:.1} guards dead, knelt {}, mended {}",
        whom.boss,
        whom.map,
        whom.guards.len(),
        one.won,
        one.wins_after,
        one.died,
        one.dies_after,
        one.by_boss,
        one.guards,
        one.knelt,
        one.mended
    );
    one
}

/// Both scripts for each of them, side by side, or only for the one that BOSS names.
pub fn measure_all(all: &[Whom]) {
    let kit = good_gear();
    std::thread::scope(|scope| {
        let named = std::env::var("BOSS").ok();
        let is_meant = |whom: &&Whom| named.as_ref().is_none_or(|named| named == whom.boss);
        for whom in all.iter().filter(is_meant) {
            for plan in [Plan::Stands, Plan::Peeks] {
                let kit = &kit;
                scope.spawn(move || measure(whom, plan, kit));
            }
        }
    });
}
