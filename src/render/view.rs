//! The player's eyes.

use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Vector3};

pub fn vector(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

/// Put `camera` at `eye`, looking along `yaw` (0 is -z, more is to the right) and
/// `pitch` (more is up), with the head tilted by `roll` (more is to the right), in degrees.
pub fn aim(camera: &Camera3D, eye: Vec3, yaw: f32, pitch: f32, roll: f32) {
    let (sin, cos) = yaw.to_radians().sin_cos();
    let (up, flat) = pitch.to_radians().sin_cos();
    let ahead = Vec3::new(sin * flat, up, -cos * flat);
    camera.set_position(vector(eye));
    camera.set_target(vector(eye + ahead));
    let (right, upwards) = (
        Vec3::new(cos, 0.0, sin),
        Vec3::new(-sin * up, flat, cos * up),
    );
    let (across, along) = roll.to_radians().sin_cos();
    camera.set_up(vector(right * across + upwards * along));
}
