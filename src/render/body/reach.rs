//! The other hand on a gun. The clips are made for one gun, and others are held further ahead or
//! nearer: so the arm bends until the hand is where this one is held.

use backup_sim::utils::vec3::Vec3;

use super::Body;
use crate::content::models::{Placed, Shape};
use crate::utils::rotation::Rotation;

/// How far an arm is stretched at most, as a part of its length.
const STRETCHED: f32 = 0.98;
/// In how many steps a place nearer to the grip is tried, if it does not reach that far.
const TRIES: u8 = 20;

/// The shortest turn from one direction to another.
pub(super) fn between(from: Vec3, to: Vec3) -> Rotation {
    let (from, to) = (from.normalized(), to.normalized());
    let axis = from.cross(to);
    let long = axis.length();
    if long < 1e-5 {
        return Rotation::NONE;
    }
    let degrees = long.atan2(from.dot(to)).to_degrees();
    Rotation::of_one(axis * (degrees / long))
}

/// Where the elbow goes, for a hand that is so far from the shoulder, on the side where it is now.
pub(super) fn elbow(shoulder: Vec3, now: Vec3, hand: Vec3, [upper, lower]: [f32; 2]) -> Vec3 {
    let way = hand - shoulder;
    let long = way.length().max(0.01);
    let ahead = way * (1.0 / long);
    let along = (upper * upper - lower * lower + long * long) / (2.0 * long);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let aside = now - shoulder;
    let aside = aside - ahead * aside.dot(ahead);
    let aside = match aside.length() > 0.01 {
        true => aside.normalized(),
        // An arm that is straight bends down.
        false => {
            let down = Vec3::new(0.0, -1.0, 0.0);
            (down - ahead * down.dot(ahead)).normalized()
        }
    };
    shoulder + ahead * along + aside * out
}

/// Bend the left arm so that its hand is at the furthest of these places that it reaches, or `much`
/// of the way there. They are in voxels of the whole.
fn reach(shape: &Shape, moved: &mut [Placed], places: impl Iterator<Item = Vec3>, much: f32) {
    let find = |name: &str| shape.pieces.iter().position(|piece| piece.name == name);
    let names = ["torso", "arm_left", "forearm_left", "hand_left"];
    let [Some(torso), Some(arm), Some(forearm), Some(hand)] = names.map(find) else {
        return;
    };
    let placed = shape.placed(moved);
    let joint = |piece: usize| placed[piece].put(shape.joint(piece));
    let (shoulder, bent, wrist) = (joint(arm), joint(forearm), joint(hand));
    let long = [(bent - shoulder).length(), (wrist - bent).length()];
    let most = (long[0] + long[1]) * STRETCHED;
    let least = (long[0] - long[1]).abs() * 1.05;
    let mut nearest: Option<Vec3> = None;
    for place in places {
        let away = (place - shoulder).length();
        if nearest.is_none_or(|before| (before - shoulder).length() > away) {
            nearest = Some(place);
        }
        if away <= most {
            break;
        }
    }
    let Some(place) = nearest else { return };
    let way = place - shoulder;
    let place = shoulder + way.normalized() * way.length().clamp(least, most);

    let elbow = elbow(shoulder, bent, place, long);
    let first = between(bent - shoulder, elbow - shoulder);
    let second = between(first.turn(wrist - bent), place - elbow);
    let of_arm = placed[arm].turn.then(first);
    let of_forearm = placed[forearm].turn.then(first).then(second);
    for (piece, turn) in [
        (arm, of_arm.then(placed[torso].turn.back())),
        (forearm, of_forearm.then(of_arm.back())),
    ] {
        let way = moved[piece].turn.back().then(turn).as_one();
        moved[piece].turn = moved[piece].turn.then(Rotation::of_one(way * much));
    }
}

