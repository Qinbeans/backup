//! The player's eyes.

use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Vector3};

pub fn vector(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

/// How a head is held.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub eye: Vec3,
    /// Along `yaw`, 0 is -z and more is to the right; more `pitch` is up, and more `roll` tilts
    /// it to the right. In degrees.
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

impl Head {
    /// Its right, up and back, each one long.
    fn sides(&self) -> [Vec3; 3] {
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        let (up, flat) = self.pitch.to_radians().sin_cos();
        let back = Vec3::new(-sin * flat, -up, cos * flat);
        let (right, upwards) = (
            Vec3::new(cos, 0.0, sin),
            Vec3::new(-sin * up, flat, cos * up),
        );
        let (across, along) = self.roll.to_radians().sin_cos();
        [
            right * along - upwards * across,
            right * across + upwards * along,
            back,
        ]
    }

    /// Something seen from the eye, as hands are, in the world's directions.
    pub fn turn(&self, v: Vec3) -> Vec3 {
        let [right, up, back] = self.sides();
        right * v.x + up * v.y + back * v.z
    }
}

/// Look through `camera` as somebody does.
pub fn aim(camera: &Camera3D, head: Head) {
    let [_, up, back] = head.sides();
    camera.set_position(vector(head.eye));
    camera.set_target(vector(head.eye - back));
    camera.set_up(vector(up));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_hands_point_at_is_ahead() {
        let mut head = Head {
            eye: Vec3::ZERO,
            yaw: 90.0,
            pitch: 0.0,
            roll: 0.0,
        };
        let near = |a: Vec3, b: Vec3| assert!((a - b).length() < 1e-5, "{a:?} {b:?}");
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        near(head.turn(ahead), Vec3::new(1.0, 0.0, 0.0));
        near(
            head.turn(Vec3::new(1.0, 0.0, 0.0)),
            Vec3::new(0.0, 0.0, 1.0),
        );
        head.pitch = 90.0;
        near(head.turn(ahead), Vec3::new(0.0, 1.0, 0.0));
        // The top of a head tilted to the right is on the right.
        (head.yaw, head.pitch, head.roll) = (0.0, 0.0, 90.0);
        near(
            head.turn(Vec3::new(0.0, 1.0, 0.0)),
            Vec3::new(1.0, 0.0, 0.0),
        );
    }
}
