use backup_sim::protocol::Command;
use backup_sim::utils::angle::Turn;
use beam::Manager;

use crate::config::keys;

/// Just short of straight up and down, where left and right lose their meaning.
const STEEPEST: f32 = 89.0;

/// Where the player looks, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// 0 is towards -z, and more is to the right.
    pub yaw: f32,
    /// More is up.
    pub pitch: f32,
}

impl Aim {
    pub fn new(yaw: f32, pitch: f32) -> Self {
        Self {
            yaw: yaw.rem_euclid(360.0),
            pitch: pitch.clamp(-STEEPEST, STEEPEST),
        }
    }

    /// Follow the mouse, `x` pixels to the right and `y` towards you.
    pub fn turn(&mut self, x: f32, y: f32, sensitivity: f32) {
        *self = Self::new(self.yaw + x * sensitivity, self.pitch - y * sensitivity);
    }
}

/// The keys that are held down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
}

impl Keys {
    pub fn read(manager: &Manager) -> Self {
        Self {
            forward: manager.is_key_down(keys::FORWARD),
            back: manager.is_key_down(keys::BACK),
            left: manager.is_key_down(keys::LEFT),
            right: manager.is_key_down(keys::RIGHT),
        }
    }

    pub fn command(self, aim: &Aim) -> Command {
        Command {
            forward: i8::from(self.forward) - i8::from(self.back),
            right: i8::from(self.right) - i8::from(self.left),
            yaw: Turn::from_degrees(aim.yaw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouse_turns_the_way_it_moves() {
        let mut aim = Aim::new(0.0, 0.0);
        aim.turn(10.0, -20.0, 0.5);
        assert_eq!((aim.yaw, aim.pitch), (5.0, 10.0));
        aim.turn(-20.0, 0.0, 0.5);
        assert_eq!(aim.yaw, 355.0);
        aim.turn(0.0, 1e6, 0.5);
        assert_eq!(aim.pitch, -STEEPEST);
    }

    #[test]
    fn opposite_keys_cancel_out() {
        let keys = Keys {
            forward: true,
            back: true,
            right: true,
            left: false,
        };
        let command = keys.command(&Aim::new(90.0, 45.0));
        assert_eq!((command.forward, command.right), (0, 1));
        assert_eq!(command.yaw, Turn::from_degrees(90.0));
    }
}
