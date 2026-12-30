//! Dust that hangs in the air for a moment, as whatever is behind it is drawn: things, and the sky.

use backup_sim::utils::vec3::Vec3;
use beam::Shader;

/// The most there are at once. It is the same in `hazes.glsl`.
pub const HAZES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haze {
    pub middle: Vec3,
    /// How far it gets to each side, in metres.
    pub half: Vec3,
    /// How much of it there is in a metre.
    pub thick: f32,
    /// As it is lit there. 1.0 is as bright as a screen gets.
    pub color: [f32; 3],
}

/// Where a shader keeps them.
pub struct Hazes {
    count: i32,
    all: [[i32; 3]; HAZES],
}

impl Hazes {
    pub fn of(shader: &Shader) -> Self {
        let place = |name: &str, i: usize| shader.get_location(&format!("{name}[{i}]"));
        Self {
            count: shader.get_location("hazes"),
            all: std::array::from_fn(|i| ["hazeAt", "hazeHalf", "hazeColor"].map(|n| place(n, i))),
        }
    }

    /// Have these hang there. They stay so.
    pub fn set(&self, shader: &Shader, hazes: &[Haze]) {
        shader.set_float(self.count, hazes.len().min(HAZES) as f32);
        for (haze, [at, half, color]) in hazes.iter().zip(self.all) {
            let Vec3 { x, y, z } = haze.middle;
            shader.set_vec3(at, x, y, z);
            let Vec3 { x, y, z } = haze.half;
            shader.set_vec4(half, x, y, z, haze.thick);
            let [r, g, b] = haze.color;
            shader.set_vec3(color, r, g, b);
        }
    }
}
