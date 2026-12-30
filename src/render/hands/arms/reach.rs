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
/// Which way the right elbow would rather be: down and a little out, and out to the side for a hand that
/// works across the other one.
pub const DOWN: Vec3 = Vec3::new(0.45, -1.0, 0.0);
pub const OUT: Vec3 = Vec3::new(1.0, -0.35, 0.0);
/// Where everything of an arm goes at rest.
const BACK: Vec3 = Vec3::new(0.0, 0.0, 1.0);
/// An arm is never quite straight.
const STRETCHED: f32 = 0.995;
/// The elbow moves with the wrist, and the wrist with how the hand is turned: how often that is done again.
const ROUNDS: usize = 6;
/// The same for a fist around a haft, which can only turn around that.
const TURNS: usize = 10;
/// So much of the way is gone each time. With all of it a hand swings past its place and back for ever.
const PART: f32 = 0.7;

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

/// Where the forearm is whose wrist is here, and the upper arm, if the elbow would rather be that way. At
/// rest each goes straight back, from the wrist and from the elbow.
pub fn arm(side: Side, rather: Vec3, wrist: Vec3) -> [Placed; 2] {
    let [elbow, shoulder] = joints(side, rather, wrist);
    [between(wrist, elbow), between(elbow, shoulder)]
}

/// How a hand is turned around what it holds `at` some place, if it would be turned like that but its wrist
/// is straight: the elbow bends instead. `wrist` is where that is, seen from what it holds.
pub fn along(side: Side, rather: Vec3, wrist: Vec3, at: Vec3, turn: Rotation) -> Rotation {
    (0..ROUNDS).fold(turn, |turn, _| {
        turn.then(Rotation::of_one(bent(side, rather, wrist, at, turn) * PART))
    })
}

/// How a fist is turned around a haft that goes this way through it: so that its forearm is behind it, however it
/// is swung. `wrist` is where that is at rest, with the haft upright, and `forearm` gives the way from there to the
/// elbow, for a wrist that is so far from the middle of the fist.
pub fn around(side: Side, wrist: Vec3, haft: Vec3, forearm: impl Fn(Vec3) -> Vec3) -> Rotation {
    let mut behind = side.of_right(Vec3::new(0.2, -0.4, 0.9)).normalized();
    let mut turn = Rotation::NONE;
    for _ in 0..TURNS {
        let back = (behind - haft * behind.dot(haft)).normalized();
        turn = Rotation::of_axes([haft.cross(back), haft, back]);
        let forearm = forearm(turn.turn(wrist)).normalized();
        behind = (behind + (forearm - behind) * PART).normalized();
    }
    turn
}

/// The way from the wrist of whoever plays to their elbow, if that would rather be there.
pub fn forearm(side: Side, rather: Vec3, wrist: Vec3) -> Vec3 {
    joints(side, rather, wrist)[0] - wrist
}

/// How many degrees the wrist of a fist is bent that is turned like that.
#[cfg(test)]
pub fn bends(side: Side, rather: Vec3, wrist: Vec3, at: Vec3, turn: Rotation) -> f32 {
    let own = turn.turn(wrist.normalized());
    let forearm = arm(side, rather, at + turn.turn(wrist))[0].turn.turn(BACK);
    own.dot(forearm).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The turn from where a hand would like its forearm to where that is, as one.
fn bent(side: Side, rather: Vec3, wrist: Vec3, at: Vec3, turn: Rotation) -> Vec3 {
    // Its models end straight behind the wrist, and are slanted from there to what they hold.
    let own = turn.turn(BACK * 2.0 + wrist.normalized());
    let arm = arm(side, rather, at + turn.turn(wrist))[0].turn.turn(BACK);
    towards(own.normalized(), arm)
}

fn between(from: Vec3, to: Vec3) -> Placed {
    Placed {
        turn: Rotation::of_one(towards(BACK, (to - from).normalized())),
        by: from,
    }
}

/// The shortest turn from one direction to another, as one.
fn towards(from: Vec3, to: Vec3) -> Vec3 {
    let axis = from.cross(to);
    axis.normalized() * axis.length().atan2(from.dot(to)).to_degrees()
}

/// The elbow and the shoulder.
fn joints(side: Side, rather: Vec3, wrist: Vec3) -> [Vec3; 2] {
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
    let wish = side.of_right(rather);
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
                let [elbow, shoulder] = joints(side, DOWN, wrist);
                assert!(((elbow - wrist).length() - LOWER).abs() < 1e-3, "{wrist:?}");
                let [lower, upper] = arm(side, DOWN, wrist);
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
    fn a_hand_that_goes_with_its_arm_has_a_straight_wrist() {
        let turn = Rotation::about(0, 58.0).then(Rotation::about(1, 28.0));
        let wrist = Vec3::new(0.04, -0.055, 0.08);
        for (side, rather) in [(Side::Right, DOWN), (Side::Left, OUT)] {
            for at in wrists() {
                let turned = along(side, rather, wrist, at, turn);
                let left = bent(side, rather, wrist, at, turned).length();
                assert!(left < 0.5, "{side:?} {at:?}: {left}");
            }
        }
    }

    #[test]
    fn an_elbow_does_not_jump_when_the_hand_moves_a_little() {
        for wrist in wrists() {
            for step in [Vec3::new(0.004, 0.0, 0.0), Vec3::new(0.0, 0.004, 0.0)] {
                let at = |wrist| joints(Side::Left, DOWN, wrist)[0];
                let moved = (at(wrist + step) - at(wrist)).length();
                assert!(moved < 0.05, "{wrist:?}: {moved}");
            }
        }
    }
}
