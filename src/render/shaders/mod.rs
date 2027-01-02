//! The PS1 look: wobble, swim, fog, and 15-bit colour.

mod close;
mod clouds;
mod flat;
mod hazes;
mod labels;
mod picture;
mod screen;

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Manager, Shader};

pub use close::CloseShader;
pub use clouds::{Clouds, CloudsAt, with_clouds};
pub use flat::flat;
pub use hazes::{HAZES, Haze, Hazes};
pub use labels::{LETTER, LETTERS};
pub use picture::{PictureLook, PictureShader};
pub use screen::{Double, Reticle, ScreenShader, WAVES, Wave, minute};

use super::vision::{Told, Vision, whole};
use crate::storage::file::Advice;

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
    /// What comes from everywhere on a level: outdoors, and where no daylight gets to.
    pub light: [f32; 3],
    pub inside: [f32; 3],
    /// What comes from the sun or the moon, and how much of its way over the sky is done, from 0 to 1.
    pub shines: [f32; 3],
    pub way: f32,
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
    around: i32,
    inside: i32,
    shines: i32,
    way: i32,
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
    told: Told,
    clouds: Clouds,
    hazes: Hazes,
}

impl WorldShader {
    /// Needs a window, as everything on the graphics card does.
    pub fn new() -> Result<Self> {
        let fragment = with_clouds(&whole(include_str!("world.frag")));
        let shader =
            beam::load_shader_from_memory(Some(include_str!("world.vert")), Some(&fragment))
                .context("the world shader did not compile")
                .context(Advice(
                    "The graphics driver cannot draw the game. A newer one may help",
                ))?;
        Ok(Self {
            screen: shader.get_location("screen"),
            wobble: shader.get_location("wobble"),
            swim: shader.get_location("swim"),
            fog_color: shader.get_location("fogColor"),
            fog_range: shader.get_location("fogRange"),
            mist: shader.get_location("mist"),
            around: shader.get_location("around"),
            inside: shader.get_location("inside"),
            shines: shader.get_location("shines"),
            way: shader.get_location("way"),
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
            told: Told::of(&shader),
            clouds: Clouds::of(&shader),
            hazes: Hazes::of(&shader),
            shader,
        })
    }

    /// Have clouds lie there, as they are seen from a place. They stay so, and none is none.
    pub fn clouds(&self, clouds: Option<CloudsAt>, from: Vec3) {
        self.clouds.set(&self.shader, clouds, from);
    }

    /// Have dust hang there, after `clouds` was told where the eye is. It stays so.
    pub fn hazes(&self, hazes: &[Haze]) {
        self.hazes.set(&self.shader, hazes);
    }

    /// Light everything up from the muzzle, from 0, not at all, to 1. It stays so.
    pub fn flash(&self, strength: f32) {
        self.shader.set_float(self.flash, strength);
    }

    /// Draw everything as it is seen through this from now on. `time` is in seconds.
    pub fn see(&self, vision: &Vision, time: f32) {
        self.told.tell(&self.shader, vision, time);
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

    /// How large the picture is that comes next. Corners snap to its pixels.
    pub fn picture(&self, wide: f32, high: f32) {
        self.shader.set_vec2(self.screen, wide, high);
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
        for (place, [r, g, b]) in [
            (self.around, look.light),
            (self.inside, look.inside),
            (self.shines, look.shines),
        ] {
            shader.set_vec3(place, r, g, b);
        }
        shader.set_float(self.way, look.way);
    }
}
