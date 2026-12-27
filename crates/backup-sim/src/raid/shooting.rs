//! Where shots go.

use crate::level::Level;
use crate::player::Shot;
use crate::protocol::{Command, Event, Kick};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// Fire from `eye`. Every shot has chances of its own, worked out from the raid's seed and
/// its number, so nothing else that is random changes them.
pub fn fire(level: &Level, seed: u64, shot: Shot, eye: Vec3, command: &Command) -> Vec<Event> {
    let mut rng = Rng::new(Rng::new(seed).next_u64() ^ u64::from(shot.number));
    let yaw = command.yaw.turned(off(&mut rng, shot.spread));
    let pitch = off(&mut rng, shot.spread) + i32::from(shot.above);
    let pitch = command.pitch.turned(pitch);

    let (up, side) = (u32::from(shot.recoil.up), u32::from(shot.recoil.side));
    // Between 7 and 9 eighths of it.
    let up = up * 7 / 8 + rng.below(up / 4 + 1);
    let right = rng.below(side * 2 + 1) as i32 - side as i32;
    let fired = Event::Fired {
        weapon: shot.weapon,
        kick: Kick {
            up: up as i32,
            right,
        },
        last: shot.last,
    };
    let pellets = (0..shot.pellets).map(|_| {
        let yaw = yaw.turned(off(&mut rng, shot.pattern));
        let pitch = pitch.turned(off(&mut rng, shot.pattern));
        let hit = level.first_hit(eye, ahead(yaw, pitch));
        Event::Struck { hit }
    });
    std::iter::once(fired).chain(pellets).collect()
}

/// Off to either side by at most this much. It is two draws, so that most go near the middle.
fn off(rng: &mut Rng, most: u16) -> i32 {
    let range = u32::from(most) + 1;
    rng.below(range) as i32 + rng.below(range) as i32 - i32::from(most)
}

/// The direction that somebody looks in, one long.
fn ahead(yaw: Turn, pitch: Turn) -> Vec3 {
    let ((sin, cos), (up, flat)) = (yaw.sin_cos(), pitch.sin_cos());
    Vec3::new(sin * flat, up, -cos * flat)
}
