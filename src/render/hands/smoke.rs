//! Smoke that rises from the muzzle of a gun: a little after each shot, and more of it once it was fired
//! too quickly. A silencer keeps the gas, so it smokes sooner and more, and glows in the end.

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
/// The same through a silencer, and how much more there is of it.
const QUIET_SMOKES: f32 = 5.0;
const QUIET_HOT: f32 = 14.0;
pub const QUIET_MORE: f32 = 2.0;
/// How much of the heat of a silencer is gone in a second, from how many shots on it glows, from how
/// many as much as it can, and what it never gets above.
const FADES: f32 = 0.125;
const GLOWS: f32 = 9.0;
const RED: f32 = 42.0;
const MOST_RED: f32 = 46.0;

/// How warm a gun is, counted in shots.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heat {
    gun: f32,
    /// That of a silencer, which stays longer.
    silencer: f32,
}

impl Heat {
    pub fn fire(&mut self, shots: u32, shells: bool) {
        let each = if shells { SHELL } else { 1.0 };
        let more = shots as f32 * each;
        self.gun = (self.gun + more).min(MOST_HEAT);
        self.silencer = (self.silencer + more).min(MOST_RED);
    }

    pub fn cool(&mut self, delta: f32) {
        self.gun *= (-delta * COOLS).exp();
        self.silencer *= (-delta * FADES).exp();
    }

    /// How much it smokes, from 0 to 1, if it does.
    pub fn smokes(self, is_quiet: bool) -> Option<f32> {
        let (from, hot) = match is_quiet {
            true => (QUIET_SMOKES, QUIET_HOT),
            false => (SMOKES, HOT),
        };
        (self.gun > from).then(|| ((self.gun - from) / (hot - from)).min(1.0))
    }

    /// How much a silencer on it glows, from 0 to 1.
    pub fn glows(self) -> f32 {
        ((self.silencer - GLOWS) / (RED - GLOWS)).clamp(0.0, 1.0)
    }
}

/// Steam and gas: nearly white, and so loose that one sees through it.
const GREY: Shade = [184, 185, 184];
const LIGHT: Shade = [204, 205, 204];
const WISP: [Part; 7] = [
    ([-3, -1, 0], [-2, 0, 1], GREY),
    ([1, -3, -1], [2, -2, 0], LIGHT),
    ([-1, 0, -1], [0, 1, 0], LIGHT),
    ([1, 1, 1], [2, 2, 2], GREY),
    ([-2, 2, -2], [-1, 3, -1], LIGHT),
    ([2, 0, -3], [3, 1, -2], GREY),
    ([0, -2, 2], [1, -1, 3], LIGHT),
];
const MOST: usize = 60;
/// How many come with each shot, also from a cold gun, and through a silencer.
const PUFF: [f32; 2] = [1.0, 1.7];
/// How fast that is out of the muzzle at first, and how quickly the air stops it.
const BLOWS: f32 = 0.9;
const AIR: f32 = 6.0;
/// One in so many comes back out of the port of a gun with a silencer.
const BACK: usize = 5;
/// Those are nearer to the eye, so they are smaller.
const SMALLER: f32 = 0.55;
/// How far it curls to the side, in metres, and how often.
const CURLS: f32 = 0.007;
const OFTEN: f32 = 6.0;
/// How many come in a second from a gun that just begins to smoke, and from a hot one.
const COME: [f32; 2] = [4.0, 13.0];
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
    /// What it has from the shot.
    blown: Vec3,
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
    /// How fresh the last shot is, from 1 to 0.
    fresh: f32,
    heat: Heat,
    is_quiet: bool,
}

