//! The clouds on a mountain, and dust in the air, as whatever is behind them is drawn: things, and the sky.

use backup_sim::level::clouds::{ALONG, BOTTOM, HALF, HIDES, Layer, TOP};
use backup_sim::utils::vec3::Vec3;
use beam::Shader;

/// Where they are put into a shader.
const HERE: &str = "// Here comes what is in clouds.glsl.\n";

/// Where they lie now, and their colour from above.
pub type CloudsAt = (Layer, [u8; 3]);

/// Where a shader keeps them.
pub struct Clouds {
    eye: i32,
    clouds: i32,
    color: i32,
}

/// The same shader with them and `hazes.glsl` in it. What the picture has from the rules is written before them.
pub fn with_clouds(shader: &str) -> String {
    let number = |name: &str, n: f32| format!("const float {name} = {n:?};\n");
    let along = |name: &str, [x, z]: [f32; 2]| format!("const vec2 {name} = vec2({x:?}, {z:?});\n");
    let all = [
        &number("HALF", HALF),
        &number("TOP", TOP),
        &number("BOTTOM", BOTTOM),
        &number("HIDES", HIDES),
        &along("ALONG_ONE", ALONG[0]),
        &along("ALONG_TWO", ALONG[1]),
        include_str!("clouds.glsl"),
        include_str!("hazes.glsl"),
    ];
    shader.replace(HERE, &all.concat())
}

impl Clouds {
    pub fn of(shader: &Shader) -> Self {
        Self {
            eye: shader.get_location("eye"),
            clouds: shader.get_location("clouds"),
            color: shader.get_location("cloudColor"),
        }
    }

    /// Have them lie there, as they are seen from a place. They stay so, and none is none.
    pub fn set(&self, shader: &Shader, clouds: Option<CloudsAt>, from: Vec3) {
        shader.set_vec3(self.eye, from.x, from.y, from.z);
        let Some((Layer { middle, waves }, color)) = clouds else {
            return shader.set_vec4(self.clouds, 0.0, 0.0, 0.0, 0.0);
        };
        shader.set_vec4(self.clouds, middle, waves[0], waves[1], 1.0);
        let [r, g, b] = color.map(|channel| f32::from(channel) / 255.0);
        shader.set_vec3(self.color, r, g, b);
    }
}
