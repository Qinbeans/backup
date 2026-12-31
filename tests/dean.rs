//! Dean on the moor: that he is always there, that nobody but a player brings him down, and how he hunts.

#[path = "shared/boss_fight.rs"]
mod boss_fight;

use std::sync::Mutex;

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::pack::Protection;
use backup::content::{maps, placeholders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Kind, Mood};
use backup_sim::health::{Armour, Limb, Medicine};
use backup_sim::level::{Level, Paths};
use backup_sim::player::{BODY, Posture};
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::{Boss, Place, Raid};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// Nothing gets through this, for whoever has to see all of it.
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];
const MEDKIT: Medicine = Medicine {
    heals: 130,
    mends: true,
    takes: 300,
};
const UP: Vec3 = Vec3::new(0.0, 1.6, 0.0);

fn level(chance: u64) -> Level {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("moor").unwrap().number()).unwrap();
    map.build(chance).unwrap()
}

/// The whole raid, as it comes from the pack.
fn moor(chance: u64) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("moor").unwrap().number()).unwrap();
    let cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(level(chance), chance, &Kit::default().rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

fn dean(raid: &Raid) -> Option<Enemy> {
    let mut all = raid.state().enemies.iter().flatten();
    all.find(|one| one.lurks()).copied()
}

/// He and somebody with this, and nobody else.
fn alone(chance: u64, kit: &Kit) -> Raid {
    let raid = Raid::new(level(chance % 4), chance, &kit.rules().unwrap());
    raid.with_boss(Boss::new(vec![kind("dean")], vec![0], Place::Anywhere))
}

#[test]
fn he_is_there_from_the_first_second_and_never_near_the_player() {
    for chance in 0..8 {
        let mut raid = moor(chance);
        raid.step(&Command::default());
        let all = raid.state().enemies.iter().flatten();
        assert_eq!(all.filter(|one| one.lurks()).count(), 1, "{chance}");
        let player = raid.state().players[0].position;
        let away = (dean(&raid).unwrap().position - player).length();
        println!("{chance}: {away} m");
        assert!(away > 280.0, "{chance}: {away} m");
    }
}

/// What somebody alone does about him.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    /// Goes from place to place, stops at each, and stands and shoots back.
    Stands,
    /// Gets out of sight when his glass glints or a shot falls, treats wounds there, and then goes after him.
    Covers,
}

fn flat(way: Vec3) -> Vec3 {
    Vec3::new(way.x, 0.0, way.z)
}

#[derive(Clone, Debug, Default)]
struct Hunt {
    won: bool,
    died: bool,
    took: f32,
    /// When his first shot fell, from how far, and what was left of a healthy player's chest after it.
    first: Option<(f32, f32)>,
    shots: u32,
    hits: u32,
    /// How often he let them see him before a shot, and whether they ever did before they died.
    seen: bool,
    left: u16,
    /// After each shot: when nobody near the player could see him any more, in seconds, how far he had got after ten,
    /// and for how long of those he was seen in all.
    gone: Vec<(f32, f32, f32)>,
    /// How long he stood where he wanted to go on, at most, in seconds, and his fastest.
    stood: f32,
    fastest: f32,
}

/// The same gear as that by which the other bosses are measured.
fn good_gear() -> Kit {
    let armour = |holds, rating| Armour { holds, rating };
    let none = Armour::default();
    Kit {
        weapons: [Some(placeholders::new_gun("weapons/mk4").unwrap()), None],
        magazines: vec![("core:stanag_magazine", "core:5_56_armour_piercing"); 10],
        armour: Protection {
            armour: [armour(70, 30), armour(80, 26), none, none],
            plates: [armour(150, 50), armour(150, 50), Default::default()],
        },
        ..Kit::default()
    }
}