impl Smoke {
    pub fn new(
        (gun, is_quiet): (&str, bool),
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
                blown: Vec3::ZERO,
                size: 1.0,
                turned: 0.0,
            })
        };
        Ok(Self {
            all: (0..MOST).map(wisp).collect::<Result<_>>()?,
            next: 0,
            rng: Rng::new(0x5_a04e),
            due: 0.0,
            fresh: 0.0,
            heat: Heat::default(),
            is_quiet,
        })
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Mesh3D> {
        self.all.iter().map(|wisp| &wisp.mesh)
    }

    pub fn fire(&mut self, shots: u32, shells: bool) {
        self.heat.fire(shots, shells);
        if shots > 0 {
            self.fresh = 1.0;
        }
        self.due += shots.min(3) as f32 * PUFF[usize::from(self.is_quiet)];
    }

    /// How much its silencer glows, from 0 to 1.
    pub fn glows(&self) -> f32 {
        self.heat.glows()
    }

    /// Between -1 and 1.
    fn about(&mut self) -> f32 {
        self.rng.below(2001) as f32 / 1000.0 - 1.0
    }

    /// `delta` seconds of it. The view has turned by `turned` meanwhile, and what is in the air stays
    /// where it is.
    pub fn update(
        &mut self,
        [muzzle, port]: [Option<Vec3>; 2],
        aimed: f32,
        turned: Rotation,
        delta: f32,
    ) {
        self.heat.cool(delta);
        self.fresh = (self.fresh - delta * 8.0).max(0.0);
        for wisp in &mut self.all {
            wisp.age = wisp.age.map(|age| age + delta).filter(|age| *age < LASTS);
            wisp.at = turned.turn(wisp.at) + (wisp.speed + wisp.blown) * delta;
            wisp.blown = turned.turn(wisp.blown) * (-AIR * delta).exp();
        }
        let Some(muzzle) = muzzle else {
            self.due = 0.0;
            return;
        };
        if let Some(much) = self.heat.smokes(self.is_quiet) {
            let more = if self.is_quiet { QUIET_MORE } else { 1.0 };
            // After a long picture there is no cloud at once.
            self.due += (COME[0] + (COME[1] - COME[0]) * much) * more * delta.min(0.1);
        }
        while self.due >= 1.0 {
            self.due -= 1.0;
            let off = Vec3::new(self.about(), self.about(), self.about());
            let blows = BLOWS * (0.55 + 0.45 * self.about()) * self.fresh;
            let size = (1.0 + 0.3 * self.about()) * (1.0 + (THIN - 1.0) * aimed);
            let turned = self.about() * 180.0;
            self.next = (self.next + 1) % MOST;
            let back = port.filter(|_| self.is_quiet && self.next % BACK == 0);
            let wisp = &mut self.all[self.next];
            (wisp.age, wisp.at) = (Some(0.0), back.unwrap_or(muzzle) + off * 0.003);
            let rises = RISES + (RISES_AIMED - RISES) * aimed;
            // From the port it goes to its own side, away from what is aimed at.
            let rises = match back {
                Some(_) => Vec3::new(0.12, rises.y * 0.6, rises.z),
                None => rises,
            };
            wisp.speed = rises + off * 0.035;
            let ahead = Vec3::new(off.x * 0.35, off.y * 0.35, -1.0);
            wisp.blown = if back.is_some() {
                Vec3::ZERO
            } else {
                ahead * blows
            };
            let size = if back.is_some() { size * SMALLER } else { size };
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
            let curl = (age * OFTEN + wisp.turned).sin() * CURLS * (age * 3.0).min(1.0);
            wisp.mesh
                .set_position(vector(wisp.at + Vec3::new(curl, 0.0, curl * 0.6)));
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
        assert!(fired(100, 1.5).smokes(false).is_none(), "with care");
        assert!(fired(5, 13.0).smokes(false).is_none(), "a short burst");
        let mut hot = fired(30, 13.0);
        assert!(hot.smokes(false).unwrap() > 0.9, "a magazine at once");
        hot.cool(2.0);
        assert!(hot.smokes(false).is_some(), "for a while");
        hot.cool(4.0);
        assert!(hot.smokes(false).is_none(), "not for long");
    }

    #[test]
    fn a_silencer_smokes_sooner_and_glows_after_that() {
        assert!(fired(7, 13.0).smokes(true).is_some());
        assert!(fired(7, 13.0).smokes(false).is_none());
        assert_eq!(fired(200, 1.0).glows(), 0.0, "single careful shots");
        assert_eq!(fired(8, 13.0).glows(), 0.0);
        let steps = [12, 30, 60].map(|shots| fired(shots, 13.0).glows());
        assert!(0.0 < steps[0] && steps[0] < 0.1, "it begins: {steps:?}");
        assert!((0.35..0.75).contains(&steps[1]), "a magazine: {steps:?}");
        assert!(steps[2] > 0.85, "two: {steps:?}");
        let mut hot = fired(60, 13.0);
        hot.cool(8.0);
        assert!(
            hot.smokes(true).is_none() && hot.glows() > 0.0,
            "it fades last"
        );
        hot.cool(7.0);
        assert_eq!(hot.glows(), 0.0, "and is dark after a quarter of a minute");
    }
}
