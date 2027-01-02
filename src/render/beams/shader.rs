use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::Shader;

use super::Picture;
use crate::content::pack::{Air, Shine, Shines};
use crate::render::vision::{TUBES, ToldTubes};

/// The two programs that draw light in the air. What they share is in `air.glsl`.
const VERSION: &str = "#version 330\n";
const AIR: &str = include_str!("air.glsl");

/// Draws a beam by how much dust and fog it is in.
pub struct AirShader {
    pub shader: Shader,
    eye: i32,
    color: i32,
    beside: i32,
    bare: i32,
    tubes: ToldTubes,
    time: i32,
    fog_range: i32,
}

impl AirShader {
    /// `air` stays as it is for as long as there is this shader.
    pub fn new(vertex: &str, fragment: &str, air: &Air) -> Result<Self> {
        let [vertex, fragment] = [
            [VERSION, vertex].concat(),
            [VERSION, TUBES, AIR, fragment].concat(),
        ];
        let shader = beam::load_shader_from_memory(Some(&vertex), Some(&fragment))
            .context("a shader for beams did not compile")?;
        shader.set_float(shader.get_location("thick"), air.thick);
        let places = air.places.iter();
        shader.set_int(shader.get_location("places"), places.clone().count() as i32);
        for (i, place) in places.enumerate() {
            let ([x, y, z], thick) = (place.from, place.thick);
            shader.set_vec4(shader.get_location(&format!("low[{i}]")), x, y, z, thick);
            let [x, y, z] = place.to;
            shader.set_vec3(shader.get_location(&format!("high[{i}]")), x, y, z);
        }
        Ok(Self {
            eye: shader.get_location("eye"),
            color: shader.get_location("color"),
            beside: shader.get_location("beside"),
            bare: shader.get_location("bare"),
            tubes: ToldTubes::of(&shader),
            time: shader.get_location("time"),
            fog_range: shader.get_location("fogRange"),
            shader,
        })
    }

    pub fn set(&self, location: i32, at: Vec3) {
        self.shader.set_vec3(location, at.x, at.y, at.z);
    }

    /// Set it up for the coming frame.
    pub fn apply(&self, shines: &Shines, picture: &Picture) {
        self.set(self.eye, picture.head.eye);
        let vision = picture.vision;
        let beside = if shines.infrared {
            [0; 3]
        } else {
            shines.light
        };
        let light = match shines.kind {
            Shine::Laser => vision.laser(shines.light),
            Shine::Torch => vision.light(shines.light),
        };
        for (place, light) in [(self.color, light), (self.beside, beside)] {
            let [r, g, b] = light.map(|channel| f32::from(channel) / 255.0);
            self.shader.set_vec3(place, r, g, b);
        }
        self.shader
            .set_float(self.bare, if vision.bare { 1.0 } else { 0.0 });
        self.tubes.tell(&self.shader, &vision.round);
        self.shader.set_float(self.time, picture.time);
        let [from, to] = picture.look.fog_range;
        self.shader.set_vec2(self.fog_range, from, to);
    }
}
