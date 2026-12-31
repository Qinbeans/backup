//! Whoever knows of the player does something about it: nobody just stands there, also not while grenades
//! lie about.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::{maps, placeholders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Mood};
use backup_sim::explosives::GRENADES;
use backup_sim::health::Armour;
use backup_sim::level::Paths;
use backup_sim::player::BODY;
use backup_sim::protocol::{Change, Command, Did, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;

const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];
/// Steps between two grenades, and how many of those the key is held.
const EVERY: u64 = 200;
const HELD: u64 = 60;

/// How long somebody did nothing although they knew of the player.
#[derive(Clone, Copy, Default)]
struct Still {
    now: u32,
    longest: u32,
    /// Whether they ran from a grenade before.
    scared: bool,
}

struct Told {
    /// The longest of all, in seconds, and that of those who ran from a grenade.
    longest: f32,
    scared: f32,
    /// How many did so for more than two seconds.
    many: usize,
    thrown: usize,
    ran: usize,
}

fn raid(map: &str, chance: u64) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let cast = Cast::of_raid(&map.raid().unwrap(), 1, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let mut loadout = Kit::default().rules().unwrap();
    loadout.grenades = placeholders::grenades_of([9; GRENADES]).unwrap();
    let raid = Raid::new(map.build(chance).unwrap(), chance, &loadout);
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

/// Whether it does something about somebody, or has to get over a hit first.
fn is_busy(before: &Enemy, now: &Enemy) -> bool {
    let is_calm = matches!(now.mood, Mood::Standing | Mood::Roaming | Mood::Dead);
    // Whoever looks out from where they lie looks about, and does so for long.
    let attacks = !matches!(now.mood, Mood::Hunting | Mood::Stalking | Mood::Ducking);
    let moves = (now.position - before.position).length() > 1e-4 || now.facing != before.facing;
    is_calm || attacks || moves || now.is_flinching() || now.is_game()
}

/// Somebody goes after them for so many seconds, and throws grenades at them.
fn go(map: &str, chance: u64, seconds: u32) -> Told {
    let mut raid = raid(map, chance);
    let mut ways = Paths::new(raid.level(), BODY);
    let mut all = std::collections::BTreeMap::<(usize, u16), Still>::new();
    let (mut thrown, mut ran) = (0, 0);
    for step in 0..u64::from(seconds * STEP_RATE) {
        raid.wear(PROOF, [Armour::default(); 3]);
        if step % 600 == 0 {
            raid.change(0, &Change::Grenades([9; GRENADES]));
        }
        let before = raid.snapshot();
        let me = before.players[0].position;
        let alive = before.enemies.iter().flatten();
        let alive = alive.filter(|one| !one.is_dead() && !one.is_game());
        let near = alive.min_by(|a, b| {
            let far = |one: &Enemy| (one.position - me).length();
            far(a).total_cmp(&far(b))
        });
        let mut command = Command::default();
        if let Some(near) = near {
            let to = near.position - me;
            let is_far = to.length() > 18.0;
            let next = ways.next(raid.level(), me, near.position);
            let way = next.filter(|_| is_far).map_or(to, |next| next - me);
            command.yaw = Turn::towards(way.x, way.z).unwrap_or_default();
            command.forward = if is_far { 1 } else { 0 };
            command.pitch = Turn::from_degrees(20.0);
            let held = step % EVERY;
            command.throw = to.length() < 40.0 && held < HELD;
            command.choose = held == HELD + 40;
        }
        for event in raid.step(&command) {
            match event {
                Event::Thrown { .. } => thrown += 1,
                Event::Enemy {
                    did: Did::Scared, ..
                } => ran += 1,
                _ => {}
            }
        }
        let now = raid.state();
        for (who, (one, was)) in now.enemies.iter().zip(&before.enemies).enumerate() {
            let (Some(one), Some(was)) = (one, was) else {
                continue;
            };
            if one.before() != was.before() {
                continue;
            }
            let still = all.entry((who, one.before())).or_default();
            still.scared |= one.is_scared();
            still.now = if is_busy(was, one) { 0 } else { still.now + 1 };
            still.longest = still.longest.max(still.now);
        }
    }
    let seconds = |steps: u32| steps as f32 / STEP_RATE as f32;
    let longest = |scared: bool| {
        let all = all.values().filter(|still| still.scared || !scared);
        seconds(all.map(|still| still.longest).max().unwrap_or(0))
    };
    Told {
        longest: longest(false),
        scared: longest(true),
        many: all.values().filter(|still| still.longest > 120).count(),
        thrown,
        ran,
    }
}

#[test]
fn nobody_stands_still_while_grenades_fly() {
    let raids: Vec<_> = ["forest", "moor"]
        .into_iter()
        .flat_map(|map| (1..=2).map(move |chance| (map, chance)))
        .collect();
    let told: Vec<_> = std::thread::scope(|scope| {
        let each = |&(map, chance): &(&'static str, u64)| scope.spawn(move || go(map, chance, 150));
        let threads: Vec<_> = raids.iter().map(each).collect();
        threads.into_iter().map(|one| one.join().unwrap()).collect()
    });
    for ((map, chance), told) in raids.iter().zip(&told) {
        println!(
            "{map} {chance}: longest {:.1} s, of those who ran {:.1} s, {} over 2 s; {} thrown, {} ran",
            told.longest, told.scared, told.many, told.thrown, told.ran
        );
    }
    for (raid, told) in raids.iter().zip(&told) {
        assert!(told.thrown > 10 && told.ran > 0, "{raid:?}");
        assert!(told.longest < 2.5, "{raid:?}: {:.1} s", told.longest);
    }
}
