//! Smoke that rises from the muzzle of a gun that was fired too quickly.

use anyhow::Result;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

/// How much warmer a shell makes a gun than a round does.
const SHELL: f32 = 3.0;
/// How much of its heat a gun loses in a second.
const COOLS: f32 = 0.25;
/// From how many shots on that are still in it a gun smokes, from how many as much as it can, and what
/// it never gets above.
const SMOKES: f32 = 9.0;
const HOT: f32 = 22.0;
const MOST_HEAT: f32 = 26.0;

/// How warm a gun is, counted in shots.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heat(f32);

impl Heat {
    pub fn fire(&mut self, shots: u32, shells: bool) {
        let each = if shells { SHELL } else { 1.0 };
        self.0 = (self.0 + shots as f32 * each).min(MOST_HEAT);
    }

    pub fn cool(&mut self, delta: f32) {
        self.0 *= (-delta * COOLS).exp();
    }

    /// How much it smokes, from 0 to 1, if it does.
    pub fn smokes(self) -> Option<f32> {
        (self.0 > SMOKES).then(|| ((self.0 - SMOKES) / (HOT - SMOKES)).min(1.0))
    }
}

const GREY: Shade = [176, 174, 168];
/// Something rough, about one across.
const WISP: [Part; 3] = [
    ([-2, -1, -1], [2, 1, 1], GREY),
    ([-1, -2, -1], [1, 2, 1], GREY),
    ([-1, -1, -2], [1, 1, 2], GREY),
];
const MOST: usize = 24;
/// How many come in a second from a gun that just begins to smoke, and from a hot one.
const COME: [f32; 2] = [5.0, 20.0];
/// Seconds that one lasts, and pictures of it in a second.
const LASTS: f32 = 1.1;
const POSES: f32 = 15.0;
/// How large it is at first and at most, in metres.
const SIZES: [f32; 2] = [0.006, 0.02];
/// Where it goes in a second, in metres: to the left, away from casings, and up.
const RISES: Vec3 = Vec3::new(-0.035, 0.15, 0.0);
/// While aiming it goes aside instead, and is thinner, so that it does not hide what is aimed at.
const RISES_AIMED: Vec3 = Vec3::new(-0.14, 0.06, 0.0);
const THIN: f32 = 0.55;
/// Nearer to the eye than this none is shown, in metres.
const NEAR: f32 = 0.25;

struct Wisp {
    mesh: Mesh3D,
    age: Option<f32>,
    at: Vec3,
    speed: Vec3,
    size: f32,
    turned: f32,
}

/// That of one gun, as its own eye sees it.
pub struct Smoke {
    all: Vec<Wisp>,
    next: usize,
    rng: Rng,
    /// How much of the next one is there already.
    due: f32,
    heat: Heat,
}

impl Smoke {
    pub fn new(
        gun: &str,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let wisp = |i| {
            let mesh = boxes::closed(&WISP, 0.25).upload()?;
            let name = format!("smoke {i} of {gun}");
            let mesh = Mesh3D::new(manager, &name, "wisp", mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(Wisp {
                mesh,
                age: None,
                at: Vec3::ZERO,
                speed: Vec3::ZERO,
                size: 1.0,
                turned: 0.0,
            })
        };
        Ok(Self {
            all: (0..MOST).map(wisp).collect::<Result<_>>()?,
            next: 0,
            rng: Rng::new(0x5_a04e),
            due: 0.0,
            heat: Heat::default(),
        })
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Mesh3D> {
        self.all.iter().map(|wisp| &wisp.mesh)
    }

    pub fn fire(&mut self, shots: u32, shells: bool) {
        self.heat.fire(shots, shells);
    }

    /// Between -1 and 1.
    fn about(&mut self) -> f32 {
        self.rng.below(2001) as f32 / 1000.0 - 1.0
    }

    /// `delta` seconds of it. The view has turned by `turned` meanwhile, and what is in the air stays
    /// where it is.
    pub fn update(&mut self, muzzle: Option<Vec3>, aimed: f32, turned: Rotation, delta: f32) {
        self.heat.cool(delta);
        for wisp in &mut self.all {
            wisp.age = wisp.age.map(|age| age + delta).filter(|age| *age < LASTS);
            wisp.at = turned.turn(wisp.at) + wisp.speed * delta;
        }
        let Some((muzzle, much)) = muzzle.zip(self.heat.smokes()) else {
            self.due = 0.0;
            return;
        };
        // After a long picture there is no cloud at once.
        self.due += (COME[0] + (COME[1] - COME[0]) * much) * delta.min(0.1);
        while self.due >= 1.0 {
            self.due -= 1.0;
            let off = Vec3::new(self.about(), self.about(), self.about());
            let size = (1.0 + 0.3 * self.about()) * (1.0 + (THIN - 1.0) * aimed);
            let turned = self.about() * 180.0;
            self.next = (self.next + 1) % MOST;
            let wisp = &mut self.all[self.next];
            (wisp.age, wisp.at) = (Some(0.0), muzzle + off * 0.003);
            wisp.speed = RISES + (RISES_AIMED - RISES) * aimed + off * 0.025;
            (wisp.size, wisp.turned) = (size, turned);
        }
    }

    pub fn show(&self, tint: Color) {
        for wisp in &self.all {
            let seen = wisp.age.filter(|_| wisp.at.z < -NEAR);
            wisp.mesh.set_active(seen.is_some());
            let Some(age) = seen else { continue };
            let part = (age * POSES).floor() / POSES / LASTS;
            // It grows, and is thinner and thinner in the end.
            let grown = SIZES[0] + (SIZES[1] - SIZES[0]) * (part * 1.6).min(1.0);
            let size = grown * wisp.size * ((1.0 - part) * 2.5).min(1.0);
            wisp.mesh.set_position(vector(wisp.at));
            wisp.mesh.set_scale(vector(Vec3::new(size, size, size)));
            wisp.mesh
                .set_euler(wisp.turned, wisp.turned * 1.7 + part * 120.0, 0.0);
            wisp.mesh.set_tint(tint);
        }
    }

    pub fn hide(&mut self) {
        for wisp in &mut self.all {
            wisp.age = None;
            wisp.mesh.set_active(false);
        }
    }
}

/// How what stays in the air moves before an eye that turns so far to the right and up, in degrees.
pub fn left_behind(right: f32, up: f32) -> Rotation {
    Rotation::about(1, right).then(Rotation::about(0, -up))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fire so many, so many a second.
    fn fired(shots: u32, a_second: f32) -> Heat {
        let mut heat = Heat::default();
        for _ in 0..shots {
            heat.cool(1.0 / a_second);
            heat.fire(1, false);
        }
        heat
    }

    #[test]
    fn only_a_gun_that_was_fired_too_quickly_smokes() {
        assert!(fired(100, 1.5).smokes().is_none(), "with care");
        assert!(fired(5, 13.0).smokes().is_none(), "a short burst");
        let mut hot = fired(30, 13.0);
        assert!(hot.smokes().unwrap() > 0.9, "a magazine at once");
        hot.cool(2.0);
        assert!(hot.smokes().is_some(), "for a while");
        hot.cool(4.0);
        assert!(hot.smokes().is_none(), "and not for ever");
    }

    #[test]
    fn smoke_stays_where_it_is_when_one_turns() {
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        assert!(left_behind(30.0, 0.0).turn(ahead).x < -0.4, "to the right");
        assert!(left_behind(0.0, 30.0).turn(ahead).y < -0.4, "up");
    }
}
