//! Walking: heavy, not slow. There is a little weight in starting and stopping.

use super::{BODY, Player};
use crate::STEP;
use crate::level::{BLOCK_SIZE, Level};
use crate::protocol::{Command, Event};
use crate::utils::vec3::Vec3;

/// In metres a second.
pub const WALK_SPEED: f32 = 3.2;
/// How much slower one walks with the eye at the sights: the share that is lost.
const AIMING_SLOWS: f32 = 0.45;
/// In metres a second, every second.
const ACCELERATION: f32 = 16.0;
const BRAKING: f32 = 22.0;
/// Metres from one footstep to the next.
const STRIDE: f32 = 1.5;
/// Slower than this, running into something goes unnoticed.
const BUMP_SPEED: f32 = 1.0;

impl Player {
    pub(crate) fn walk(&mut self, level: &Level, command: &Command, events: &mut Vec<Event>) {
        let speed = WALK_SPEED * (1.0 - AIMING_SLOWS * self.hands.aimed());
        let wanted = direction(command) * speed;
        let rate = if wanted == Vec3::ZERO {
            BRAKING
        } else {
            ACCELERATION
        };
        let change = wanted - self.velocity;
        let most = rate * STEP;
        self.velocity = if change.length() <= most {
            wanted
        } else {
            self.velocity + change.normalized() * most
        };

        let before = self.position;
        let mut lost = 0.0f32;
        for axis in [0, 2] {
            let (position, hit) =
                BODY.slide(level, self.position, axis, self.velocity[axis] * STEP);
            self.position = position;
            if hit {
                lost = lost.max(self.velocity[axis].abs());
                self.velocity[axis] = 0.0;
            }
        }
        if lost > BUMP_SPEED && !self.touching {
            events.push(Event::Bumped { speed: lost });
        }
        self.touching = lost > 0.0;

        let strides = (self.walked / STRIDE).floor();
        self.walked += (self.position - before).length();
        if (self.walked / STRIDE).floor() > strides {
            let mut under = self.position;
            under.y -= BLOCK_SIZE / 2.0;
            let surface = level.block_at(under).surface();
            events.push(Event::Footstep { surface });
        }
    }
}

impl Player {
    /// Step out of a body at `at` that is `apart` metres away when they touch.
    pub(crate) fn make_way(&mut self, level: &Level, at: Vec3, apart: f32) {
        let mut away = self.position - at;
        away.y = 0.0;
        let inside = apart - away.length();
        if inside <= 0.0 {
            return;
        }
        let out = away.normalized() * inside;
        for axis in [0, 2] {
            (self.position, _) = BODY.slide(level, self.position, axis, out[axis]);
        }
    }
}

/// Which way a command goes, one long, or zero for standing still.
fn direction(command: &Command) -> Vec3 {
    let (sin, cos) = command.yaw.sin_cos();
    let forward = Vec3::new(sin, 0.0, -cos);
    let right = Vec3::new(cos, 0.0, sin);
    // signum, so that a doctored command is no faster.
    let along = forward * f32::from(command.forward.signum());
    (along + right * f32::from(command.right.signum())).normalized()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::STEP_RATE;
    use crate::level::Block;
    use crate::player::Loadout;
    use crate::player::hands::range::PISTOL;
    use crate::utils::angle::Turn;

    /// Walk for a second in the middle of 20 m of nothing.
    fn second(command: Command) -> (Player, Vec3) {
        let mut level = Level::filled([40, 5, 40], Block::Air);
        level.spawn = Vec3::new(10.0, 0.0, 10.0);
        let mut player = Player::new(&level, &Loadout::default());
        for _ in 0..STEP_RATE {
            player.walk(&level, &command, &mut Vec::new());
        }
        (player, player.position - level.spawn)
    }

    #[test]
    fn keys_go_where_you_look() {
        let command = |forward, right, degrees| Command {
            forward,
            right,
            yaw: Turn::from_degrees(degrees),
            ..Default::default()
        };
        for (command, x, z) in [
            (command(1, 0, 0.0), 0.0, -1.0),
            (command(-1, 0, 0.0), 0.0, 1.0),
            (command(0, 1, 0.0), 1.0, 0.0),
            (command(0, -1, 0.0), -1.0, 0.0),
            // Having turned right, forward is what right was.
            (command(1, 0, 90.0), 1.0, 0.0),
            (command(0, 1, 90.0), 0.0, 1.0),
        ] {
            let moved = second(command).1.normalized();
            assert!(
                (moved - Vec3::new(x, 0.0, z)).length() < 1e-3,
                "{command:?}: {moved:?}"
            );
        }
    }

    #[test]
    fn no_command_is_faster_than_walking() {
        for (forward, right) in [(1, 0), (1, 1), (127, -128)] {
            let command = Command {
                forward,
                right,
                ..Default::default()
            };
            let speed = second(command).0.velocity.length();
            assert!((speed - WALK_SPEED).abs() < 1e-3, "{command:?}: {speed}");
        }
    }

    #[test]
    fn aiming_slows_down() {
        let mut level = Level::filled([40, 5, 40], Block::Air);
        level.spawn = Vec3::new(10.0, 0.0, 10.0);
        let loadout = Loadout {
            weapons: [Some(PISTOL), None],
            ..Default::default()
        };
        let mut player = Player::new(&level, &loadout);
        let command = Command {
            forward: 1,
            aiming: true,
            ..Default::default()
        };
        for _ in 0..STEP_RATE {
            player.hands.step(&command, &mut Vec::new());
            player.walk(&level, &command, &mut Vec::new());
        }
        let speed = player.velocity.length();
        assert!(
            (speed - WALK_SPEED * (1.0 - AIMING_SLOWS)).abs() < 1e-3,
            "{speed}"
        );
    }

    #[test]
    fn stops_soon_but_not_at_once() {
        let level = Level::filled([40, 5, 40], Block::Air);
        let mut player = second(Command {
            forward: 1,
            ..Default::default()
        })
        .0;
        let mut steps = 0;
        while player.velocity != Vec3::ZERO {
            player.walk(&level, &Command::default(), &mut Vec::new());
            steps += 1;
        }
        assert!((5..15).contains(&steps), "{steps} steps to stop");
    }
}
