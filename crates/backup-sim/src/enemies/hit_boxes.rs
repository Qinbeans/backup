//! What of a body a shot can hit.

use crate::health::{Health, Limb, Side, Wound};
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// A box around a limb, with the feet at the origin and the front towards -z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitBox {
    pub limb: Limb,
    pub low: Vec3,
    pub high: Vec3,
    /// What is in front of it for good.
    pub guard: Option<Guard>,
    /// How many times as much a hit there does. More than 1 is a weak point.
    pub times: u8,
    pub serves: Serves,
    /// It is a forearm or a shin, which nothing worn for arms or legs covers.
    pub bare: bool,
}

/// What else a part is good for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Serves {
    #[default]
    Nothing,
    /// It is held in front of the others, and at times put aside.
    Cover,
    /// Its current comes out of it, until it breaks.
    Coils,
}

/// Plate that takes a share of each hit, and does not wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guard {
    /// In percent.
    pub stops: u8,
    /// The most that something can pierce and still be stopped.
    pub rating: u8,
}

/// What a blow does to a head, in percent. Also the heaviest gun takes two for a bare one.
const STUNS: u16 = 110;

/// Of what pierces more than that, only this part of the share is stopped.
const PIERCED: u32 = 5;

impl Guard {
    fn stopped(self, damage: u16, penetration: u8) -> u16 {
        let share = u32::from(damage) * u32::from(self.stops.min(100)) / 100;
        let is_pierced = penetration > self.rating;
        (if is_pierced { share / PIERCED } else { share }) as u16
    }
}

/// Those of one body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitBoxes([Option<HitBox>; Self::MOST]);

impl HitBoxes {
    pub const MOST: usize = 14;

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

    /// The same as [`Self::first`], but only which limb it is.
    pub fn first_hit(
        &self,
        at: Vec3,
        facing: Turn,
        from: Vec3,
        direction: Vec3,
    ) -> Option<(f32, Limb)> {
        let first = self.first(at, facing, from, direction);
        first.map(|(away, hit_box)| (away, hit_box.limb))
    }

    /// Which box is hit first, and how far away, by what flies from `from` along
    /// `direction`, if the body stands at `at` and faces `facing`.
    pub fn first(
        &self,
        at: Vec3,
        facing: Turn,
        from: Vec3,
        direction: Vec3,
    ) -> Option<(f32, &HitBox)> {
        self.first_of(at, facing, from, direction, 100)
    }

