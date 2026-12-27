//! What of a body a shot can hit.

use crate::health::Limb;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// A box around a limb, with the feet at the origin and the front towards -z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitBox {
    pub limb: Limb,
    pub low: Vec3,
    pub high: Vec3,
}

/// Those of one body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitBoxes([Option<HitBox>; Self::MOST]);

impl HitBoxes {
    pub const MOST: usize = 12;

    /// Any beyond [`Self::MOST`] are left out.
    pub fn new(boxes: impl IntoIterator<Item = HitBox>) -> Self {
        let mut all = Self::default();
        for (place, hit_box) in all.0.iter_mut().zip(boxes) {
            *place = Some(hit_box);
        }
        all
    }

    pub fn iter(&self) -> impl Iterator<Item = &HitBox> {
        self.0.iter().flatten()
    }

    /// Which limb is hit first, and how far away, by what flies from `from` along
    /// `direction`, if the body stands at `at` and faces `facing`.
    pub fn first_hit(
        &self,
        at: Vec3,
        facing: Turn,
        from: Vec3,
        direction: Vec3,
    ) -> Option<(f32, Limb)> {
        // As the body sees it.
        let (sin, cos) = facing.sin_cos();
        let (right, back) = (Vec3::new(cos, 0.0, sin), Vec3::new(-sin, 0.0, cos));
        let own = |v: Vec3| Vec3::new(v.dot(right), v.y, v.dot(back));
        let (from, direction) = (own(from - at), own(direction));
        let hits = self
            .iter()
            .filter_map(|hit_box| Some((hit_box.reached(from, direction)?, hit_box.limb)));
        hits.min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl HitBox {
    /// How far it is to it.
    fn reached(&self, from: Vec3, direction: Vec3) -> Option<f32> {
        let (mut enters, mut leaves) = (0.0f32, f32::INFINITY);
        for axis in 0..3 {
            let (low, high) = (self.low[axis] - from[axis], self.high[axis] - from[axis]);
            let speed = direction[axis];
            if speed == 0.0 {
                if low > 0.0 || high < 0.0 {
                    return None;
                }
                continue;
            }
            let (near, far) = (low / speed, high / speed);
            enters = enters.max(near.min(far));
            leaves = leaves.min(near.max(far));
        }
        (enters <= leaves).then_some(enters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_stays_right_however_it_is_turned() {
        // Something in its right hand only.
        let boxes = HitBoxes::new([HitBox {
            limb: Limb::Arms,
            low: Vec3::new(0.3, 1.0, -0.1),
            high: Vec3::new(0.5, 1.2, 0.1),
        }]);
        let at = Vec3::new(4.0, 0.5, 4.0);
        for (degrees, x, z) in [
            (0.0, 0.4, 0.0),
            (90.0, 0.0, 0.4),
            (180.0, -0.4, 0.0),
            (270.0, 0.0, -0.4),
        ] {
            let above = at + Vec3::new(x, 3.0, z);
            let down = Vec3::new(0.0, -1.0, 0.0);
            let hit = boxes.first_hit(at, Turn::from_degrees(degrees), above, down);
            let (away, limb) = hit.unwrap_or_else(|| panic!("missed at {degrees}"));
            assert!((away - 1.8).abs() < 1e-4 && limb == Limb::Arms, "{away}");
            let other = at + Vec3::new(-x, 3.0, -z);
            assert!(
                boxes
                    .first_hit(at, Turn::from_degrees(degrees), other, down)
                    .is_none()
            );
        }
    }

    #[test]
    fn what_is_in_front_is_hit_first_and_nothing_behind_the_gun() {
        let at = |limb, z: f32| HitBox {
            limb,
            low: Vec3::new(-0.2, 0.0, z),
            high: Vec3::new(0.2, 2.0, z + 0.2),
        };
        let boxes = HitBoxes::new([at(Limb::Torso, 0.0), at(Limb::Head, -0.3)]);
        let hit = |from: f32, direction| {
            let from = Vec3::new(0.0, 1.0, from);
            let direction = Vec3::new(0.0, 0.0, direction);
            boxes.first_hit(Vec3::ZERO, Turn::default(), from, direction)
        };
        assert_eq!(hit(-5.0, 1.0).unwrap().1, Limb::Head);
        assert_eq!(hit(5.0, -1.0).unwrap().1, Limb::Torso);
        assert_eq!(hit(5.0, 1.0), None);
    }
}
