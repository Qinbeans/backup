//! Walking, sprinting and jumping: heavy, not slow. There is a little weight in starting and
//! stopping. Steps of one block are walked up and down.

use super::{BODY, InTheWay, Player};
use crate::STEP;
use crate::level::collision::{Body, eased};
use crate::level::{BLOCK_SIZE, Level, Surface};
use crate::protocol::{Command, Event, Pace};
use crate::utils::vec3::Vec3;

/// In metres a second.
pub const WALK_SPEED: f32 = 3.2;
const SPRINT_SPEED: f32 = 5.4;
/// How much slower one walks with the eye at the sights: the share that is lost.
const AIMING_SLOWS: f32 = 0.45;
/// In metres a second, every second.
const ACCELERATION: f32 = 16.0;
const BRAKING: f32 = 22.0;
/// Metres from one footstep to the next.
const STRIDE: f32 = 1.5;
const SPRINT_STRIDE: f32 = 2.0;
/// In the air there is little to push against.
const ACCELERATION_IN_AIR: f32 = 3.0;
/// In metres a second, every second. Somebody with a gun and a pack comes down fast.
const GRAVITY: f32 = 16.0;
/// How fast a jump begins, which brings the feet up 0.65 m, and the fastest one can fall.
const JUMP: f32 = 4.56;
const FASTEST_FALL: f32 = 20.0;
/// Landing slower than this makes no sound.
const LANDS: f32 = 2.0;
/// Pulling oneself up onto something: how fast up, and how fast ahead over its edge, which
/// is looked for this far ahead.
const CLIMBS: f32 = 2.4;
const CLIMBS_AHEAD: f32 = 1.6;
const EDGE: f32 = 0.05;
/// Slower than this, running into something goes unnoticed.
const BUMP_SPEED: f32 = 1.0;
/// The most that the eyes are behind the feet on stairs, and how much is above or below the
/// eyes at least, in metres.
const BEHIND: f32 = 0.6;
const AROUND_EYES: f32 = 0.15;