impl Body {
    /// Take the gun with the left hand as well, `much` from 0 to 1. `held` is where, in metres from
    /// the grip, and `rolled` how far the gun is rolled over in the right one.
    pub fn take_with_both(&self, moved: &mut [Placed], held: Vec3, rolled: f32, much: f32) {
        let Some(own) = self.held.as_ref().filter(|_| much > 0.0) else {
            return;
        };
        let hand = self.shape.placed(moved)[own.piece];
        let turn = in_hand(rolled).then(hand.turn);
        let grip = hand.put(own.hand);
        // Nearer to the grip, but as far below the barrel.
        let places = (0..=TRIES).map(|n| {
            let part = 1.0 - f32::from(n) / f32::from(TRIES);
            let at = Vec3::new(held.x, held.y, held.z * part);
            grip + turn.turn(at) * (1.0 / self.voxel)
        });
        reach(&self.shape, moved, places, much);
    }
}

/// How a gun is turned in a hand that hangs: at rest what is in it points down.
pub(super) fn in_hand(rolled: f32) -> Rotation {
    Rotation::about(2, rolled).then(Rotation::about(0, -90.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::outfit::Outfit;

    fn left(shape: &Shape, moved: &[Placed]) -> [Vec3; 3] {
        let placed = shape.placed(moved);
        ["arm_left", "forearm_left", "hand_left"].map(|name| {
            let piece = shape.pieces.iter().position(|piece| piece.name == name);
            let piece = piece.unwrap();
            placed[piece].put(shape.joint(piece))
        })
    }

    /// The body of a player as they have their gun ready.
    fn ready() -> (Shape, Vec<Placed>) {
        let shape = Outfit::default().shape().unwrap();
        let clip = shape.clip("ready").unwrap();
        let pieces = shape.pieces.iter();
        let moved = pieces.map(|piece| clip.moved(&piece.name, 0.0).unwrap_or(Placed::AT_REST));
        let moved = moved.collect();
        (shape, moved)
    }

    #[test]
    fn the_hand_gets_to_where_it_is_sent_and_the_arm_keeps_its_length() {
        let (shape, before) = ready();
        let [shoulder, elbow, wrist] = left(&shape, &before);
        let long = [(elbow - shoulder).length(), (wrist - elbow).length()];
        for by in [[0.0, 0.0, -3.0], [3.0, 2.0, 1.0], [-2.0, -4.0, 2.0]] {
            let [x, y, z] = by;
            let place = wrist + Vec3::new(x, y, z);
            let mut moved = before.clone();
            reach(&shape, &mut moved, [place].into_iter(), 1.0);
            let now = left(&shape, &moved);
            assert!(
                (now[2] - place).length() < 0.05,
                "{by:?}: {now:?}, {place:?}"
            );
            assert!((now[0] - shoulder).length() < 0.01);
            let is = [(now[1] - now[0]).length(), (now[2] - now[1]).length()];
            assert!((is[0] - long[0]).abs() + (is[1] - long[1]).abs() < 0.01);
        }
    }

    #[test]
    fn it_takes_the_furthest_place_that_it_reaches() {
        let (shape, mut moved) = ready();
        let [shoulder, _, wrist] = left(&shape, &moved);
        let far = shoulder + Vec3::new(0.0, 0.0, -60.0);
        reach(&shape, &mut moved, [far, wrist].into_iter(), 1.0);
        assert!((left(&shape, &moved)[2] - wrist).length() < 0.05);
        reach(&shape, &mut moved, [far].into_iter(), 1.0);
        let [_, _, hand] = left(&shape, &moved);
        assert!(hand.z < shoulder.z - 15.0, "as far as it goes: {hand:?}");
    }

    #[test]
    fn nothing_moves_if_it_is_there_already() {
        let (shape, mut moved) = ready();
        let before = left(&shape, &moved);
        reach(&shape, &mut moved, [before[2]].into_iter(), 1.0);
        let now = left(&shape, &moved);
        assert!((0..3).all(|i| (now[i] - before[i]).length() < 0.05));
    }
}
