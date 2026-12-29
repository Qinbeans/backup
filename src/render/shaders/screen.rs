//! The last step to the screen: the small picture in 15-bit colour, and the light of a sight on
//! top of it, which is far finer than one of its pixels.

use anyhow::{Context, Result};
use beam::Shader;

use crate::content::pack::{Mark, Set};

/// What is seen in a sight. Places and sizes are in halves of the picture's height, from its
/// middle to the right and up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reticle {
    pub at: [f32; 2],
    /// The middle of the glass, and half of its size.
    pub glass: ([f32; 2], [f32; 2]),
    /// From 0 to 1.
    pub strength: f32,
    /// The colour of the light.
    pub light: [u8; 3],
    pub set: Set,
    /// How large a minute of angle is.
    pub minute: f32,
    /// How many times a magnifier enlarges all of it. A light is never finer than the eye sees it, and that
    /// is enlarged too.
    pub enlarged: f32,
}

pub struct ScreenShader {
    pub shader: Shader,
    at: i32,
    glass: i32,
    half: i32,
    light: i32,
    strength: i32,
    minute: i32,
    enlarged: i32,
    dot: i32,
    ring: i32,
    lines: i32,
    triangle: i32,
    cross: i32,
}

impl ScreenShader {
    pub fn new() -> Result<Self> {
        let shader = beam::load_shader_from_memory(None, Some(include_str!("screen.frag")))
            .context("the screen shader did not compile")?;
        Ok(Self {
            at: shader.get_location("at"),
            glass: shader.get_location("glass"),
            half: shader.get_location("halfGlass"),
            light: shader.get_location("light"),
            strength: shader.get_location("strength"),
            minute: shader.get_location("minute"),
            enlarged: shader.get_location("enlarged"),
            dot: shader.get_location("dotWide"),
            ring: shader.get_location("ringWide"),
            lines: shader.get_location("lines"),
            triangle: shader.get_location("triangle"),
            cross: shader.get_location("etched"),
            shader,
        })
    }

    /// Show this from now on, or nothing.
    pub fn show(&self, reticle: Option<&Reticle>) {
        let shader = &self.shader;
        let Some(reticle) = reticle else {
            shader.set_float(self.strength, 0.0);
            return;
        };
        let Reticle {
            at,
            glass: (middle, half),
            strength,
            light,
            set,
            minute,
            enlarged,
        } = *reticle;
        shader.set_float(self.strength, strength * set.bright);
        shader.set_vec2(self.at, at[0], at[1]);
        shader.set_vec2(self.glass, middle[0], middle[1]);
        shader.set_vec2(self.half, half[0], half[1]);
        let [r, g, b] = light.map(|channel| f32::from(channel) / 255.0);
        shader.set_vec3(self.light, r, g, b);
        shader.set_float(self.minute, minute);
        shader.set_float(self.enlarged, enlarged);
        shader.set_float(self.dot, set.moa);
        shader.set_float(self.ring, set.ring.unwrap_or(0.0));
        let has = |mark| if set.mark == Some(mark) { 1.0 } else { 0.0 };
        shader.set_float(self.lines, has(Mark::Lines));
        shader.set_float(self.triangle, has(Mark::Triangle));
        shader.set_float(self.cross, has(Mark::Cross));
    }
}

/// How large a minute of angle is in the middle of the world, in halves of the picture's
/// height, for a field of view in degrees. So the light covers as much of a target as it would
/// in truth.
pub fn minute(field_of_view: f32) -> f32 {
    (1.0_f32 / 60.0).to_radians().tan() / (field_of_view.to_radians() / 2.0).tan()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Someone is half a metre wide. At 50 metres that is 34 minutes.
    #[test]
    fn a_dot_covers_as_much_of_a_target_as_in_truth() {
        let field = 45.0_f32;
        let half_of_the_view = 50.0 * (field.to_radians() / 2.0).tan();
        let body = 0.5 / half_of_the_view;
        let minutes = body / minute(field);
        assert!((minutes - 34.4).abs() < 0.1, "{minutes}");
    }
}