    /// The same, but only so many percent of what covers the others are there, from the bottom up.
    pub(super) fn first_of(
        &self,
        at: Vec3,
        facing: Turn,
        from: Vec3,
        direction: Vec3,
        covered: u8,
    ) -> Option<(f32, &HitBox)> {
        // As the body sees it.
        let (sin, cos) = facing.sin_cos();
        let (right, back) = (Vec3::new(cos, 0.0, sin), Vec3::new(-sin, 0.0, cos));
        let own = |v: Vec3| Vec3::new(v.dot(right), v.y, v.dot(back));
        let (from, direction) = (own(from - at), own(direction));
        let hits = self
            .iter()
            .filter(|hit_box| covered > 0 || hit_box.serves != Serves::Cover)
            .filter_map(|hit_box| Some((hit_box.left(covered).reached(from, direction)?, hit_box)));
        hits.min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl HitBox {
    pub fn new(limb: Limb, low: Vec3, high: Vec3) -> Self {
        Self {
            limb,
            low,
            high,
            guard: None,
            times: 1,
            serves: Serves::Nothing,
            bare: false,
        }
    }

    pub fn is_weak(&self) -> bool {
        self.times > 1
    }

    /// What is there of it if only so many percent of what covers the others are.
    fn left(mut self, covered: u8) -> Self {
        if self.serves == Serves::Cover {
            self.high.y = self.low.y + (self.high.y - self.low.y) * f32::from(covered) / 100.0;
        }
        self
    }

    /// What a hit there does to somebody with this health.
    pub(crate) fn hurt(
        &self,
        health: &mut Health,
        side: Side,
        damage: u16,
        penetration: u8,
    ) -> Wound {
        let damage = damage.saturating_mul(self.times.into());
        let stops = |guard: Guard| guard.stopped(damage, penetration);
        let stopped = self.guard.map_or(0, stops);
        let wound = match self.bare {
            true => health.bare(self.limb, damage - stopped),
            false => health.hurt(self.limb, side, damage - stopped, penetration),
        };
        Wound {
            stopped: wound.stopped + stopped,
            ..wound
        }
    }

    /// The same for a blow with something blunt.
    pub(crate) fn club(&self, health: &mut Health, side: Side, damage: u16) -> Wound {
        let damage = damage.saturating_mul(self.times.into());
        let damage = match self.limb {
            Limb::Head => (u32::from(damage) * u32::from(STUNS) / 100) as u16,
            _ => damage,
        };
        let stopped = self.guard.map_or(0, |guard| guard.stopped(damage, 0));
        let wound = match self.bare {
            true => health.bare(self.limb, damage - stopped),
            false => health.club(self.limb, side, damage - stopped),
        };
        Wound {
            stopped: wound.stopped + stopped,
            ..wound
        }
    }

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

wire!(struct HitBox { limb, low, high, guard, times, serves, bare });
wire!(
    enum Serves {
        Nothing,
        Cover,
        Coils,
    }
);
wire!(struct Guard { stops, rating });
wire!(struct HitBoxes(one));

#[cfg(test)]
mod tests {
    use super::*;
    use crate::health::{Armour, Region};

    #[test]
    fn right_stays_right_however_it_is_turned() {
        // Something in its right hand only.
        let boxes = HitBoxes::new([HitBox::new(
            Limb::RightArm,
            Vec3::new(0.3, 1.0, -0.1),
            Vec3::new(0.5, 1.2, 0.1),
        )]);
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
            assert!(
                (away - 1.8).abs() < 1e-4 && limb == Limb::RightArm,
                "{away}"
            );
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
        let at = |limb, z: f32| {
            let (low, high) = (Vec3::new(-0.2, 0.0, z), Vec3::new(0.2, 2.0, z + 0.2));
            HitBox::new(limb, low, high)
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

    /// Sleeves and the skirt of a vest end at the elbows and above the knees.
    #[test]
    fn what_is_worn_on_the_legs_leaves_the_shins_bare() {
        let thigh = HitBox::new(Limb::LeftLeg, Vec3::ZERO, Vec3::ZERO);
        let shin = HitBox {
            bare: true,
            ..thigh
        };
        let mut covered = Health::default();
        covered.armour[Region::Legs as usize] = Armour {
            holds: 200,
            rating: 26,
        };
        for (part, through) in [(thigh, 0), (shin, 30)] {
            let wound = part.hurt(&mut covered, Side::Front, 30, 5);
            assert_eq!((wound.damage, wound.stopped), (through, 30 - through));
        }
        assert_eq!(covered.armour[Region::Legs as usize].holds, 170);
    }

    #[test]
    fn plate_stops_what_does_not_pierce_it_and_a_weak_point_is_none() {
        let part = HitBox::new(Limb::Torso, Vec3::ZERO, Vec3::ZERO);
        let plate = HitBox {
            guard: Some(Guard {
                stops: 80,
                rating: 40,
            }),
            ..part
        };
        let hurt = |hit_box: HitBox, penetration| {
            let wound = hit_box.hurt(&mut Health::default(), Side::Front, 40, penetration);
            (wound.damage, wound.stopped)
        };
        assert_eq!(hurt(part, 20), (40, 0));
        assert_eq!(hurt(plate, 20), (8, 32));
        assert_eq!(hurt(plate, 41), (34, 6));
        assert_eq!(hurt(HitBox { times: 3, ..part }, 0), (120, 0));
        let club = |hit_box: HitBox| {
            let wound = hit_box.club(&mut Health::default(), Side::Front, 30);
            (wound.damage, wound.stopped)
        };
        let head = HitBox {
            limb: Limb::Head,
            ..part
        };
        assert_eq!([part, plate, head].map(club), [(30, 0), (6, 24), (33, 0)]);
    }
}
