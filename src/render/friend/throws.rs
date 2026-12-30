//! How another player throws a grenade: the gun stays in the right hand, and the left arm does it.

use backup_sim::explosives::{PULLS, THROWS, Throwing};

use crate::utils::rotation::Rotation;

/// How far the arm and the forearm are up at the parts of pulling the pin, in degrees from hanging down.
/// In the end the arm is over the shoulder.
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

/// Both again for a short throw from below: the arm goes back beside the hip, and swings ahead.
const PULLED_LOW: [(f32, [f32; 2]); 4] = [
    (0.0, [30.0, 60.0]),
    (0.4, [50.0, 92.0]),
    (0.75, [54.0, 88.0]),
    (1.0, [-24.0, 14.0]),
];
const THROWN_LOW: [(f32, [f32; 2]); 5] = [
    (0.0, [-24.0, 14.0]),
    (0.16, [-42.0, 10.0]),
    (0.36, [58.0, 12.0]),
    (0.6, [84.0, 24.0]),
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
    // Whoever still holds the key throws it far.
    let is_low = now.let_go && !now.is_far;
    let (pulled, thrown) = match is_low {
        true => (&PULLED_LOW, &THROWN_LOW),
        false => (&PULLED, &THROWN),
    };
    let turned = match now.thrown {
        0 => along(pulled, part(now.pulled, PULLS)),
        done => along(thrown, part(done, THROWS)),
    };
    turned.map(|up| Rotation::about(0, up))
}

#[cfg(test)]
mod tests {
    use backup_sim::explosives::Cooking;

    use super::*;

    #[test]
    fn the_arm_does_not_jump_and_a_short_throw_stays_low() {
        for is_far in [false, true] {
            let at = |pulled, thrown| Throwing {
                kind: 0,
                pulled,
                thrown,
                is_far,
                let_go: true,
                cooking: Cooking::No,
            };
            let steps = (15..=PULLS).map(|pulled| at(pulled, 0));
            let steps: Vec<_> = steps.chain((1..THROWS).map(|n| at(PULLS, n))).collect();
            // Where an arm that hangs down points, and the forearm after it.
            let down = backup_sim::utils::vec3::Vec3::new(0.0, -1.0, 0.0);
            let hands = steps.iter().map(|now| {
                let [arm, forearm] = turned(now);
                arm.turn(down) + arm.then(forearm).turn(down)
            });
            let hands: Vec<_> = hands.collect();
            for pair in hands.windows(2) {
                let moved = (pair[1] - pair[0]).length();
                assert!(moved < 0.75, "{is_far}: {moved}");
            }
            let highest = hands.iter().map(|hand| hand.y).fold(f32::MIN, f32::max);
            assert_eq!(highest > 1.0, is_far, "{highest}");
        }
    }
}
