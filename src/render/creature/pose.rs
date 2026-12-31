//! Which clip shows what an enemy does.

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::enemies::{Enemy, Mood};

use crate::content::models::Shape;
use crate::content::pack::Npc;
use crate::render::body::POSES;

/// How much slower a stagger is than a flinch.
const STAGGER: f32 = 4.0;

/// What not everybody has.
const SEARCH: &str = "search";

const THROW: &str = "throw";
const MEND: &str = "mend";
/// For whoever knows how to fight: head down from one place to the next, and on one knee. And for whoever
/// does not.
const SPRINT: &str = "sprint";
const DUCK: &str = "duck";
const KNEEL_AIM: &str = "kneel_aim";
const KNEEL_SHOOT: &str = "kneel_shoot";
const FUMBLE: &str = "fumble";
/// So many seconds after a shot the gun is down again on one knee.
const LOWERS: f32 = 0.8;
/// How far down somebody is on one knee whom a hit makes flinch there, in seconds of that clip.
const SHRINKS: f32 = 0.2;
/// How somebody stops who ran somebody down, if there is more to it than after a blow.
pub const RAMMED: &str = "rammed";
/// The shoulder down, to ram somebody.
const LOWER: &str = "lower";

const CLIPS: [&str; 6] = ["stand", "walk", "run", "startled", "hurt", "die"];

/// Whether a model has all that its npc does.
pub fn check(shape: &Shape, npc: &Npc) -> Result<()> {
    let attack: &[&str] = match (npc.shoots(), npc.sprays()) {
        _ if npc.is_game() => &["alert"],
        (true, _) => &["aim", "shoot"],
        (_, true) => &["wind_up", "spray", "swing"],
        _ => &["wind_up", "swing"],
    };
    let charge: &[&str] = match npc.charges() {
        // Whoever lobs braces for that.
        true if npc.lobs() => &[LOWER, "charge", "dazed"],
        true => &["brace", "charge", "dazed"],
        false => &[],
    };
    let lobs: &[&str] = match npc.lobs() {
        true => &["brace", "lob"],
        false => &[],
    };
    let quakes: &[&str] = match npc.quakes() {
        true => &["brace", "quake"],
        false => &[],
    };
    let clips = CLIPS.iter().chain(attack).chain(charge).chain(lobs);
    let stamps: &[&str] = match npc.stamps() {
        true => &["rear", "stamp"],
        false => &[],
    };
    let loads: &[&str] = if npc.reloads() { &["reload"] } else { &[] };
    let throws: &[&str] = if npc.throws() { &[THROW] } else { &[] };
    let clips = clips.chain(quakes).chain(stamps);
    let mends: &[&str] = if npc.mends() { &[MEND] } else { &[] };
    let clips = clips.chain(loads).chain(throws).chain(mends);
    clips
        .into_iter()
        .try_for_each(|name| shape.clip(name).map(drop))
}

/// How much faster than it was made that clip goes, for it to end when the wound is treated.
fn mending(shape: &Shape, enemy: &Enemy) -> f32 {
    let takes = enemy.kind().mends.map_or(1, |mends| mends.takes);
    let seconds = shape.clip(MEND).map_or(0.0, |clip| clip.seconds());
    seconds / (f32::from(takes) * STEP)
}

/// The same for throwing a grenade. In the first second of that clip the arm goes back, however long it
/// takes them, and then the grenade is gone.
pub fn throws(enemy: &Enemy, has_thrown: bool, part: f32) -> Option<(&'static str, f32)> {
    let since = f32::from(enemy.since) + part;
    let seconds = match enemy.mood {
        Mood::Throwing => {
            let throws = enemy.kind().wits.throws?;
            (since / f32::from(throws.wind_up.max(1))).min(1.0)
        }
        Mood::Recovering if has_thrown && !enemy.is_flinching() => 1.0 + since * STEP,
        _ => return None,
    };
    Some((THROW, (seconds * POSES).floor() / POSES))
}

