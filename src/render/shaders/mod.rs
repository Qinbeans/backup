//! The PS1 look: wobble, swim, fog, and 15-bit colour.

mod close;
mod picture;
mod screen;

use anyhow::{Context, Result};
use backup_sim::level::clouds::{ALONG, BOTTOM, HALF, HIDES, Layer, TOP};
use backup_sim::utils::vec3::Vec3;
use beam::{Manager, Shader};

pub use close::CloseShader;
pub use picture::{PictureLook, PictureShader};
pub use screen::{Reticle, ScreenShader, minute};

/// Where that is put into the shader for everything.
const CLOUDS: &str = "// Here comes what is in clouds.glsl.\n";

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
    /// Mist that lies low: up to which height, over how many metres it fades there, and how much
    /// of what is far away it hides, from 0, none.
    pub mist: [f32; 3],
}

/// Draws everything 3D. One program for all of it, so its uniforms are set once a frame.
pub struct WorldShader {
    pub shader: Shader,
    screen: i32,
    wobble: i32,
    swim: i32,
    fog_color: i32,
    fog_range: i32,
    mist: i32,
    time: i32,
    flash: i32,
    glow_at: i32,
    glow_color: i32,
    fire_at: i32,
    fire_color: i32,
    torch_at: i32,
    torch_ahead: i32,
    torch_color: i32,
    other_at: i32,
    other_ahead: i32,
    other_color: i32,
    other_reach: i32,
    eye: i32,
    clouds: i32,
    cloud_color: i32,
}

/// What the picture of the clouds has from the rules, and how they are drawn.
fn clouds() -> String {
    let number = |name: &str, n: f32| format!("const float {name} = {n:?};\n");
    let along = |name: &str, [x, z]: [f32; 2]| format!("const vec2 {name} = vec2({x:?}, {z:?});\n");
    [
        &number("HALF", HALF),
        &number("TOP", TOP),
        &number("BOTTOM", BOTTOM),
        &number("HIDES", HIDES),
        &along("ALONG_ONE", ALONG[0]),
        &along("ALONG_TWO", ALONG[1]),
        include_str!("clouds.glsl"),
    ]
    .concat()
}

impl WorldShader {
    /// Needs a window, as everything on the graphics card does.
    pub fn new() -> Result<Self> {
        let own = include_str!("world.frag");
        let fragment = ["#version 330\n", &own.replace(CLOUDS, &clouds())].concat();
        let shader =
            beam::load_shader_from_memory(Some(include_str!("world.vert")), Some(&fragment))
                .context("the world shader did not compile")?;
        Ok(Self {
            screen: shader.get_location("screen"),
            wobble: shader.get_location("wobble"),
            swim: shader.get_location("swim"),
            fog_color: shader.get_location("fogColor"),
            fog_range: shader.get_location("fogRange"),
            mist: shader.get_location("mist"),
            time: shader.get_location("time"),
            flash: shader.get_location("flash"),
            glow_at: shader.get_location("glowAt"),
            glow_color: shader.get_location("glowColor"),
            fire_at: shader.get_location("fireAt"),
            fire_color: shader.get_location("fireColor"),
            torch_at: shader.get_location("torchAt"),
            torch_ahead: shader.get_location("torchAhead"),
            torch_color: shader.get_location("torchColor"),
            other_at: shader.get_location("otherAt"),
            other_ahead: shader.get_location("otherAhead"),
            other_color: shader.get_location("otherColor"),
            other_reach: shader.get_location("otherReach"),
            eye: shader.get_location("eye"),
            clouds: shader.get_location("clouds"),
            cloud_color: shader.get_location("cloudColor"),
            shader,
        })
    }

    /// Have clouds of this colour lie there, as they are seen from a place. They stay so, and none is none.
    pub fn clouds(&self, layer: Option<Layer>, color: [u8; 3], from: Vec3) {
        let ([one, two], middle) = layer.map_or(([0.0; 2], 0.0), |all| (all.waves, all.middle));
        let is_there = f32::from(u8::from(layer.is_some()));
        self.shader
            .set_vec4(self.clouds, middle, one, two, is_there);
        let [r, g, b] = color.map(|channel| f32::from(channel) / 255.0);
        self.shader.set_vec3(self.cloud_color, r, g, b);
        self.shader.set_vec3(self.eye, from.x, from.y, from.z);
    }

    /// Light everything up from the muzzle, from 0, not at all, to 1. It stays so.
    pub fn flash(&self, strength: f32) {
        self.shader.set_float(self.flash, strength);
    }

    /// Let water flow on until so many seconds have passed.
    pub fn time(&self, seconds: f32) {
        self.shader.set_float(self.time, seconds);
    }

    /// Light everything around a place in this colour, where 1.0 is as bright as things are
    /// painted. It stays so, and black is none.
    pub fn glow(&self, at: Vec3, [r, g, b]: [f32; 3]) {
        self.shader.set_vec3(self.glow_at, at.x, at.y, at.z);
        self.shader.set_vec3(self.glow_color, r, g, b);
    }

    /// The same for fire, beside whatever else glows.
    pub fn fire(&self, at: Vec3, [r, g, b]: [f32; 3]) {
        self.shader.set_vec3(self.fire_at, at.x, at.y, at.z);
        self.shader.set_vec3(self.fire_color, r, g, b);
    }

    /// Point a torch from a place in a direction, which is one long. It stays so, and black is
    /// none.
    pub fn torch(&self, at: Vec3, ahead: Vec3, [r, g, b]: [f32; 3]) {
        self.shader.set_vec3(self.torch_at, at.x, at.y, at.z);
        self.shader
            .set_vec3(self.torch_ahead, ahead.x, ahead.y, ahead.z);
        self.shader.set_vec3(self.torch_color, r, g, b);
    }

    /// The same for the torch of somebody else, which shines on something so many metres away. None is
    /// off.
    pub fn other_torch(&self, torch: Option<([Vec3; 2], [f32; 3], f32)>) {
        let ([at, ahead], [r, g, b], reach) = torch.unwrap_or_default();
        self.shader.set_vec3(self.other_at, at.x, at.y, at.z);
        self.shader
            .set_vec3(self.other_ahead, ahead.x, ahead.y, ahead.z);
        self.shader.set_vec3(self.other_color, r, g, b);
        self.shader.set_float(self.other_reach, reach);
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
        let [up_to, fades, hides] = look.mist;
        shader.set_vec3(self.mist, up_to, fades, hides);
    }
}