fn hunt(chance: u64, plan: Plan, kit: &Kit, most: u32) -> Hunt {
    let mut raid = alone(chance, kit);
    let mut ways = Paths::new(raid.level(), BODY);
    let places = raid.level().arrivals.places.clone();
    let mut result = Hunt::default();
    let (mut goal, mut stops, mut medkits) = (None, 0, 3u8);
    // Where he was seen last and when, and until when they stay hidden.
    let (mut known, mut hides) = (None::<(Vec3, u32)>, 0);
    // His last shot: when, from where, to whom, when he was out of sight from around there, and how long he was not.
    let mut shot = None::<(u32, Vec3, Vec3, Option<u32>, u32)>;
    let mut stood = 0;
    for step in 0..STEP_RATE * most {
        let now = raid.snapshot();
        let (Some(he), player) = (dean(&raid), now.players[0]) else {
            break;
        };
        result.took = step as f32 / STEP_RATE as f32;
        (result.won, result.died) = (he.is_dead(), player.health.is_dead());
        if result.won || result.died {
            break;
        }
        let away = (he.position - player.position).length();
        let open = raid.level().is_seen(player.eye(), he.middle());
        let aims = he.mood == Mood::WindingUp && he.since > 75;
        // His glass glints, he has just shot, or he is near and somebody looks for him.
        let shows = aims || he.since_shot < 60 || away < 70.0;
        if open && shows {
            known = Some((he.position, step));
            result.seen = true;
        }
        let is_known = known.is_some_and(|(_, when)| step - when < STEP_RATE * 5);
        let loaded = player.hands.loaded(0).and_then(|loaded| loaded.magazine);
        let is_empty = loaded.is_none_or(|magazine| magazine.rounds == 0);
        let is_weak = player.health.left(Limb::Torso) < 65;
        if is_weak && medkits > 0 && player.treating.is_none() && (plan == Plan::Stands || !open) {
            medkits -= u8::from(raid.treat(MEDKIT));
        }
        if plan == Plan::Covers && open && (aims || he.since_shot < 30) && step >= hides {
            let from = he.position + UP;
            let near = (0..60u64).filter_map(|i| {
                let mut rng = backup_sim::utils::rng::Rng::new(u64::from(step) << 8 | i);
                ways.anywhere_near(player.position, 22.0, &mut rng)
            });
            let near = near.filter(|at| !raid.level().is_seen(*at + UP, from));
            let far = |at: &Vec3| (*at - player.position).length();
            goal = near.min_by(|a, b| far(a).total_cmp(&far(b))).or(goal);
            hides = step + STEP_RATE * 9;
        }
        let is_there = goal.is_none_or(|at: Vec3| (at - player.position).length() < 2.5);
        let is_hiding = plan == Plan::Covers && step < hides;
        if is_there && !is_hiding {
            let after_him = known.filter(|_| plan == Plan::Covers);
            goal = match after_him {
                Some((at, _)) => {
                    known = None;
                    ways.stands(at, 4.0)
                }
                // As long as it takes to search something.
                None if stops > STEP_RATE * 20 => {
                    stops = 0;
                    let any = (chance as usize * 31 + step as usize) * 13 + 7;
                    Some(places[any % places.len()])
                }
                None => {
                    stops += 1;
                    goal
                }
            };
        }
        let mut command = Command::default();
        let shoots = open && is_known && !(is_hiding && !is_there);
        if shoots {
            let to = he.middle() - player.eye();
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            command.yaw = Turn::towards(to.x, to.z).unwrap_or_default();
            command.pitch = Turn::towards(to.y, -flat).unwrap_or_default();
            command.aiming = true;
            command.fire = !is_empty && step % 14 == 0;
        } else if !is_there {
            let to = goal.unwrap_or(player.position);
            let next = ways.next(raid.level(), player.position, to).unwrap_or(to) - player.position;
            command.yaw = Turn::towards(next.x, next.z).unwrap_or_default();
            command.forward = 1;
            command.sprint = is_hiding || step % 900 < 400;
        } else if is_hiding {
            command.posture = Posture::Crouching;
        }
        command.reload = is_empty && step % 20 == 10;
        let whole = player.health.is_whole();
        if let Some((when, from, to, out, seen)) = &mut shot {
            let around = [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)];
            let mut eyes = around
                .iter()
                .map(|(x, z)| *to + UP + Vec3::new(*x, 0.0, *z));
            let see = |eye: Vec3| {
                let parts = [he.middle(), he.position + UP];
                parts.iter().any(|at| raid.level().is_seen(eye, *at))
            };
            match eyes.any(see) {
                true => *seen += 1,
                false => {
                    out.get_or_insert(step);
                }
            }
            if step - *when == STEP_RATE * 10 {
                let seconds = |steps: u32| steps as f32 / STEP_RATE as f32;
                let took = seconds(out.unwrap_or(step) - *when);
                result
                    .gone
                    .push((took, (he.position - *from).length(), seconds(*seen)));
                shot = None;
            }
        }
        for event in raid.step(&command) {
            match event {
                Event::Enemy {
                    did: Did::Fired, ..
                } => {
                    shot = Some((step, he.position, player.position, None, 0));
                    result.shots += 1;
                    result.first.get_or_insert((result.took, away));
                }
                Event::Hurt { .. } => {
                    result.hits += 1;
                    let health = raid.state().players[0].health;
                    assert!(
                        !whole || !health.is_dead(),
                        "{chance}: dead by the first one"
                    );
                }
                _ => {}
            }
        }
        let after = dean(&raid).unwrap();
        let goes = flat(after.position - he.position).length();
        if std::env::var("TRACE").is_ok()
            && (he.since_shot < 600 && step % 30 == 0
                || after.mood != he.mood
                || after.health.left != he.health.left
                || step % 600 == 0)
        {
            println!(
                "{:6.1} {:?} -> {:?} away {away:.0} open {open} limbs {:?} player at {:.0?} {:.1} m/s, hp {}",
                result.took,
                he.mood,
                after.mood,
                after.health.left,
                player.position,
                player.velocity.length(),
                player.health.left(Limb::Torso)
            );
        }
        result.fastest = result.fastest.max(goes * STEP_RATE as f32);
        let waits = after.mood == Mood::Hunting && he.facing == after.facing && goes < 0.001;
        stood = if waits { stood + 1 } else { 0 };
        result.stood = result.stood.max(stood as f32 / STEP_RATE as f32);
        result.left = dean(&raid).map_or(0, |he| he.health.left(Limb::Torso));
    }
    result
}

