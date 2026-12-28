//! The last step to the screen: the small picture in 15-bit colour, and the light of a sight on
//! top of it, which is far finer than one of its pixels.

use anyhow::{Context, Result};
use beam::Shader;

use crate::content::pack::{Dot, Mark};

/// What is seen in a sight. Places and sizes are in halves of the picture's height, from its
/// middle to the right and up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reticle {
    pub at: [f32; 2],
    /// The middle of the glass, and half of its size.
    pub glass: ([f32; 2], [f32; 2]),
    /// From 0 to 1.
    pub strength: f32,
    pub dot: Dot,
}

pub struct ScreenShader {
    pub shader: Shader,
    at: i32,
    glass: i32,
    half: i32,
    light: i32,
    strength: i32,
    minute: i32,
    dot: i32,
    ring: i32,
    lines: i32,
    triangle: i32,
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
            dot: shader.get_location("dotWide"),
            ring: shader.get_location("ringWide"),
            lines: shader.get_location("lines"),
            triangle: shader.get_location("triangle"),
            shader,
        })
    }

    /// Show this from now on, or nothing. `field_of_view` is that of the world, in degrees, so
    /// that the light covers as much of a target as it would in truth.
    pub fn show(&self, reticle: Option<&Reticle>, field_of_view: f32) {
        let shader = &self.shader;
        let Some(reticle) = reticle else {
            shader.set_float(self.strength, 0.0);
            return;
        };
        let Reticle {
            at,
            glass: (middle, half),
            strength,
            dot,
        } = *reticle;
        shader.set_float(self.strength, strength);
        shader.set_vec2(self.at, at[0], at[1]);
        shader.set_vec2(self.glass, middle[0], middle[1]);
        shader.set_vec2(self.half, half[0], half[1]);
        let [r, g, b] = dot.light.map(|channel| f32::from(channel) / 255.0);
        shader.set_vec3(self.light, r, g, b);
        shader.set_float(self.minute, minute(field_of_view));
        shader.set_float(self.dot, dot.moa);
        shader.set_float(self.ring, dot.ring.unwrap_or(0.0));
        let has = |mark| if dot.mark == Some(mark) { 1.0 } else { 0.0 };
        shader.set_float(self.lines, has(Mark::Lines));
        shader.set_float(self.triangle, has(Mark::Triangle));
    }
}

/// How large a minute of angle is in the middle, in halves of the picture's height.
fn minute(field_of_view: f32) -> f32 {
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
