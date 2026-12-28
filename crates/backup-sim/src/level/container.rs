//! What can be searched, apart from bodies.

use super::Car;
use super::upright::Upright;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// Something with things in it: a car, or whatever a level puts somewhere. The rules only know
/// where it is. What is in it is up to the pack.
#[derive(Clone, Debug, PartialEq)]
pub struct Container {
    /// The name by which the pack knows what is in it.
    pub kind: &'static str,
    /// The ground that it stands on.
    stands: Upright,
}

/// How much higher or lower than its foot somebody can be who gets at it, in metres.
const BESIDE: f32 = 1.1;

impl Container {
    /// One with its middle on the ground at a place, of this width and length, which is long in
    /// the direction of `facing`.
    pub fn new(kind: &'static str, at: Vec3, size: [f32; 2], facing: Turn) -> Self {
        Self {
            kind,
            stands: Upright::oblong(at, at.y, size, facing),
        }
    }

    pub fn of_car(car: &Car) -> Self {
        Self::new(car.kind.container(), car.at, car.kind.size(), car.facing)
    }

    /// Its middle, on the ground.
    pub fn at(&self) -> Vec3 {
        self.stands.foot
    }

    /// How far the nearest side of it is from somebody's feet, in metres, if they are about as
    /// high up.
    pub fn away(&self, feet: Vec3) -> Option<f32> {
        let is_beside = (feet.y - self.stands.foot.y).abs() < BESIDE;
        is_beside.then(|| self.stands.out_to(feet).length())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_far_away_as_its_side() {
        let at = Vec3::new(10.0, 2.0, 10.0);
        let one = Container::new("locker", at, [1.0, 4.0], Turn::from_degrees(90.0));
        for (feet, far) in [
            (Vec3::new(10.0, 2.0, 11.5), Some(1.0)),
            (Vec3::new(13.0, 2.0, 10.0), Some(1.0)),
            (Vec3::new(10.0, 3.0, 10.0), Some(0.0)),
            (Vec3::new(10.0, 5.0, 10.0), None),
        ] {
            let away = one.away(feet);
            assert_eq!(away.is_some(), far.is_some(), "{feet:?}");
            let off = away.unwrap_or(0.0) - far.unwrap_or(0.0);
            assert!(off.abs() < 1e-3, "{feet:?}: {away:?}");
        }
    }
}