fn median(all: impl Iterator<Item = f32>) -> f32 {
    let mut all: Vec<f32> = all.collect();
    all.sort_by(f32::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(f32::NAN)
}

/// By the script for all bosses, which begins right before him: as if somebody had found him already.
#[test]
#[ignore = "only prints numbers"]
fn how_hard_he_is_once_found() {
    boss_fight::measure_all(&[boss_fight::Whom {
        map: "moor",
        boss: "dean",
        guards: &[],
        away: boss_fight::AWAY,
    }]);
}

/// Twenty raids against him alone with each plan, and he begins where he is on the map.
#[test]
#[ignore = "only prints numbers"]
fn how_hard_he_is() {
    let kit = good_gear();
    for plan in [Plan::Stands, Plan::Covers] {
        let (next, all) = (Mutex::new(0..20u64), Mutex::new(Vec::new()));
        std::thread::scope(|scope| {
            for _ in 0..5 {
                scope.spawn(|| {
                    loop {
                        let one = next.lock().unwrap().next();
                        let Some(chance) = one else { break };
                        let one = hunt(chance, plan, &kit, 1200);
                        all.lock().unwrap().push((chance, one));
                    }
                });
            }
        });
        let mut all = all.into_inner().unwrap();
        all.sort_by_key(|(chance, _)| *chance);
        for (chance, one) in &all {
            let Hunt {
                won,
                died,
                took,
                first,
                shots,
                hits,
                left,
                gone,
                stood,
                fastest,
                ..
            } = one;
            println!(
                "{chance:2} won {won} died {died} {took:.0} s, first {first:.0?}, {hits}/{shots}, left {left}, stood {stood:.1}, {fastest:.1} m/s, gone {gone:.1?}"
            );
        }
        let all: Vec<Hunt> = all.into_iter().map(|(_, one)| one).collect();
        let count = |is: fn(&Hunt) -> bool| all.iter().filter(|one| is(one)).count();
        let first = |i: usize| {
            let all = all.iter().filter_map(|one| one.first);
            median(all.map(move |(when, far)| [when, far][i]))
        };
        let took = |is: fn(&Hunt) -> bool| median(all.iter().filter(|one| is(one)).map(|h| h.took));
        let sum = |of: fn(&Hunt) -> u32| all.iter().map(of).sum::<u32>();
        println!(
            "{plan:?}: won {} in {:.0} s, died {} after {:.0} s, {} of those never saw him; first shot after {:.0} s from {:.0} m; {} of {} shots hit",
            count(|h| h.won),
            took(|h| h.won),
            count(|h| h.died),
            took(|h| h.died),
            count(|h| h.died && !h.seen),
            first(0),
            first(1),
            sum(|h| h.hits),
            sum(|h| h.shots),
        );
        let gone = || all.iter().flat_map(|one| &one.gone);
        let within = |most: f32| gone().filter(|(when, ..)| *when <= most).count();
        println!(
            "  of {} shots gone within 1.5 s {}, within 2.5 s {}, median {:.1} s; after 10 s {:.0} m away, 60 m or more {}; seen for {:.1} of 10 s",
            gone().count(),
            within(1.5),
            within(2.5),
            median(gone().map(|one| one.0)),
            median(gone().map(|one| one.1)),
            gone().filter(|one| one.1 >= 60.0).count(),
            median(gone().map(|one| one.2)),
        );
    }
}

#[test]
#[ignore = "only prints what he does"]
fn how_one_goes() {
    let chance = std::env::var("SEED").map_or(9, |one| one.parse().unwrap());
    println!("{:?}", hunt(chance, Plan::Stands, &good_gear(), 900));
}

/// Ten minutes among a crowd who are all after him, and a player who does nothing.
#[test]
fn nobody_but_a_player_brings_him_down() {
    let raid = alone(3, &Kit::default());
    let he = dean(&raid).unwrap();
    let mut raid = Raid::new(level(3), 3, &Kit::default().rules().unwrap());
    raid = raid.with_enemy_at(kind("dean"), he.position, Turn::default());
    let ways = Paths::new(raid.level(), he.kind().body);
    let mut rng = backup_sim::utils::rng::Rng::new(5);
    for i in 0..12 {
        let id = ["raider_a", "bandit_b", "elite_raider_mk7"][i % 3];
        let at = ways.anywhere_near(he.position, 25.0, &mut rng).unwrap();
        raid = raid.with_enemy_at(kind(id), at, Turn::default());
    }
    let (mut hurt, mut killed) = (0, 0);
    let mut least = [u16::MAX; 2];
    for step in 0..STEP_RATE * 600 {
        raid.wear(PROOF, [Armour::default(); 3]);
        if step % (STEP_RATE * 3) == 0 {
            // However well he gets away from them, he is right among them again.
            let mut others = raid.state().enemies[1..].iter().flatten();
            let other = others.rfind(|one| !one.is_dead());
            if let Some(at) = other.and_then(|one| ways.anywhere_near(one.position, 9.0, &mut rng))
            {
                raid.put_enemy(0, at);
            }
        }
        for event in raid.step(&Command::default()) {
            if let Event::Crossfire { who, by, wound, .. } = event {
                hurt += u32::from(who == 0);
                killed += u32::from(by == 0 && wound.killed);
            }
        }
        let he = raid.state().enemies[0].unwrap();
        assert!(!he.is_dead());
        for (least, limb) in least.iter_mut().zip([Limb::Head, Limb::Torso]) {
            *least = (*least).min(he.health.left(limb));
        }
    }
    println!("hit {hurt} times, down to {least:?}, and has killed {killed}");
    assert!(hurt > 10 && killed > 3);
}
