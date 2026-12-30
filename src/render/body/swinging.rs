//! What is only swung with both fists, in the hands of somebody else: their arms bend until each fist is on its haft,
//! and their back turns with it.

use backup_sim::player::{Player, Stage};
use backup_sim::utils::vec3::Vec3;

use super::reach::elbow;
use super::{Body, COARSE, GUN, POSES};
use crate::content::models::{Placed, Shape};
use crate::render::hands::arms::reach::{Side, around};
use crate::render::swings::{Held, Key, key};
use crate::render::voxel::VOXEL;
use crate::utils::rotation::Rotation;

/// Seen from between the shoulders of somebody who stands upright, who looks ahead.
const BLOW: [Key; 13] = [
    key(
        0.0,
        [0.169, -0.297, -0.361],
        [0.376, 0.689, -0.619],
        0.28,
        [0.0, -0.6, -0.8],
        [[0.36, -0.89, 0.28], [0.33, -0.86, 0.39]],
    )
    .and_torso(3.0, -6.0),
    key(
        0.12,
        [0.24, -0.118, -0.32],
        [0.401, 0.909, -0.115],
        0.28,
        [0.0, -0.1, -1.0],
        [[0.42, -0.87, 0.26], [0.37, -0.87, 0.31]],
    )
    .and_torso(-2.0, -20.0),
    key(
        0.24,
        [0.32, 0.12, -0.1],
        [0.342, 0.604, 0.72],
        0.28,
        [0.1, 0.78, -0.62],
        [[0.4, -0.91, -0.14], [0.42, -0.89, 0.18]],
    )
    .and_torso(-7.0, -34.0),
    key(
        0.36,
        [0.319, 0.162, -0.049],
        [0.251, 0.329, 0.91],
        0.28,
        [0.1, 0.95, -0.3],
        [[0.18, -0.91, -0.36], [0.46, -0.88, 0.07]],
    )
    .and_torso(-9.0, -38.0),
    key(
        0.43,
        [0.242, 0.112, -0.241],
        [0.284, 0.871, 0.402],
        0.25,
        [0.0, 0.41, -0.91],
        [[0.4, -0.91, 0.03], [0.84, -0.42, 0.35]],
    )
    .and_torso(2.0, -14.0),
    key(
        0.465,
        [0.151, -0.059, -0.402],
        [0.097, 0.716, -0.691],
        0.21,
        [-0.1, -0.7, -0.7],
        [[0.8, -0.59, 0.13], [0.86, -0.48, 0.18]],
    )
    .and_torso(10.0, 4.0),
    key(
        0.5,
        [0.06, -0.26, -0.46],
        [-0.1, -0.099, -0.99],
        0.19,
        [-0.25, -0.96, 0.1],
        [[0.96, -0.24, 0.12], [0.79, -0.44, 0.43]],
    )
    .and_torso(18.0, 16.0),
    key(
        0.55,
        [-0.022, -0.362, -0.421],
        [-0.371, -0.536, -0.758],
        0.19,
        [-0.51, -0.66, 0.56],
        [[0.93, -0.35, 0.06], [0.61, -0.28, 0.75]],
    )
    .and_torso(23.0, 24.0),
    key(
        0.61,
        [-0.053, -0.402, -0.4],
        [-0.438, -0.664, -0.605],
        0.19,
        [-0.51, -0.56, 0.66],
        [[0.91, -0.41, 0.12], [0.44, -0.2, 0.88]],
    )
    .and_torso(24.0, 26.0),
    key(
        0.72,
        [-0.043, -0.403, -0.4],
        [-0.409, -0.662, -0.628],
        0.2,
        [-0.51, -0.56, 0.66],
        [[0.92, -0.37, 0.11], [0.5, -0.2, 0.84]],
    )
    .and_torso(22.0, 24.0),
    key(
        0.82,
        [0.039, -0.371, -0.416],
        [-0.084, -0.202, -0.976],
        0.23,
        [-0.2, -0.96, 0.2],
        [[0.86, -0.46, 0.21], [0.83, -0.4, 0.39]],
    )
    .and_torso(12.0, 8.0),
    key(
        0.91,
        [0.129, -0.328, -0.395],
        [0.25, 0.446, -0.86],
        0.26,
        [0.0, -0.91, -0.41],
        [[0.48, -0.84, 0.24], [0.44, -0.89, 0.11]],
    )
    .and_torso(6.0, -2.0),
    key(
        1.0,
        [0.169, -0.297, -0.361],
        [0.376, 0.689, -0.619],
        0.28,
        [0.0, -0.6, -0.8],
        [[0.36, -0.89, 0.28], [0.33, -0.86, 0.39]],
    )
    .and_torso(3.0, -6.0),
];
/// Over the shoulder in a sprint, with its head on the floor's side while another weapon comes out, and on the belly.
const LOWERED: Held = key(
    0.0,
    [0.205, -0.081, -0.271],
    [0.523, 0.735, 0.432],
    0.28,
    [0.1, 0.7, -0.7],
    [[-0.22, -0.87, 0.45], [0.72, -0.66, -0.22]],
)
.and_torso(0.0, -6.0)
.held;
const AWAY: Held = key(
    0.0,
    [0.214, -0.323, -0.258],
    [0.697, 0.693, -0.184],
    0.26,
    [0.1, 0.31, -0.94],
    [[-0.36, -0.83, 0.44], [0.31, -0.8, 0.51]],
)
.and_torso(0.0, -6.0)
.held;
const LYING: Held = key(
    0.0,
    [0.15, -0.13, -0.4],
    [0.864, 0.122, -0.488],
    0.27,
    [0.1, 0.99, 0.1],
    [[0.27, -0.55, 0.79], [0.9, 0.42, 0.07]],
)
.and_torso(0.0, 0.0)
.held;
/// How far the middle of the shoulders is above where a back bends, in metres.
const BACK: f32 = 0.57;
/// How far an arm is stretched at most, as a part of its length.
const STRETCHED: f32 = 0.98;
/// How far up the haft the right fist is of whoever lets go with the other one, in metres.
const ALONE: f32 = 0.2;
/// How many times as large as in life it is, as all that somebody else has in their hands.
const LARGE: f32 = GUN / VOXEL;

