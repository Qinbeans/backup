//! What the shaders of the world have to know of how it is seen.

use beam::Shader;

use super::tubes::ToldTubes;
use super::{Sees, Vision};

/// These go before every shader that draws with it.
pub const TUBES: &str = include_str!("tubes.glsl");
const SHARED: &str = include_str!("vision.glsl");
const VERSION: &str = "#version 330\n";
/// The noise is another one so many times a second, and begins again before the numbers get too large.
const PICTURES: f32 = 24.0;
const AGAIN: f32 = 97.0;
/// How much more noise the picture of a single tube has.
const ONE_NOISY: f32 = 1.6;

/// The whole of a fragment shader that is written without its first line.
pub fn whole(fragment: &str) -> String {
    [VERSION, TUBES, SHARED, fragment].concat()
}

/// Where a shader is told of it.
pub struct Told {
    gain: i32,
    phosphor: i32,
    thermal: i32,
    outlines: i32,
    grain: i32,
    noisy: i32,
    bare: i32,
    tubes: ToldTubes,
}

impl Told {
    pub fn of(shader: &Shader) -> Self {
        let of = |name| shader.get_location(name);
        Self {
            gain: of("gain"),
            phosphor: of("phosphor"),
            thermal: of("thermal"),
            outlines: of("outlines"),
            grain: of("grain"),
            noisy: of("noisy"),
            bare: of("bare"),
            tubes: ToldTubes::of(shader),
        }
    }

    /// `time` is in seconds.
    pub fn tell(&self, shader: &Shader, vision: &Vision, time: f32) {
        let (gain, phosphor, thermal, outlines) = match vision.sees {
            Sees::Eye => (0.0, [0.0; 3], 0.0, 0.0),
            Sees::Night {
                gain,
                phosphor,
                outlines: false,
            } => (gain, phosphor, 0.0, 0.0),
            // The colours come with the edges, in screen.frag.
            Sees::Night { gain, .. } => (gain, [1.0; 3], 0.0, 1.0),
            Sees::Heat => (0.0, [0.0; 3], 1.0, 0.0),
        };
        shader.set_float(self.gain, gain);
        let [r, g, b] = phosphor;
        shader.set_vec3(self.phosphor, r, g, b);
        shader.set_float(self.thermal, thermal);
        shader.set_float(self.outlines, outlines);
        shader.set_float(self.noisy, if vision.bare { ONE_NOISY } else { 1.0 });
        shader.set_float(self.bare, if vision.bare { 1.0 } else { 0.0 });
        self.tubes.tell(shader, &vision.round);
        shader.set_float(self.grain, (time * PICTURES).floor() % AGAIN);
    }
}