impl Player {
    pub(crate) fn walk(
        &mut self,
        level: &Level,
        command: &Command,
        jumps: bool,
        events: &mut Vec<Event>,
    ) {
        let usual = if self.running.sprints {
            SPRINT_SPEED
        } else {
            WALK_SPEED
        };
        let able = self.stats.speed(self.grams) as f32 / 100.0;
        let speed =
            usual * able * self.pace() * self.limping() * (1.0 - AIMING_SLOWS * self.hands.aimed());
        let ahead = direction(command);
        let wanted = ahead * speed;
        let rate = if !self.stands {
            ACCELERATION_IN_AIR
        } else if wanted == Vec3::ZERO {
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
        if !self.stands && ahead != Vec3::ZERO && self.is_at_an_edge(level, ahead) {
            self.velocity = ahead * CLIMBS_AHEAD;
            self.rising = self.rising.max(CLIMBS);
        }

        let before = self.position;
        let mut lost = 0.0f32;
        for axis in [0, 2] {
            let (body, way) = (self.body(), self.velocity[axis] * STEP);
            let (position, hit) = if self.stands {
                body.stride(level, self.position, axis, way)
            } else {
                body.slide(level, self.position, axis, way)
            };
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

        self.lifted -= self.position.y - before.y;
        let mut moved = self.position - before;
        moved.y = 0.0;
        let moved = moved.length();
        if jumps {
            (self.rising, self.stands) = (JUMP, false);
            events.push(Event::Jumped);
        }
        self.fall(level, events);
        self.follow_the_feet(level);
        if !self.stands {
            return;
        }
        let runs = self.running.sprints;
        let strides = self.strides();
        self.walked += if runs {
            moved * STRIDE / SPRINT_STRIDE
        } else {
            moved
        };
        if self.strides() > strides {
            let surface = self.surface(level);
            let pace = match (runs, self.is_upright()) {
                (true, _) => Pace::Runs,
                (false, true) => Pace::Walks,
                (false, false) => Pace::Sneaks,
            };
            events.push(Event::Footstep { surface, pace });
            self.hobble(events);
        }
    }

    /// How many steps they have made in all, with the part of the one that they are in.
    pub fn steps(&self) -> f32 {
        self.walked / STRIDE
    }

    /// Between their feet as they are seen, which on stairs is not quite where they stand.
    pub fn feet(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.lifted, 0.0)
    }

    /// How many steps they have made in all.
    pub(super) fn strides(&self) -> u32 {
        (self.walked / STRIDE) as u32
    }

    fn surface(&self, level: &Level) -> Surface {
        let mut under = self.position;
        under.y -= BLOCK_SIZE / 2.0;
        level.surface(under)
    }

    fn fall(&mut self, level: &Level, events: &mut Vec<Event>) {
        if self.stands
            && let Some(ground) = self.body().ground(level, self.position)
        {
            self.lifted += self.position.y - ground.y;
            (self.position, self.rising) = (ground, 0.0);
            return;
        }
        self.rising = (self.rising - GRAVITY * STEP).max(-FASTEST_FALL);
        let (position, hit) = self
            .body()
            .slide(level, self.position, 1, self.rising * STEP);
        self.position = position;
        let stood = self.stands;
        self.stands = hit && self.rising < 0.0;
        if !hit {
            return;
        }
        if self.stands && !stood && -self.rising > LANDS {
            let surface = self.surface(level);
            let speed = -self.rising;
            events.push(Event::Landed { surface, speed });
            self.take_the_fall(speed, events);
        }
        self.rising = 0.0;
    }

    /// The eyes go up and down more smoothly than the feet, and never into anything.
    fn follow_the_feet(&mut self, level: &Level) {
        self.lifted = eased(self.lifted).clamp(-BEHIND, BEHIND);
        self.lifted = self.lifted.max((AROUND_EYES - self.eyes).min(0.0));
        let up_to_eyes = Body {
            height: self.eyes + self.lifted + AROUND_EYES,
            ..self.body()
        };
        if self.lifted > 0.0 && up_to_eyes.is_stuck(level, self.position) {
            self.lifted = 0.0;
        }
    }

    /// Whether something is in the way that ends less than a block above the feet, with room
    /// to stand on it.
    fn is_at_an_edge(&self, level: &Level, ahead: Vec3) -> bool {
        let mut there = self.position + ahead * EDGE;
        if !self.body().is_stuck(level, there) {
            return false;
        }
        there.y = ((there.y / BLOCK_SIZE).floor() + 1.0) * BLOCK_SIZE;
        !self.body().is_stuck(level, there)
    }

    /// Step out of the body of somebody else.
    pub(super) fn make_way(&mut self, level: &Level, other: &InTheWay) {
        let mut away = self.position - other.at;
        if away.y.abs() > BODY.height {
            return; // on another floor
        }
        away.y = 0.0;
        let inside = other.apart - away.length();
        if inside <= 0.0 {
            return;
        }
        // Out of somebody large it takes more than one step.
        let out = away.normalized() * inside.min(other.most).min(BLOCK_SIZE / 2.0);
        for axis in [0, 2] {
            (self.position, _) = self.body().slide(level, self.position, axis, out[axis]);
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
    use crate::character::Stats;
    use crate::level::Block;
    use crate::player::Loadout;
    use crate::player::hands::range::PISTOL;
    use crate::utils::angle::Turn;

    #[test]
    fn somebody_large_is_stepped_out_of_little_by_little() {
        let mut level = Level::filled([40, 5, 40], Block::Air);
        level.spawn = Vec3::new(10.0, 0.0, 10.0);
        let mut player = Player::new(&level, &Loadout::default());
        let other = InTheWay {
            at: level.spawn + Vec3::new(0.01, 0.0, 0.0),
            apart: 1.4,
            most: f32::INFINITY,
            high: 2.4,
        };
        for _ in 0..8 {
            let before = player.position;
            player.make_way(&level, &other);
            assert!((player.position - before).length() < BLOCK_SIZE);
        }
        let away = (player.position - other.at).length();
        assert!((1.39..1.41).contains(&away), "{away}");
    }

    /// Walk for a second in the middle of 20 m of nothing.
    fn second(command: Command) -> (Player, Vec3) {
        let mut level = Level::filled([40, 5, 40], Block::Air);
        level.spawn = Vec3::new(10.0, 0.0, 10.0);
        let mut player = Player::new(&level, &Loadout::default());
        for _ in 0..STEP_RATE {
            player.walk(&level, &command, false, &mut Vec::new());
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
    fn a_heavy_pack_slows_down_and_agility_helps() {
        let speed = |stats: [u8; 6], grams| {
            let mut level = Level::filled([40, 5, 40], Block::Air);
            level.spawn = Vec3::new(10.0, 0.0, 10.0);
            let loadout = Loadout {
                stats: Stats::new(stats).unwrap(),
                grams,
                ..Loadout::default()
            };
            let mut player = Player::new(&level, &loadout);
            let command = Command {
                forward: 1,
                ..Command::default()
            };
            for _ in 0..STEP_RATE {
                player.walk(&level, &command, false, &mut Vec::new());
            }
            player.velocity.length() / WALK_SPEED
        };
        for (stats, grams, expected) in [
            ([3, 3, 3, 3, 3, 3], 13_000, 1.0),
            ([3, 3, 3, 3, 3, 3], 23_000, 0.7),
            ([8, 3, 3, 3, 3, 3], 23_000, 1.0),
            ([3, 3, 10, 3, 3, 3], 0, 1.21),
        ] {
            let speed = speed(stats, grams);
            assert!((speed - expected).abs() < 1e-3, "{stats:?}: {speed}");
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
            player.walk(&level, &command, false, &mut Vec::new());
        }
        let speed = player.velocity.length();
        assert!(
            (speed - WALK_SPEED * (1.0 - AIMING_SLOWS)).abs() < 1e-3,
            "{speed}"
        );
    }

    /// Up ten steps, which is 5 m high and 10 m long, and back.
    #[test]
    fn stairs_are_climbed_without_a_jump_and_smoothly() {
        let mut level = Level::filled([20, 20, 60], Block::Air);
        for step in 0..10 {
            level.fill([0, step, 0], [20, step + 1, 40 - step * 2], Block::Concrete);
        }
        level.spawn = Vec3::new(5.0, 0.0, 21.0);
        let mut player = Player::new(&level, &Loadout::default());
        let mut walk = |forward, sprints, seconds: u32| {
            player.running.sprints = sprints;
            let command = Command {
                forward,
                ..Command::default()
            };
            let mut events = Vec::new();
            for _ in 0..STEP_RATE * seconds {
                let before = player;
                player.walk(&level, &command, false, &mut events);
                assert!(player.stands && !player.body().is_stuck(&level, player.position));
                let jerk = (player.eye().y - before.eye().y).abs();
                assert!(jerk < 0.13, "{jerk} m in a step");
            }
            let walked = |e: &Event| matches!(e, Event::Footstep { .. });
            assert!(events.iter().all(walked), "{events:?}");
            (player.position.y, player.lifted)
        };
        assert_eq!(walk(1, false, 5), (5.0, 0.0));
        assert_eq!(walk(-1, false, 6), (0.0, 0.0));
        assert_eq!(walk(1, true, 4), (5.0, 0.0));
        assert_eq!(walk(-1, true, 4), (0.0, 0.0));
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
            player.walk(&level, &Command::default(), false, &mut Vec::new());
            steps += 1;
        }
        assert!((5..15).contains(&steps), "{steps} steps to stop");
    }
}