/// How it is in the right fist: rolled around its haft, in degrees, and how far up that the fist is, in metres.
#[derive(Clone, Copy, Debug)]
pub struct Grasped {
    pub rolled: f32,
    pub up: f32,
}

impl Grasped {
    pub const ALONE: Self = Self {
        rolled: 0.0,
        up: ALONE,
    };
}

/// How somebody holds it now. `lies` is how far they are down on their belly, from 0 to 1.
pub fn held(player: &Player, lies: f32) -> Held {
    let hands = &player.hands;
    let part = match hands.doing() {
        Some(doing) if doing.stage == Stage::Strike => {
            let long = f32::from(doing.takes.max(1)) * backup_sim::STEP;
            let done = f32::from(doing.done) * backup_sim::STEP;
            // As few poses as of anything else, but the one in which it lands is one of them.
            let lands = long / 2.0;
            (((done - lands) * POSES * 2.0).floor() / (POSES * 2.0) + lands) / long
        }
        _ => 0.0,
    };
    ready(part)
        .towards(&LOWERED, hands.lowered())
        .towards(&AWAY, 1.0 - hands.raised())
        .towards(&LYING, lies)
}

/// The same for whoever only stands there, at this part of a blow.
pub fn ready(part: f32) -> Held {
    Held::during(&BLOW, part)
}

/// How their back is turned.
pub fn back(held: &Held) -> Rotation {
    let [lean, left] = held.torso;
    Rotation::about(0, -lean).then(Rotation::about(1, left))
}

/// From the wrist to the middle of a fist, for a hand that hangs, in the length of `wrist`, which is the way back in
/// the model of a fist.
pub(super) fn in_fist(wrist: Vec3) -> Vec3 {
    Rotation::about(0, DOWN).turn(wrist * -1.0)
}

/// How a fist is turned at the end of an arm that hangs: the haft in it goes ahead.
pub(super) const DOWN: f32 = -90.0;

impl Body {
    /// Take it with both fists. The left one can be `much` of the way there, from 0 to 1.
    pub fn swing(&self, moved: &mut [Placed], held: &Held, much: f32) -> Grasped {
        let Some(wrists) = self.fists else {
            return Grasped::ALONE;
        };
        swing(&self.shape, moved, wrists, held, much)
    }
}

