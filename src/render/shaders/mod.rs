//! The PS1 look: wobble, swim, fog, and 15-bit colour.

mod picture;

use anyhow::{Context, Result};
use beam::{Manager, Shader};

pub use picture::{PictureLook, PictureShader};

/// How strong the effects are, and how far one can see.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The grid vertices snap to, in pixels of the small picture. 0 is off.
    pub wobble: f32,
    /// From 0, off, to 1, as strong as on a PS1.
    pub swim: f32,
    pub fog_color: [u8; 3],
    /// Where the fog starts and where it hides everything, in metres.
    pub fog_range: [f32; 2],
}

/// Draws everything 3D. One program for all of it, so its uniforms are set once a frame.
pub struct WorldShader {
    pub shader: Shader,
    screen: i32,
    wobble: i32,
    swim: i32,
    fog_color: i32,
    fog_range: i32,
    flash: i32,
}

impl WorldShader {
    /// Needs a window, as everything on the graphics card does.
    pub fn new() -> Result<Self> {
        let shader = beam::load_shader_from_memory(
            Some(include_str!("world.vert")),
            Some(include_str!("world.frag")),
        )
        .context("the world shader did not compile")?;
        Ok(Self {
            screen: shader.get_location("screen"),
            wobble: shader.get_location("wobble"),
            swim: shader.get_location("swim"),
            fog_color: shader.get_location("fogColor"),
            fog_range: shader.get_location("fogRange"),
            flash: shader.get_location("flash"),
            shader,
        })
    }

    /// Light everything up from the muzzle, from 0, not at all, to 1. It stays so.
    pub fn flash(&self, strength: f32) {
        self.shader.set_float(self.flash, strength);
    }

    /// Set it up for the coming frame. The window may have changed shape since the last.
    pub fn apply(&self, look: &Look, manager: &Manager) {
        let (width, height) = (manager.get_screen_width(), manager.get_screen_height());
        let shader = &self.shader;
        shader.set_vec2(self.screen, width as f32, height as f32);
        shader.set_float(self.wobble, look.wobble);
        shader.set_float(self.swim, look.swim);
        let [r, g, b] = look.fog_color.map(|channel| f32::from(channel) / 255.0);
        shader.set_vec3(self.fog_color, r, g, b);
        shader.set_vec2(self.fog_range, look.fog_range[0], look.fog_range[1]);
    }
}

/// Brings the finished picture down to 15-bit colour while it is scaled up.
pub fn screen_shader() -> Result<Shader> {
    beam::load_shader_from_memory(None, Some(include_str!("screen.frag")))
        .context("the screen shader did not compile")
}
