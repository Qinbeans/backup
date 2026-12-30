//! How another player throws a grenade: the gun stays in the right hand, and the left arm does it.

use backup_sim::explosives::{PULLS, THROWS, Throwing};

use crate::utils::rotation::Rotation;

/// How far the arm and the forearm are up at the parts of pulling the pin, in degrees from hanging down.
const PULLED: [(f32, [f32; 2]); 4] = [
    (0.0, [30.0, 60.0]),
    (0.4, [50.0, 92.0]),
    (0.75, [54.0, 88.0]),
    (1.0, [192.0, 60.0]),
];
/// The same of the throw.
const THROWN: [(f32, [f32; 2]); 5] = [
    (0.0, [192.0, 60.0]),
    (0.16, [204.0, 66.0]),
    (0.36, [100.0, 12.0]),
    (0.6, [46.0, 26.0]),
    (1.0, [30.0, 60.0]),
];

fn along(keys: &[(f32, [f32; 2])], part: f32) -> [f32; 2] {
    let next = keys.iter().position(|(at, _)| *at >= part);
    let next = next.unwrap_or(keys.len() - 1).max(1);
    let ((from, a), (to, b)) = (keys[next - 1], keys[next]);
    let much = ((part - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * much)
}

/// How the left arm and the forearm are turned.
pub fn turned(now: &Throwing) -> [Rotation; 2] {
    let part = |done: u16, all: u16| f32::from(done) / f32::from(all);
    let turned = match now.thrown {
        0 => along(&PULLED, part(now.pulled, PULLS)),
        thrown => along(&THROWN, part(thrown, THROWS)),
    };
    turned.map(|up| Rotation::about(0, up))
}
