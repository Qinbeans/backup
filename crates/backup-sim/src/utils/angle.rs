//! Sine and cosine out of nothing but additions and multiplications.
//!
//! The standard library's come from the system and may differ in the last bit between two
//! machines, and one bit is enough for two runs of a raid to drift apart.

use crate::wire::wire;

/// A direction as a share of a full turn, in 65,536 steps. It wraps by itself, and is
/// exactly what a command carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turn(pub u16);

const STEPS: f32 = 65536.0;
const QUARTER: u16 = 1 << 14;

impl Turn {
    /// The nearest step to an angle in degrees, of any size.
    pub fn from_degrees(degrees: f32) -> Self {
        // Through i64, so that angles past a full turn wrap and do not saturate.
        Self((f64::from(degrees) / 360.0 * f64::from(STEPS)).round() as i64 as u16)
    }

    /// The direction that somebody at the origin has to look in, to see what is at `x`, `z`.
    /// None if that is where they are.
    pub fn towards(x: f32, z: f32) -> Option<Self> {
        if x == 0.0 && z == 0.0 {
            return None;
        }
        // Halving what is left of the turn: 0 is -z, and more is to the right.
        let is_right_of = |turn: Self| {
            let (sin, cos) = turn.sin_cos();
            x * cos + z * sin > 0.0
        };
        let mut turn = Self(if is_right_of(Self(0)) { 0 } else { 1 << 15 });
        for bit in (0..15).rev() {
            let further = Self(turn.0 + (1 << bit));
            if is_right_of(further) {
                turn = further;
            }
        }
        Some(turn)
    }

    /// This many steps further.
    pub fn turned(self, steps: i32) -> Self {
        Self((i32::from(self.0).wrapping_add(steps)) as u16)
    }

    /// How much a number of steps is in degrees.
    pub fn degrees(steps: i32) -> f32 {
        steps as f32 / STEPS * 360.0
    }

    pub fn sin_cos(self) -> (f32, f32) {
        // The quarter turn is exact, so only 0 to 90 degrees has to be approximated.
        let part = f32::from(self.0 % QUARTER) / f32::from(QUARTER);
        let (sin, cos) = (sin_quarter(part), sin_quarter(1.0 - part));
        match self.0 / QUARTER {
            0 => (sin, cos),
            1 => (cos, -sin),
            2 => (-sin, -cos),
            _ => (-cos, sin),
        }
    }
}

/// The sine of `part` of a quarter turn, from 0 to 1.
fn sin_quarter(part: f32) -> f32 {
    let x = part * std::f32::consts::FRAC_PI_2;
    let xx = x * x;
    let series = 1.0 / 362_880.0;
    let series = -1.0 / 5040.0 + xx * series;
    let series = 1.0 / 120.0 + xx * series;
    let series = -1.0 / 6.0 + xx * series;
    x + x * xx * series
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // to compare with
mod tests {
    use super::*;

    #[test]
    fn agrees_with_the_standard_library() {
        for step in 0..=u16::MAX {
            let (sin, cos) = Turn(step).sin_cos();
            let angle = f32::from(step) / STEPS * std::f32::consts::TAU;
            assert!((sin - angle.sin()).abs() < 1e-5, "sin of step {step}");
            assert!((cos - angle.cos()).abs() < 1e-5, "cos of step {step}");
        }
    }

    #[test]
    fn finds_its_way_back_from_a_direction() {
        for step in (0..=u16::MAX).step_by(97) {
            let (sin, cos) = Turn(step).sin_cos();
            let found = Turn::towards(sin * 3.0, -cos * 3.0).unwrap();
            let off = found.0.wrapping_sub(step) as i16;
            assert!(off.abs() <= 4, "{step}: {found:?}");
        }
        assert_eq!(Turn::towards(0.0, 0.0), None);
    }

    #[test]
    fn degrees_wrap() {
        assert_eq!(Turn::from_degrees(90.0), Turn(QUARTER));
        assert_eq!(Turn::from_degrees(-90.0), Turn(QUARTER * 3));
        assert_eq!(Turn::from_degrees(360.0 * 1000.0 + 90.0), Turn(QUARTER));
    }
}

wire!(struct Turn(one));
