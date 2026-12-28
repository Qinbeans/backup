use super::{Car, Part};
use crate::utils::vec3::Vec3;

/// A car as shots and eyes meet it.
#[derive(Clone, Debug, PartialEq)]
pub struct Hull {
    at: Vec3,
    /// To its front and to its right.
    axes: [Vec3; 2],
    parts: &'static [Part],
    /// Nothing of it is further from its middle, along the ground.
    reach: f32,
}

impl Hull {
    pub fn of(car: &Car) -> Self {
        let [wide, long] = car.kind.size();
        Self {
            at: car.at,
            axes: car.axes(),
            parts: car.kind.parts(),
            reach: (wide * wide + long * long).sqrt() / 2.0,
        }
    }

    /// Where something that flies along `direction`, which is one long, comes into it before it
    /// has gone `most` metres: how far that is, and straight out of the side there. Whoever is
    /// inside of a part gets out of it.
    pub fn first_hit(&self, from: Vec3, direction: Vec3, most: f32) -> Option<(f32, Vec3)> {
        let to = from - self.at;
        // The nearest that it comes to the middle, along the ground.
        let flat = direction.x * direction.x + direction.z * direction.z;
        let along = -(to.x * direction.x + to.z * direction.z);
        let near = if flat > 0.0 {
            (along / flat).clamp(0.0, most)
        } else {
            0.0
        };
        let (x, z) = (to.x + direction.x * near, to.z + direction.z * near);
        if x * x + z * z > self.reach * self.reach {
            return None;
        }
        let [ahead, right] = self.axes;
        let local = |v: Vec3| [v.dot(right), v.y, -v.dot(ahead)];
        let (from, way) = (local(to), local(direction));
        let mut nearest = None;
        let mut most = most;
        for part in self.parts {
            if let Some((away, axis)) = enters(part, from, way).filter(|(away, _)| *away < most) {
                most = away;
                nearest = Some((away, axis));
            }
        }
        nearest.map(|(away, axis)| {
            let sign = if way[axis] > 0.0 { -1.0 } else { 1.0 };
            let normal = match axis {
                0 => right * sign,
                1 => Vec3::new(0.0, sign, 0.0),
                _ => ahead * -sign,
            };
            (away, normal)
        })
    }
}

/// How far away a line comes into a box, and along which axis.
fn enters((low, high): &Part, from: [f32; 3], way: [f32; 3]) -> Option<(f32, usize)> {
    let (mut comes, mut goes, mut axis) = (f32::NEG_INFINITY, f32::INFINITY, 0);
    for i in 0..3 {
        if way[i] == 0.0 {
            if from[i] < low[i] || from[i] > high[i] {
                return None;
            }
            continue;
        }
        let ends = [low[i], high[i]].map(|side| (side - from[i]) / way[i]);
        let (near, far) = if way[i] > 0.0 {
            (ends[0], ends[1])
        } else {
            (ends[1], ends[0])
        };
        if near > comes {
            (comes, axis) = (near, i);
        }
        goes = goes.min(far);
    }
    (comes >= 0.0 && comes < goes).then_some((comes, axis))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::car::CarKind;
    use crate::utils::angle::Turn;

    fn car(kind: CarKind, degrees: f32) -> Car {
        Car {
            kind,
            at: Vec3::new(20.0, 1.0, 20.0),
            facing: Turn::from_degrees(degrees),
            paint: 0,
        }
    }

    /// From one place beside the car to another, both to its right, up and back.
    fn is_open(car: &Car, from: [f32; 3], to: [f32; 3]) -> bool {
        let (from, to) = (car.place(from), car.place(to));
        let away = to - from;
        let hit = Hull::of(car).first_hit(from, away.normalized(), away.length());
        hit.is_none()
    }

    #[test]
    fn one_shoots_over_a_bonnet_and_below_a_car_and_not_through_it() {
        for degrees in [0.0, 37.0, 90.0, 215.0] {
            let one = car(CarKind::Saloon, degrees);
            let across = |up: f32, back: f32| is_open(&one, [3.0, up, back], [-3.0, up, back]);
            assert!(across(1.1, -1.7), "over the bonnet");
            assert!(across(1.1, 2.0), "over the boot");
            assert!(across(1.5, 0.3), "over the roof");
            assert!(across(0.12, 0.0), "below it, between the wheels");
            assert!(!across(0.12, 1.36), "a wheel");
            assert!(!across(1.1, 0.3), "through its windows");
            for back in [-2.1, 0.0, 2.1] {
                assert!(!across(0.6, back), "{back}");
            }
            assert!(across(0.6, 2.3) && across(0.6, -2.3), "past its ends");
            let lorry = car(CarKind::Lorry, degrees);
            let across = |up, back| is_open(&lorry, [3.0, up, back], [-3.0, up, back]);
            assert!(across(0.5, 0.8) && !across(0.8, 0.8) && !across(2.0, 0.8));
        }
    }

    #[test]
    fn a_shot_meets_the_side_that_it_comes_from() {
        for degrees in [0.0, 37.0, 120.0, 270.0] {
            let one = car(CarKind::Van, degrees);
            let [ahead, right] = one.axes();
            for (from, to, out, far) in [
                ([4.0, 1.0, 0.0], [0.0, 1.0, 0.0], right, 4.0 - 0.96),
                ([-4.0, 1.0, 0.0], [0.0, 1.0, 0.0], right * -1.0, 4.0 - 0.96),
                ([0.0, 0.8, -6.0], [0.0, 0.8, 0.0], ahead, 6.0 - 2.56),
                ([0.0, 0.8, 6.0], [0.0, 0.8, 0.0], ahead * -1.0, 6.0 - 2.56),
                (
                    [0.0, 5.0, 1.0],
                    [0.0, 0.0, 1.0],
                    Vec3::new(0.0, 1.0, 0.0),
                    2.6,
                ),
            ] {
                let (from, to) = (one.place(from), one.place(to));
                let hit = Hull::of(&one).first_hit(from, (to - from).normalized(), 50.0);
                let (away, normal) = hit.unwrap();
                assert!((away - far).abs() < 1e-3, "{degrees}: {away}, not {far}");
                assert!((normal - out).length() < 1e-3, "{degrees}: {normal:?}");
            }
        }
    }
}
