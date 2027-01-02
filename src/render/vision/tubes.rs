//! How many tubes there are before the eyes, and what of the picture is in them.

use beam::Shader;

/// How large the picture of a tube is, in halves of the height of the whole one: of several beside each other, and
/// of a single one before one eye, which leaves room for the other eye. That is in the middle too, as the hands and
/// the sights are.
const RADIUS: f32 = 0.9;
const ONE_RADIUS: f32 = 0.74;
/// How far the middle of each of two is from that of the picture. Where they meet, sights are in both.
const APART: f32 = 0.42;
/// How far the outer ones of four are from it at most, and what is left of the picture beside them.
const WIDEST: f32 = 1.2;
const BESIDE: f32 = 0.03;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tubes {
    /// Before one eye. The other one sees by itself.
    One,
    #[default]
    Two,
    /// Beside each other, for a wide picture.
    Four,
}

/// Round pictures, and the size of the whole one in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    /// How far to the right the middle of each is, in halves of the picture's height. Some can be the same.
    pub at: [f32; 4],
    pub radius: f32,
    /// How far above the middle of the picture they are, as goggles are that are turned up.
    pub raised: f32,
    pub pixels: [f32; 2],
}

impl Tubes {
    pub fn of(count: u8) -> Self {
        match count {
            1 => Self::One,
            4 => Self::Four,
            _ => Self::Two,
        }
    }

    pub fn round(self, pixels: [f32; 2]) -> Round {
        let half = pixels[0] / pixels[1].max(1.0);
        let (at, radius) = match self {
            Self::One => ([0.0; 4], ONE_RADIUS),
            Self::Two => ([-APART, -APART, APART, APART], RADIUS),
            Self::Four => {
                let far = (half - RADIUS - BESIDE).clamp(0.0, WIDEST);
                ([-far, -far / 3.0, far / 3.0, far], RADIUS)
            }
        };
        Round {
            at,
            radius,
            raised: 0.0,
            pixels,
        }
    }
}

impl Round {
    /// One in the middle.
    pub fn one(radius: f32, pixels: [f32; 2]) -> Self {
        let at = [0.0; 4];
        Self {
            at,
            radius,
            raised: 0.0,
            pixels,
        }
    }

    /// `y` is up. How far a place is from the middle of the nearest one, as a part of how large they are, as in tubes.glsl.
    pub fn outwards(&self, x: f32, y: f32) -> f32 {
        let away = self.at.map(|at| (at - x).hypot(y - self.raised));
        away.into_iter().fold(f32::MAX, f32::min) / self.radius
    }
}

/// Where a shader is told of them.
pub struct ToldTubes([i32; 4]);

impl ToldTubes {
    pub fn of(shader: &Shader) -> Self {
        Self(["tubes", "round1", "raised", "pixels"].map(|name| shader.get_location(name)))
    }

    pub fn tell(&self, shader: &Shader, round: &Round) {
        let ([tubes, size, raised, pixels], [a, b, c, d]) = (self.0, round.at);
        shader.set_vec4(tubes, a, b, c, d);
        shader.set_float(size, round.radius);
        shader.set_float(raised, round.raised);
        shader.set_vec2(pixels, round.pixels[0], round.pixels[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_are_wider_than_two_and_one_covers_the_sights() {
        for wide in [320.0, 427.0, 560.0] {
            let [one, two, four] =
                [Tubes::One, Tubes::Two, Tubes::Four].map(|tubes| tubes.round([wide, 240.0]));
            assert!(one.outwards(0.0, 0.0) < 0.6);
            assert!(two.outwards(0.0, 0.0) < 0.6);
            assert!(four.outwards(1.2, 0.0) < two.outwards(1.2, 0.0) || wide < 400.0);
            // One sees that there are two: right above and below the middle it is dark sooner than beside it.
            assert!(two.outwards(0.0, 0.85) > 1.0 && two.outwards(APART, 0.85) < 1.0);
            // Far to the sides there is still something dark.
            assert!(four.outwards(wide / 240.0, 0.0) > 1.0, "{wide}");
        }
    }
}
