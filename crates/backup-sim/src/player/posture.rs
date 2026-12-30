//! Standing, crouching and lying down.

use super::{BODY, EYE_HEIGHT, Player};
use crate::STEP;
use crate::level::Level;
use crate::level::collision::Body;
use crate::wire::wire;

/// How high the eyes are while crouching and while lying down.
const CROUCHED: f32 = 1.1;
const LYING: f32 = 0.35;
/// How fast they move, in metres a second: at least, between standing and crouching, and to
/// the floor or up from it. Near the end they get slower, by this many times what is left.
const LEAST: f32 = 0.3;
const CROUCHES: f32 = 2.4;
const LIES_DOWN: f32 = 1.4;
const SLOWS: f32 = 9.0;
/// How fast one gets along crouched and lying down, as parts of walking.
const CROUCHED_SPEED: f32 = 0.55;
const LYING_SPEED: f32 = 0.22;
/// How much of their weight is on their feet, at least, of whoever walks.
const UP: f32 = 0.5;
/// How much less there is to see and to hit of somebody who lies down.
const HIDES: f32 = 0.55;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Posture {
    #[default]
    Standing,
    Crouching,
    Prone,
}

impl Posture {
    fn eyes(self) -> f32 {
        match self {
            Self::Standing => EYE_HEIGHT,
            Self::Crouching => CROUCHED,
            Self::Prone => LYING,
        }
    }
}

impl Player {
    /// Get lower, or up as far as there is room.
    pub(crate) fn take_posture(&mut self, level: &Level, wanted: Posture) {
        let left = wanted.eyes() - self.eyes;
        let fastest = if self.eyes.min(wanted.eyes()) < CROUCHED {
            LIES_DOWN
        } else {
            CROUCHES
        };
        let most = (left.abs() * SLOWS).clamp(LEAST, fastest) * STEP;
        let before = self.eyes;
        self.eyes = if left.abs() <= most {
            wanted.eyes()
        } else {
            before + most * left.signum()
        };
        if left > 0.0 && self.body().is_stuck(level, self.position) {
            self.eyes = before;
        }
    }

    /// As high as they are right now.
    pub fn body(&self) -> Body {
        let height = self.eyes + (BODY.height - EYE_HEIGHT);
        Body { height, ..BODY }
    }

    pub(super) fn is_upright(&self) -> bool {
        self.eyes > EYE_HEIGHT - 0.1
    }

    /// The part of walking speed there is at this height.
    pub(super) fn pace(&self) -> f32 {
        let up = self.share(CROUCHED, EYE_HEIGHT) * (1.0 - CROUCHED_SPEED);
        LYING_SPEED + self.on_feet() * (CROUCHED_SPEED - LYING_SPEED) + up
    }

    /// How much of their weight is on their feet: none lying down, and all of it from
    /// crouching up.
    pub(super) fn on_feet(&self) -> f32 {
        self.share(LYING, CROUCHED)
    }

    /// Whether they walk, and do not crawl.
    pub(crate) fn is_on_feet(&self) -> bool {
        self.on_feet() >= UP
    }

    fn share(&self, low: f32, high: f32) -> f32 {
        ((self.eyes - low) / (high - low)).clamp(0.0, 1.0)
    }

    /// How much of them there is to see and to hit, up to 1.
    pub(crate) fn shows(&self) -> f32 {
        1.0 - HIDES * (EYE_HEIGHT - self.eyes) / (EYE_HEIGHT - LYING)
    }

    /// How much of a gun's spread and kick is left, in percent: knees and the floor hold it.
    pub(crate) fn steadies(&self) -> u32 {
        if self.eyes == LYING {
            60
        } else if self.eyes <= CROUCHED {
            85
        } else {
            100
        }
    }
}

wire!(
    enum Posture {
        Standing,
        Crouching,
        Prone,
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::STEP_RATE;
    use crate::level::Block;
    use crate::player::{Loadout, WALK_SPEED};
    use crate::protocol::Command;
    use crate::utils::vec3::Vec3;

    fn step(level: &Level, player: &mut Player, command: Command) {
        player.take_posture(level, command.posture);
        let jumps = player.run(&command);
        player.walk(level, &command, jumps, &mut Vec::new());
    }

    fn go(posture: Posture) -> Command {
        Command {
            forward: 1,
            posture,
            ..Command::default()
        }
    }

    #[test]
    fn lower_is_slower_and_smooth() {
        let mut level = Level::filled([20, 8, 200], Block::Air);
        level.spawn = Vec3::new(5.0, 0.0, 90.0);
        let mut player = Player::new(&level, &Loadout::default());
        let mut before = player.eyes;
        let all = [
            (Posture::Standing, 1.0),
            (Posture::Crouching, CROUCHED_SPEED),
            (Posture::Prone, LYING_SPEED),
            (Posture::Standing, 1.0),
        ];
        for (posture, share) in all {
            for _ in 0..STEP_RATE * 2 {
                step(&level, &mut player, go(posture));
                assert!((player.eyes - before).abs() < 0.045);
                before = player.eyes;
            }
            assert_eq!(player.eyes, posture.eyes());
            let speed = player.velocity.length();
            assert!((speed - WALK_SPEED * share).abs() < 0.01, "{posture:?}");
        }
        assert_eq!(player.shows(), 1.0);
    }

    #[test]
    fn one_crawls_under_something_and_only_gets_up_behind_it() {
        let mut level = Level::filled([20, 8, 40], Block::Air);
        level.spawn = Vec3::new(5.0, 0.0, 12.0);
        // From 1 m up to the ceiling, 2 m wide, and right across.
        level.fill([0, 2, 16], [20, 8, 20], Block::Crate);
        let mut player = Player::new(&level, &Loadout::default());
        for _ in 0..STEP_RATE * 3 {
            step(&level, &mut player, go(Posture::Crouching));
        }
        assert!(player.position.z > 10.0, "too low to crouch through");
        let mut under = false;
        for _ in 0..STEP_RATE * 12 {
            // On hands and knees until it is overhead, and then trying to get up.
            let is_under = (8.2..9.8).contains(&player.position.z);
            under |= is_under;
            let lies = player.position.z > 9.5;
            let posture = if lies {
                Posture::Prone
            } else {
                Posture::Standing
            };
            step(&level, &mut player, go(posture));
            assert!(!player.body().is_stuck(&level, player.position));
            assert!(!is_under || player.eyes < 1.0);
        }
        assert!(under && player.position.z < 7.0, "{:?}", player.position);
        assert_eq!(player.eyes, EYE_HEIGHT);
    }

    #[test]
    fn nobody_sprints_or_jumps_from_the_floor() {
        let level = Level::filled([20, 8, 40], Block::Air);
        let mut player = Player::new(&level, &Loadout::default());
        player.position = Vec3::new(5.0, 0.0, 12.0);
        for _ in 0..STEP_RATE {
            let (sprint, jump) = (true, true);
            let command = Command {
                sprint,
                jump,
                ..go(Posture::Crouching)
            };
            step(&level, &mut player, command);
        }
        player.running = Default::default();
        let command = Command {
            sprint: true,
            jump: true,
            ..go(Posture::Crouching)
        };
        step(&level, &mut player, command);
        assert!(!player.running.sprints && player.stands);
    }
}
