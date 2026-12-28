//! Which clip shows what an enemy does.

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::enemies::{Enemy, Mood};

use crate::content::models::Shape;

/// Poses in a second, as in games of that time.
pub const POSES: f32 = 12.0;
/// How much slower a stagger is than a flinch.
const STAGGER: f32 = 4.0;

const CLIPS: [&str; 10] = [
    "stand", "walk", "run", "startled", "wind_up", "swing", "aim", "shoot", "hurt", "die",
];

pub fn check(shape: &Shape) -> Result<()> {
    CLIPS.iter().try_for_each(|name| shape.clip(name).map(drop))
}

/// The clip, and how many seconds into it. `time` is what standing around goes by, and
/// `has_struck` whether it recovers from its own blow and not from a hit.
pub fn of(enemy: &Enemy, has_struck: bool, part: f32, time: f32) -> (&'static str, f32) {
    let since = (f32::from(enemy.since) + part) * STEP;
    // Clips of steps are a second long, have two steps, and end as they began.
    let walked = (enemy.steps / 2.0).fract();
    let since_shot = (f32::from(enemy.since_shot) + part) * STEP;
    let shoots = enemy.kind().attack.hits.is_some();
    let (clip, seconds) = match enemy.mood {
        Mood::Dead => ("die", since),
        _ if enemy.is_flinching() => return ("hurt", 0.07),
        Mood::Standing => ("stand", time % 3.2),
        Mood::Roaming => ("walk", walked),
        Mood::Startled => ("startled", since),
        Mood::Hunting => ("run", walked),
        Mood::WindingUp if shoots && since_shot < since => ("shoot", since_shot),
        Mood::WindingUp if shoots => ("aim", since),
        Mood::WindingUp => ("wind_up", since),
        Mood::Recovering if has_struck && shoots => ("shoot", since_shot),
        Mood::Recovering if has_struck => ("swing", since),
        Mood::Recovering => ("hurt", since / STAGGER),
    };
    (clip, (seconds * POSES).floor() / POSES)
}
