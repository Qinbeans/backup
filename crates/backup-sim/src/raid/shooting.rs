//! Where shots go. What leaves the muzzle flies on, a stretch in each step, until it hits
//! something.

use crate::STEP;
use crate::enemies::Enemy;
use crate::health::Side;
use crate::level::Level;
use crate::player::Shot;
use crate::protocol::{Command, Did, Event, Kick};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How many shots can be on their way at once. They are far quicker than the guns.
pub const FLYING: usize = 8;

/// How far behind the front of a shot somebody who walks into it is still hit, in metres.
const BEHIND: f32 = 0.3;

/// What one shot threw, while some of it is still on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volley {
    from: Vec3,
    yaw: Turn,
    pitch: Turn,
    /// Draws where each pellet goes, the same every time.
    rng: Rng,
    pellets: u8,
    pattern: [u16; 2],
    damage: u16,
    penetration: u8,
    /// Metres a second.
    speed: u16,
    /// Metres it has come.
    flown: f32,
    /// A bit for each pellet that has hit something.
    landed: u32,
}

impl Volley {
    fn is_done(&self) -> bool {
        self.landed.count_ones() >= u32::from(self.pellets)
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self {
            from,
            yaw,
            pitch,
            rng,
            pellets,
            pattern: [aside, high],
            damage,
            penetration,
            speed,
            flown,
            landed,
        } = *self;
        let floats = [from.x, from.y, from.z, flown].map(f32::to_bits);
        let state = rng.state();
        floats.into_iter().chain([
            u32::from(yaw.0) << 16 | u32::from(pitch.0),
            state as u32,
            (state >> 32) as u32,
            u32::from(pellets) << 8 | u32::from(penetration),
            u32::from(aside) << 16 | u32::from(high),
            u32::from(speed) << 16 | u32::from(damage),
            landed,
        ])
    }
}

/// Fire from `eye`. Every shot has chances of its own, worked out from the raid's seed and
/// its number, so nothing else that is random changes them.
pub fn fire(seed: u64, shot: Shot, eye: Vec3, command: &Command) -> (Event, Volley) {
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
        noise: shot.round.noise,
    };
    let volley = Volley {
        from: eye,
        yaw,
        pitch,
        rng,
        pellets: shot.round.pellets.min(32),
        pattern: shot.round.pattern,
        damage: shot.round.damage,
        penetration: shot.round.penetration,
        speed: shot.round.speed,
        flown: 0.0,
        landed: 0,
    };
    (fired, volley)
}

/// Put a shot on its way. There is room, but if there were none, the oldest would give way.
pub fn launch(flying: &mut [Option<Volley>; FLYING], volley: Volley) {
    let free = flying.iter().position(Option::is_none);
    let oldest = || {
        let flown = |i: &usize| flying[*i].map_or(0.0, |volley| volley.flown);
        (0..FLYING).max_by(|a, b| flown(a).total_cmp(&flown(b)))
    };
    if let Some(i) = free.or_else(oldest) {
        flying[i] = Some(volley);
    }
}

/// Let what is on its way fly for one step, and hit the level or an enemy.
pub fn fly(
    level: &Level,
    flying: &mut [Option<Volley>; FLYING],
    enemies: &mut [Option<Enemy>],
    events: &mut Vec<Event>,
) {
    let mut wounds = vec![Vec::new(); enemies.len()];
    for place in flying {
        let Some(volley) = place else { continue };
        let reach = volley.flown + f32::from(volley.speed) * STEP;
        let mut rng = volley.rng;
        for pellet in 0..volley.pellets {
            let [aside, high] = volley.pattern;
            let yaw = volley.yaw.turned(off(&mut rng, aside));
            let pitch = volley.pitch.turned(off(&mut rng, high));
            if volley.landed & 1 << pellet != 0 {
                continue;
            }
            let direction = ahead(yaw, pitch);
            let hit = level.first_hit(volley.from, direction);
            let mut nearest = ((hit.at - volley.from).length(), None);
            for (who, enemy) in enemies.iter().enumerate() {
                let hit = enemy.as_ref();
                let hit = hit.and_then(|enemy| enemy.first_hit(volley.from, direction));
                let ahead = hit.filter(|(near, _)| *near >= volley.flown - BEHIND);
                if let Some((near, part)) = ahead.filter(|(near, _)| *near < nearest.0) {
                    nearest = (near, Some((who, *part)));
                }
            }
            let (near, whom) = nearest;
            if near > reach {
                continue;
            }
            volley.landed |= 1 << pellet;
            let hurt = whom.and_then(|(who, part)| Some((who, part, enemies[who].as_mut()?)));
            if hurt.is_none() && !hit.block.is_solid() {
                continue; // Gone into the sky.
            }
            events.push(match hurt {
                Some((who, part, enemy)) => {
                    let side = Side::hit(direction, enemy.facing);
                    let (damage, penetration) = (volley.damage, volley.penetration);
                    let wound = part.hurt(&mut enemy.health, side, damage, penetration);
                    wounds[who].push(wound);
                    let (who, at) = (who as u8, volley.from + direction * near);
                    Event::Wounded {
                        who,
                        at,
                        wound,
                        weak: part.is_weak(),
                    }
                }
                None => Event::Struck { hit },
            });
        }
        volley.flown = reach;
        if volley.is_done() {
            *place = None;
        }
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
}

/// Off to either side by at most this much. It is two draws, so that most go near the middle.
fn off(rng: &mut Rng, most: u16) -> i32 {
    let range = u32::from(most) + 1;
    rng.below(range) as i32 + rng.below(range) as i32 - i32::from(most)
}

/// The direction that somebody looks in, one long.
pub fn ahead(yaw: Turn, pitch: Turn) -> Vec3 {
    let ((sin, cos), (up, flat)) = (yaw.sin_cos(), pitch.sin_cos());
    Vec3::new(sin * flat, up, -cos * flat)
}
