use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::Shader;

use crate::config::constants::PICTURE_HEIGHT;

/// Draws something close to the eye, inside a panel.
pub struct CloseShader {
    pub shader: Shader,
    within: i32,
    lamp: i32,
    glass: i32,
}

impl CloseShader {
    pub fn new() -> Result<Self> {
        let shader = beam::load_shader_from_memory(
            Some(include_str!("close.vert")),
            Some(concat!(
                "#version 330\n",
                include_str!("dither.glsl"),
                include_str!("close.frag")
            )),
        )
        .context("the shader for what is close did not compile")?;
        shader.set_float(shader.get_location("height"), PICTURE_HEIGHT as f32);
        Ok(Self {
            within: shader.get_location("within"),
            lamp: shader.get_location("lamp"),
            glass: shader.get_location("glass"),
            shader,
        })
    }

    /// Nothing is drawn outside of this, in pixels of the small picture.
    pub fn within(&self, left: f32, top: f32, right: f32, bottom: f32) {
        self.shader.set_vec4(self.within, left, top, right, bottom);
    }

    /// Have it on the glass of an old computer, with this much of the green of that, from 0 to 1.
    pub fn behind_glass(&self, green: f32) {
        self.shader.set_float(self.glass, green);
    }

    pub fn light_from(&self, way: Vec3) {
        self.shader.set_vec3(self.lamp, way.x, way.y, way.z);
    }
}
