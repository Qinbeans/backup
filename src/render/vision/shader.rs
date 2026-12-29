//! What the shaders of the world have to know of how it is seen.

use anyhow::{Context, Result};
use beam::Shader;

use super::{Sees, Vision};

/// Goes before every shader that draws with it.
const SHARED: &str = include_str!("vision.glsl");
const VERSION: &str = "#version 330\n";
/// The noise is another one so many times a second, and begins again before the numbers get too large.
const PICTURES: f32 = 24.0;
const AGAIN: f32 = 97.0;

/// The whole of a fragment shader that is written without its first line.
pub fn whole(fragment: &str) -> String {
    [VERSION, SHARED, fragment].concat()
}

/// Where a shader is told of it.
pub struct Told {
    gain: i32,
    phosphor: i32,
    thermal: i32,
    grain: i32,
}

impl Told {
    pub fn of(shader: &Shader) -> Self {
        let of = |name| shader.get_location(name);
        Self {
            gain: of("gain"),
            phosphor: of("phosphor"),
            thermal: of("thermal"),
            grain: of("grain"),
        }
    }

    /// `time` is in seconds.
    pub fn tell(&self, shader: &Shader, vision: &Vision, time: f32) {
        let (gain, phosphor, thermal) = match vision.sees {
            Sees::Eye => (0.0, [0.0; 3], 0.0),
            Sees::Night { gain, phosphor } => (gain, phosphor, 0.0),
            Sees::Heat => (0.0, [0.0; 3], 1.0),
        };
        shader.set_float(self.gain, gain);
        let [r, g, b] = phosphor;
        shader.set_vec3(self.phosphor, r, g, b);
        shader.set_float(self.thermal, thermal);
        shader.set_float(self.grain, (time * PICTURES).floor() % AGAIN);
    }
}

/// Draws the sky.
pub struct SkyShader {
    pub shader: Shader,
    told: Told,
}

impl SkyShader {
    pub fn new() -> Result<Self> {
        let shader = beam::load_shader_from_memory(None, Some(&whole(include_str!("sky.frag"))))
            .context("the shader of the sky did not compile")?;
        Ok(Self {
            told: Told::of(&shader),
            shader,
        })
    }

    pub fn see(&self, vision: &Vision, time: f32) {
        self.told.tell(&self.shader, vision, time);
    }
}
