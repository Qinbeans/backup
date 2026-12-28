//! How an arm gets from its shoulder to its wrist: it is known where both are, and the elbow
//! follows from that.

use backup_sim::utils::vec3::Vec3;

use crate::content::models::Placed;
use crate::utils::rotation::Rotation;

/// In metres, from the shoulder to the elbow and from there to the wrist.
const UPPER: f32 = 0.30;
const LOWER: f32 = 0.27;
/// The right shoulder, seen from the eye. One leans into a gun, so it is not far behind.
const SHOULDER: Vec3 = Vec3::new(0.18, -0.28, 0.10);
/// Which way the right elbow would rather be: down, and a little out.
const ELBOW: Vec3 = Vec3::new(0.45, -1.0, 0.0);
/// An arm is never quite straight.
const STRETCHED: f32 = 0.995;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    fn of_right(self, at: Vec3) -> Vec3 {
        match self {
            Self::Left => Vec3::new(-at.x, at.y, at.z),
            Self::Right => at,
        }
    }
}

/// Where the forearm is whose wrist is here, and the upper arm. At rest each goes straight
/// back, from the wrist and from the elbow.
pub fn arm(side: Side, wrist: Vec3) -> [Placed; 2] {
    let [elbow, shoulder] = joints(side, wrist);
    [between(wrist, elbow), between(elbow, shoulder)]
}

fn between(from: Vec3, to: Vec3) -> Placed {
    let back = (to - from).normalized();
    let axis = Vec3::new(0.0, 0.0, 1.0).cross(back);
    let degrees = axis.length().atan2(back.z).to_degrees();
    Placed {
        turn: Rotation::of_one(axis.normalized() * degrees),
        by: from,
    }
}

/// The elbow and the shoulder.
fn joints(side: Side, wrist: Vec3) -> [Vec3; 2] {
    let shoulder = side.of_right(SHOULDER);
    let away = wrist - shoulder;
    let ahead = away.normalized();
    // Who reaches for something further away moves the shoulder with it.
    let most = (UPPER + LOWER) * STRETCHED;
    let least = (UPPER - LOWER) / STRETCHED;
    let far = away.length().clamp(least, most);
    let shoulder = wrist - ahead * far;
    let along = (UPPER * UPPER - LOWER * LOWER + far * far) / (2.0 * far);
    let aside = (UPPER * UPPER - along * along).max(0.0).sqrt();
    let wish = side.of_right(ELBOW);
    let wish = (wish - ahead * wish.dot(ahead)).normalized();
    [shoulder + ahead * along + wish * aside, shoulder]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everywhere a hand may be, near and far, up and down.
    fn wrists() -> impl Iterator<Item = Vec3> {
        let steps = |from: i8, to: i8| (from..=to).map(|n| f32::from(n) * 0.05);
        steps(-6, 6).flat_map(move |x| {
            steps(-10, 2).flat_map(move |y| steps(-12, -2).map(move |z| Vec3::new(x, y, z)))
        })
    }

    #[test]
    fn an_arm_is_always_as_long_and_ends_at_the_wrist() {
        for side in [Side::Left, Side::Right] {
            for wrist in wrists() {
                let [elbow, shoulder] = joints(side, wrist);
                assert!(((elbow - wrist).length() - LOWER).abs() < 1e-3, "{wrist:?}");
                let [lower, upper] = arm(side, wrist);
                assert_eq!(lower.put(Vec3::ZERO), wrist);
                assert_eq!(upper.put(Vec3::ZERO), elbow);
                let end = upper.put(Vec3::new(0.0, 0.0, UPPER));
                assert!((end - shoulder).length() < 1e-3, "{wrist:?}");
                let end = lower.put(Vec3::new(0.0, 0.0, LOWER));
                assert!((end - elbow).length() < 1e-3, "{wrist:?} {end:?} {elbow:?}");
            }
        }
    }

    #[test]
    fn an_elbow_does_not_jump_when_the_hand_moves_a_little() {
        for wrist in wrists() {
            for step in [Vec3::new(0.004, 0.0, 0.0), Vec3::new(0.0, 0.004, 0.0)] {
                let at = |wrist| joints(Side::Left, wrist)[0];
                let moved = (at(wrist + step) - at(wrist)).length();
                assert!(moved < 0.05, "{wrist:?}: {moved}");
            }
        }
    }
}
