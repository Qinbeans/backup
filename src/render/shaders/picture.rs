use anyhow::{Context, Result};
use beam::Shader;

use crate::config::constants::PICTURE_HEIGHT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PictureLook {
    /// From 0, clean, to 1, a very bad camera.
    pub noise: f32,
    /// How much is left of the screen's own green, from 0 to 1.
    pub green: f32,
    /// How much higher something is drawn for being further away.
    pub lean: f32,
}

/// Draws models as pictures on an old computer. What is set counts for everything drawn
/// with it, so pictures that appear at different times need one each.
pub struct PictureShader {
    pub shader: Shader,
    drawn: i32,
}

impl PictureShader {
    /// `field_of_view` is that of the camera, in degrees.
    pub fn new(look: PictureLook, field_of_view: f32) -> Result<Self> {
        let shader = beam::load_shader_from_memory(
            Some(include_str!("picture.vert")),
            Some(concat!(
                "#version 330\n",
                include_str!("dither.glsl"),
                include_str!("picture.frag")
            )),
        )
        .context("the picture shader did not compile")?;
        shader.set_float(shader.get_location("height"), PICTURE_HEIGHT as f32);
        for (name, value) in [
            ("noise", look.noise),
            ("green", look.green),
            ("lean", look.lean),
        ] {
            shader.set_float(shader.get_location(name), value);
        }
        let zoom = 1.0 / (field_of_view.to_radians() / 2.0).tan();
        shader.set_float(shader.get_location("zoom"), zoom);
        Ok(Self {
            drawn: shader.get_location("drawn"),
            shader,
        })
    }

    /// Between the left and the right of an area, only show what is in it. That is from its top left
    /// to its bottom right corner, in pixels of the small picture.
    pub fn keep_in(&self, from: (f32, f32), to: (f32, f32)) {
        let shader = &self.shader;
        shader.set_vec2(shader.get_location("windowFrom"), from.0, from.1);
        shader.set_vec2(shader.get_location("windowTo"), to.0, to.1);
    }

    /// Show it down to this height, in pixels of the small picture.
    pub fn draw_to(&self, height: f32) {
        self.shader.set_float(self.drawn, height);
    }
}
