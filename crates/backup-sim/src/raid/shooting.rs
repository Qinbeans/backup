//! Where shots go.

use crate::enemies::Enemy;
use crate::level::Level;
use crate::player::Shot;
use crate::protocol::{Command, Did, Event, Kick};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// Fire from `eye`, at the level or an enemy. Every shot has chances of its own, worked out
/// from the raid's seed and its number, so nothing else that is random changes them.
pub fn fire(
    level: &Level,
    seed: u64,
    shot: Shot,
    eye: Vec3,
    command: &Command,
    enemies: &mut [Option<Enemy>],
) -> Vec<Event> {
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
    let mut wounds = vec![Vec::new(); enemies.len()];
    let mut events = vec![fired];
    for _ in 0..shot.pellets {
        let yaw = yaw.turned(off(&mut rng, shot.pattern));
        let pitch = pitch.turned(off(&mut rng, shot.pattern));
        let direction = ahead(yaw, pitch);
        let hit = level.first_hit(eye, direction);
        let mut nearest = ((hit.at - eye).length(), None);
        for (who, enemy) in enemies.iter().enumerate() {
            let hit = enemy.and_then(|enemy| enemy.first_hit(eye, direction));
            if let Some((near, limb)) = hit.filter(|(near, _)| *near < nearest.0) {
                nearest = (near, Some((who, limb)));
            }
        }
        let (near, whom) = nearest;
        let hurt = whom.and_then(|(who, limb)| Some((who, limb, enemies[who].as_mut()?)));
        events.push(match hurt {
            Some((who, limb, enemy)) => {
                let wound = enemy.health.hurt(limb, shot.damage);
                wounds[who].push(wound);
                let (who, at) = (who as u8, eye + direction * near);
                Event::Wounded { who, at, wound }
            }
            None => Event::Struck { hit },
        });
    }
    for (who, (enemy, wounds)) in (0..).zip(enemies.iter_mut().zip(&wounds)) {
        let Some(enemy) = enemy else { continue };
        if wounds.iter().any(|wound| wound.killed) {
            events.push(Event::Enemy {
                who,
                at: enemy.position,
                did: Did::Died,
            });
        }
        enemy.feel(wounds);
    }
    events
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
