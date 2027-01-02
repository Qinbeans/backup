//! The last step to the screen: the small picture in 15-bit colour, and the light of a sight on
//! top of it, which is far finer than one of its pixels.

use anyhow::{Context, Result};
use beam::{Color, Shader};

use super::labels;
use crate::content::pack::{Mark, Set};
use crate::render::vision::{Sees, TUBES, ToldTubes, Vision};

/// How many lines the picture of a thermal scope has.
const COARSE: f32 = 120.0;
/// How much shines around lights in night vision.
const BLOOM: f32 = 1.0;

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

/// The most waves of blasts at once. It is the same in `screen.frag`.
pub const WAVES: usize = 4;

/// A wave that runs outwards through the air and bends what is seen behind it. Places and sizes are
/// those of a reticle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wave {
    pub at: [f32; 2],
    pub radius: f32,
    pub wide: f32,
    /// How far it shifts the picture at most.
    pub shifts: f32,
}

/// The world seen a second time by whoever is dazed, over the first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Double {
    /// How far aside and up, as for a reticle.
    pub aside: [f32; 2],
    /// How much is seen of it and not of the first, from 0 to 1.
    pub seen: f32,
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
    phosphor: i32,
    bloom: i32,
    veil: i32,
    blur: i32,
    coarse: i32,
    outlines: i32,
    bare: i32,
    waves: i32,
    each_wave: [[i32; 2]; WAVES],
    doubled: i32,
    tubes: ToldTubes,
    labels: labels::Told,
}

impl ScreenShader {
    pub fn new() -> Result<Self> {
        let fragment = [
            "#version 330\n",
            TUBES,
            &labels::source(),
            include_str!("screen.frag"),
        ]
        .concat();
        let shader = beam::load_shader_from_memory(None, Some(&fragment))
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
            phosphor: shader.get_location("phosphor"),
            bloom: shader.get_location("bloom"),
            veil: shader.get_location("veil"),
            blur: shader.get_location("blur"),
            coarse: shader.get_location("coarse"),
            outlines: shader.get_location("outlines"),
            bare: shader.get_location("bare"),
            waves: shader.get_location("waves"),
            each_wave: std::array::from_fn(|i| {
                ["waveAt", "waveIs"].map(|name| shader.get_location(&format!("{name}[{i}]")))
            }),
            doubled: shader.get_location("doubled"),
            tubes: ToldTubes::of(&shader),
            labels: labels::Told::of(&shader),
            shader,
        })
    }

    /// Show the world as it is seen through this from now on.
    pub fn see(&self, vision: &Vision) {
        let (phosphor, bloom, coarse, outlines) = match vision.sees {
            Sees::Eye => ([0.0; 3], 0.0, 0.0, 0.0),
            Sees::Night {
                phosphor,
                outlines: false,
                ..
            } => (phosphor, BLOOM, 0.0, 0.0),
            Sees::Night { phosphor, .. } => (phosphor, 0.0, 0.0, 1.0),
            Sees::Heat => ([1.0; 3], 0.0, COARSE, 0.0),
        };
        let [r, g, b] = phosphor;
        let shader = &self.shader;
        shader.set_vec3(self.phosphor, r, g, b);
        shader.set_float(self.bloom, bloom);
        shader.set_float(self.veil, vision.veil);
        shader.set_float(self.blur, vision.blur);
        shader.set_float(self.coarse, coarse);
        shader.set_float(self.outlines, outlines);
        shader.set_float(self.bare, if vision.bare { 1.0 } else { 0.0 });
        self.tubes.tell(shader, &vision.round);
    }

    /// Bend the world by these from now on.
    pub fn bend(&self, waves: &[Wave]) {
        let shader = &self.shader;
        shader.set_float(self.waves, waves.len().min(WAVES) as f32);
        for (wave, [at, is]) in waves.iter().zip(self.each_wave) {
            shader.set_vec2(at, wave.at[0], wave.at[1]);
            shader.set_vec3(is, wave.radius, wave.wide, wave.shifts);
        }
    }

    /// Show the world twice from now on, or once.
    pub fn double(&self, double: Option<Double>) {
        let Double { aside, seen } = double.unwrap_or_default();
        self.shader.set_vec3(self.doubled, aside[0], aside[1], seen);
    }

    /// Write a small label from a corner in the small picture on, wherever that has the colour that comes
    /// back. There is none if there are too many already.
    pub fn label(&self, at: (f32, f32), lines: [&str; 2]) -> Option<Color> {
        self.labels.write(&self.shader, at, lines)
    }

    pub fn clear_labels(&self) {
        self.labels.clear(&self.shader);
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