/// `wrists` are the ways from the middle of each fist to its wrist, in voxels of the body.
fn swing(
    shape: &Shape,
    moved: &mut [Placed],
    wrists: [Vec3; 2],
    held: &Held,
    much: f32,
) -> Grasped {
    let find = |name: &str| shape.pieces.iter().position(|piece| piece.name == name);
    let placed = shape.placed(moved);
    let joint = |piece: usize| placed[piece].put(shape.joint(piece));
    let Some((torso, arms)) = find("torso").zip(arms(&find)) else {
        return Grasped::ALONE;
    };
    let shoulders = arms.map(|[arm, ..]| joint(arm));
    let upright = Vec3::new(0.0, BACK, 0.0);
    let bent = back(held).turn(upright) - upright;
    let middle = (shoulders[0] + shoulders[1]) * 0.5 - bent * (1.0 / COARSE);
    let mut rolled = 0.0;
    for (i, [arm, forearm, hand]) in arms.into_iter().enumerate() {
        let side = [Side::Right, Side::Left][i];
        let (shoulder, bent, wrist) = (shoulders[i], joint(forearm), joint(hand));
        let long = [(bent - shoulder).length(), (wrist - bent).length()];
        let mut rather = held.elbows[i];
        if side == Side::Left {
            rather.x = -rather.x;
        }
        let reached = |at: Vec3| {
            let way = at - shoulder;
            let least = (long[0] - long[1]).abs() * 1.05;
            let most = (long[0] + long[1]) * STRETCHED;
            let at = shoulder + way.normalized() * way.length().clamp(least, most);
            (elbow(shoulder, shoulder + rather, at, long), at)
        };
        let at = middle + held.fists()[i] * (1.0 / COARSE);
        let fist = around(side, wrists[i], held.haft, |wrist| {
            let (elbow, end) = reached(at + wrist);
            elbow - end
        });
        let (elbow, end) = reached(at + fist.turn(wrists[i]));
        let first = super::reach::between(bent - shoulder, elbow - shoulder);
        let second = super::reach::between(first.turn(wrist - bent), end - elbow);
        let of_arm = placed[arm].turn.then(first);
        let of_forearm = placed[forearm].turn.then(first).then(second);
        let of_hand = Rotation::about(0, -DOWN).then(fist);
        for (piece, turn) in [
            (arm, of_arm.then(placed[torso].turn.back())),
            (forearm, of_forearm.then(of_arm.back())),
            (hand, of_hand.then(of_forearm.back())),
        ] {
            let share = if side == Side::Left { much } else { 1.0 };
            let way = moved[piece].turn.back().then(turn).as_one();
            moved[piece].turn = moved[piece].turn.then(Rotation::of_one(way * share));
        }
        if side == Side::Right {
            let up = held.whole(LARGE).turn.turn(Vec3::new(0.0, 1.0, 0.0));
            let up = of_hand.back().turn(up);
            rolled = (-up.x).atan2(up.y).to_degrees();
        }
    }
    Grasped {
        rolled,
        up: (held.at - held.whole(LARGE).by).length(),
    }
}

/// The arm, the forearm and the hand on the right and on the left.
fn arms(find: &impl Fn(&str) -> Option<usize>) -> Option<[[usize; 3]; 2]> {
    let of = |side: &str| -> Option<[usize; 3]> {
        Some([
            find(&format!("arm_{side}"))?,
            find(&format!("forearm_{side}"))?,
            find(&format!("hand_{side}"))?,
        ])
    };
    Some([of("right")?, of("left")?])
}

#[cfg(test)]
mod tests {
    use super::super::{Dress, fists};
    use super::*;
    use crate::content::outfit::Outfit;

    /// How many moments of a blow are looked at.
    const MOMENTS: usize = 48;
    /// How far a wrist may be bent, in degrees.
    const BENT: f32 = 25.0;

    #[test]
    fn a_blow_begins_and_ends_where_it_is_held() {
        assert_eq!(BLOW[0].held, BLOW[BLOW.len() - 1].held);
        assert!(BLOW.is_sorted_by(|a, b| a.part < b.part));
    }

    #[test]
    fn both_fists_stay_on_the_haft_with_straight_wrists() {
        let dress = Dress::of(&Outfit::default(), "friend", 1.0).unwrap();
        let wrists = fists(&dress).unwrap();
        let shape = &dress.shape;
        let find = |name: &str| shape.pieces.iter().position(|piece| piece.name == name);
        let arms = arms(&find).unwrap();
        for moment in 0..=MOMENTS {
            let held = ready(moment as f32 / MOMENTS as f32);
            let mut moved = vec![Placed::AT_REST; shape.pieces.len()];
            moved[find("torso").unwrap()].turn = back(&held);
            swing(shape, &mut moved, wrists, &held, 1.0);
            let placed = shape.placed(&moved);
            let ends = [0, 1].map(|i| {
                let [_, forearm, hand] = arms[i];
                let [elbow, wrist] = [forearm, hand].map(|n| placed[n].put(shape.joint(n)));
                let fist = placed[hand].put(shape.joint(hand) + in_fist(wrists[i]));
                let along = (wrist - elbow)
                    .normalized()
                    .dot((fist - wrist).normalized());
                let bent = along.clamp(-1.0, 1.0).acos().to_degrees();
                assert!(bent < BENT, "{moment}: wrist {i} is bent by {bent}");
                fist
            });
            let [right, left] = held.fists();
            let off = ((ends[0] - ends[1]) * COARSE - (right - left)).length();
            assert!(off < 0.04, "{moment}: a fist is {off} m off the haft");
        }
    }
}