/// The clip, and how many seconds into it. `time` is what standing around goes by, and
/// `has_struck` whether it recovers from its own blow and not from a hit.
pub fn of(
    shape: &Shape,
    enemy: &Enemy,
    has_struck: bool,
    part: f32,
    time: f32,
) -> (&'static str, f32) {
    // Those go round and round, and each is as long as it is.
    let around = |name| {
        (
            name,
            time % shape.clip(name).map_or(1.0, |clip| clip.seconds()),
        )
    };
    let since = (f32::from(enemy.since) + part) * STEP;
    // Clips of steps are a second long, have two steps, and end as they began.
    let walked = (enemy.steps / 2.0).fract();
    let since_shot = (f32::from(enemy.since_shot) + part) * STEP;
    let shoots = enemy.kind().attack.hits.is_some();
    let (clip, seconds) = match enemy.mood {
        Mood::Dead => ("die", since),
        _ if enemy.is_flinching() && enemy.kneels() => (DUCK, SHRINKS),
        _ if enemy.is_flinching() => ("hurt", enemy.flinched() + part * STEP),
        Mood::Standing => around("stand"),
        Mood::Searching | Mood::Covering if enemy.kneels() => (DUCK, since),
        // With its head up.
        Mood::Searching if enemy.is_game() => around("alert"),
        // With the gun up, if they know how to.
        Mood::Searching if shape.clip(SEARCH).is_ok() => around(SEARCH),
        Mood::Searching => around("stand"),
        Mood::Roaming | Mood::Stalking => ("walk", walked),
        // It ends with its eye on whoever it sees.
        Mood::Startled | Mood::Calling => ("startled", since),
        Mood::Hunting | Mood::Dashing if enemy.is_dashing() && shape.clip(SPRINT).is_ok() => {
            (SPRINT, walked)
        }
        Mood::Hunting if enemy.is_creeping() => ("walk", walked),
        Mood::Hunting | Mood::Dashing => ("run", walked),
        Mood::WindingUp if enemy.kneels() && since_shot < since => (KNEEL_SHOOT, since_shot),
        Mood::WindingUp if enemy.kneels() => (KNEEL_AIM, since),
        Mood::WindingUp if shoots && since_shot < since => ("shoot", since_shot),
        Mood::WindingUp if shoots => ("aim", since),
        Mood::WindingUp => ("wind_up", since),
        // A second long, and it ends as it began.
        Mood::Spraying => ("spray", since.fract()),
        Mood::Bracing => ("brace", since),
        // Below.
        Mood::Throwing => (THROW, since),
        // Its launcher up, as others aim, or as high as an arm goes.
        Mood::Levelling if shape.clip("aim").is_ok() => ("aim", since),
        Mood::Levelling => ("wind_up", since),
        // Down on its heels with its head low, if it can, and else with an arm before it.
        Mood::Ducking | Mood::Covering if shape.clip(DUCK).is_ok() => (DUCK, since),
        // Whoever is as large as that only stands behind something.
        Mood::Covering => around("stand"),
        Mood::Ducking => ("hurt", 0.0),
        Mood::Fumbling if shape.clip(FUMBLE).is_ok() => (FUMBLE, since),
        Mood::Fumbling => ("hurt", since / STAGGER),
        Mood::FallingBack => ("run", walked),
        // Down and up again, however long it takes for it.
        Mood::Mending => (MEND, since * mending(shape, enemy)),
        Mood::Lowering => (LOWER, since),
        Mood::Lobbing => ("lob", since),
        Mood::Quaking => ("quake", since),
        Mood::Loading => ("reload", since),
        Mood::Rearing => ("rear", since),
        Mood::Stamping => ("stamp", since),
        Mood::Charging => ("charge", walked),
        Mood::Dazed => ("dazed", since),
        Mood::Recovering if enemy.kneels() && since_shot > LOWERS => (DUCK, since),
        Mood::Recovering if enemy.kneels() => (KNEEL_SHOOT, since_shot),
        Mood::Recovering if has_struck && shoots => ("shoot", since_shot),
        Mood::Recovering if has_struck => ("swing", since),
        Mood::Recovering => ("hurt", since / STAGGER),
    };
    (clip, (seconds * POSES).floor() / POSES)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use backup_sim::utils::vec3::Vec3;

    use super::*;
    use crate::config::paths;

    /// Every npc in the pack.
    fn all() -> Vec<Npc> {
        let folder = paths::core_pack().unwrap().join("npcs");
        let files = fs::read_dir(folder).unwrap().map(|file| file.unwrap());
        let names = files.map(|file| file.file_name().into_string().unwrap());
        let mut ids: Vec<_> = names
            .filter_map(|name| Some(name.strip_suffix(".json")?.to_owned()))
            .collect();
        ids.sort();
        ids.iter().map(|id| Npc::load(id).unwrap()).collect()
    }

    /// Models are made anew now and then, and clips that others add are easily forgotten then. A raid
    /// would end when somebody without theirs comes.
    #[test]
    fn everybody_has_the_clips_for_what_they_do() {
        for npc in all() {
            let shape = npc.shape().unwrap();
            check(&shape, &npc).unwrap_or_else(|error| panic!("{}: {error:#}", npc.name));
        }
    }

    /// Under each foot in a pose of a clip: the middle of the sole, and how far its lowest
    /// corner is off the floor. In metres.
    fn soles(npc: &Npc, shape: &Shape, clip: &str, seconds: f32) -> Vec<(Vec3, f32)> {
        let [x, y, z] = shape.point("feet").unwrap();
        let feet = Vec3::new(x, y, z);
        let clip = shape.clip(clip).unwrap();
        let moved = shape.pieces.iter().map(|piece| {
            let moved = clip.moved(&piece.name, seconds);
            moved.unwrap_or(crate::content::models::Placed::AT_REST)
        });
        let placed = shape.placed(&moved.collect::<Vec<_>>());
        let pieces = shape.pieces.iter().zip(placed);
        let on_floor = pieces.filter(|(piece, _)| (piece.at[1] as f32 - y).abs() < 0.5);
        on_floor
            .filter(|(piece, _)| npc.shows(&piece.name))
            .map(|(piece, placed)| {
                let [wide, _, long] = piece.model.size();
                let cells = (0..wide).flat_map(|x| (0..long).map(move |z| [x, 0, z]));
                let cells = cells.filter(|cell| piece.model.at(*cell).is_some());
                let corner = |[x, _, z]: [i32; 3], by: f32| {
                    let at = |n: i32, i: usize| (n + piece.at[i]) as f32 + by;
                    placed.put(Vec3::new(at(x, 0), piece.at[1] as f32, at(z, 2))) - feet
                };
                let ends = |cell| [corner(cell, 0.0), corner(cell, 1.0)];
                let all: Vec<_> = cells.flat_map(ends).collect();
                let sum = all.iter().fold(Vec3::ZERO, |sum, at| sum + *at);
                let low = all.iter().map(|at| at.y).fold(f32::MAX, f32::min);
                (sum * (npc.voxel / all.len() as f32), low * npc.voxel)
            })
            .collect()
    }

    #[test]
    fn no_foot_slides_on_the_floor() {
        for npc in all().into_iter().filter(|npc| !npc.is_machine()) {
            let shape = npc.shape().unwrap();
            let kind = npc.rules(&shape).unwrap();
            let [walk, run] = kind.strides;
            let charge = kind.attack.charge.map(|charge| ("charge", charge.stride));
            for (clip, stride) in [("walk", walk), ("run", run)].into_iter().chain(charge) {
                let pose = |i: u8| soles(&npc, &shape, clip, f32::from(i) / POSES);
                let mut stood = 0;
                for i in 0..12 {
                    // What is ahead is -z, and the floor goes back under it. A foot that comes
                    // ahead again may be as low, but then another one stands.
                    let feet = pose(i).into_iter().zip(pose(i + 1));
                    let down = feet.filter(|(before, now)| before.1.max(now.1) < 0.012);
                    let slides = down
                        .map(|(before, now)| (now.0.z - before.0.z - stride * 2.0 / POSES).abs());
                    if let Some(least) = slides.reduce(f32::min) {
                        stood += 1;
                        assert!(least < 0.05, "{} {clip} {i}: {least}", npc.id);
                    }
                }
                // Whoever gallops, or runs in long bounds, is in the air in between.
                let bounds = clip == "run" && (npc.is_game() || stride > 1.0);
                let least = if bounds { 5 } else { 8 };
                assert!(stood >= least, "{} {clip} stands {stood} times", npc.id);
            }
        }
    }
}
