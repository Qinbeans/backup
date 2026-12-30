//! The fire that some of them spray, and what bursts out of their weak points: voxels that fly,
//! grow, and go from white to a dark red. Walls stop them, as they stop the fire in the rules.

mod blasts;

pub use blasts::Place;
use blasts::{Pieces, air::Airs};

use anyhow::Result;
use backup_sim::level::Level;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};

/// Two of them can spray at once. The oldest go first.
const MOST: usize = 640;
/// How many a second come out of a lance, and how fast, in metres a second.
const FLOWS: f32 = 420.0;
const FAST: f32 = 11.0;
/// And how many while it does not spray.
const PILOTS: f32 = 9.0;
/// How many a second a shell leaves behind.
const TRAILS: f32 = 45.0;
/// Seconds that one burns.
const BURNS: f32 = 0.55;
/// The same of smoke, how many of it come in a second, and its colours.
const RISES: f32 = 1.8;
const PUFFS: f32 = 7.0;
/// How many a second rise from a hot gun, at most.
const WISPS: f32 = 14.0;
const PALE: [[f32; 3]; 3] = [
    [214.0, 214.0, 212.0],
    [200.0, 200.0, 198.0],
    [184.0, 184.0, 182.0],
];
const SMOKE: [[f32; 3]; 3] = [[64.0, 60.0, 56.0], [48.0, 46.0, 44.0], [30.0, 30.0, 30.0]];
/// Of dry ground, and of air that turns to mist.
const DUST: [[f32; 3]; 3] = [
    [196.0, 170.0, 130.0],
    [172.0, 148.0, 112.0],
    [148.0, 128.0, 100.0],
];
const AIR: [[f32; 3]; 2] = [[232.0, 236.0, 240.0], [196.0, 204.0, 212.0]];
/// Of current that jumps, how long one is seen, and how many a second there are.
const SPARK: [[f32; 3]; 2] = [[236.0, 246.0, 255.0], [120.0, 190.0, 255.0]];
const FLASHES: f32 = 0.18;
/// Seconds for which dust is there, and how many clouds of it and puffs of air there are in one.
const SETTLES: f32 = 0.7;
const CLOUDS: f32 = 170.0;
const VENTS: f32 = 45.0;
/// Pictures of it in a second, as in games of that time.
const POSES: f32 = 30.0;
/// How large it is at first and at last, in metres.
const SMALL: f32 = 0.04;
const LARGE: f32 = 0.17;
/// How much of its way it goes to the side, at most.
const WIDE: f32 = 0.13;
/// One that is nearer to the eye than this would hide everything else.
const NEAR: f32 = 1.0;
/// Metres it stays off a wall.
const OFF: f32 = 0.08;
/// What it lights around it, and how far ahead of where it comes out.
const LIGHT: [f32; 3] = [1.7, 0.78, 0.22];
const AHEAD: f32 = 1.6;
/// Seconds that its light takes to go out.
const FADES: f32 = 0.25;

/// Less than all of it says that nothing else lights this, see `world.frag`.
const SHINES: u8 = 250;
const WHITE: Shade = [255, 255, 255];
/// Something rough, about one across.
const LICK: [Part; 3] = [
    ([-2, -1, -1], [2, 1, 1], WHITE),
    ([-1, -2, -1], [1, 2, 1], WHITE),
    ([-1, -1, -2], [1, 1, 2], WHITE),
];
/// Its colours from the lance to the end.
const COLORS: [[f32; 3]; 5] = [
    [255.0, 240.0, 170.0],
    [255.0, 190.0, 40.0],
    [255.0, 120.0, 10.0],
    [220.0, 62.0, 6.0],
    [110.0, 24.0, 8.0],
];

#[derive(Clone, Copy, PartialEq)]
enum Of {
    Fire,
    /// Grey, slow and longer there than fire.
    Smoke,
    /// Smoke of a gun, which is paler.
    Pale,
    /// What a shock throws up from the ground.
    Dust,
    /// Air under pressure, which one sees for a moment.
    Air,
    /// Current that jumps.
    Spark,
}

struct Lick {
    of: Of,
    /// The light of the place, for what does not shine by itself.
    lit: [f32; 3],
    mesh: Mesh3D,
    from: Vec3,
    ahead: Vec3,
    /// How far it can go, in metres, and how fast it does.
    way: f32,
    speed: f32,
    size: f32,
    turned: f32,
    /// How much of its colours it is ahead of the others.
    cools: f32,
    age: Option<f32>,
    /// How many seconds there is of it, if that is not the usual.
    lasts: f32,
}

pub struct Flames {
    all: Vec<Lick>,
    next: usize,
    rng: Rng,
    /// How much of the next one is there already.
    due: f32,
    /// Where the light of it is, and how bright, from 0 to 1.
    light: (Vec3, f32),
    /// Seconds that it takes to go out.
    fades: f32,
    /// What is there of blasts.
    pieces: Pieces,
}

impl Flames {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let lick = |i| {
            let mesh = boxes::closed(&LICK, 0.25).upload()?;
            let name = format!("flame {i}");
            let mesh = Mesh3D::new(manager, &name, "flame", mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(Lick {
                mesh,
                of: Of::Fire,
                lit: [1.0; 3],
                from: Vec3::ZERO,
                ahead: Vec3::ZERO,
                way: 0.0,
                speed: 0.0,
                size: 1.0,
                turned: 0.0,
                cools: 0.0,
                age: None,
                lasts: 0.0,
            })
        };
        Ok(Self {
            all: (0..MOST).map(lick).collect::<Result<_>>()?,
            next: 0,
            rng: Rng::new(0xf1_a3e5),
            due: 0.0,
            light: (Vec3::ZERO, 0.0),
            fades: FADES,
            pieces: Pieces::new(camera, shader, manager)?,
        })
    }

    /// Between -1 and 1.
    fn about(&mut self) -> f32 {
        self.rng.below(2001) as f32 / 1000.0 - 1.0
    }

    fn add(&mut self, lick: impl FnOnce(&mut Lick)) {
        let (turned, cools) = (self.about() * 180.0, self.about() * 0.14 + 0.1);
        self.next = (self.next + 1) % MOST;
        let next = &mut self.all[self.next];
        (next.age, next.turned, next.cools) = (Some(0.0), turned, cools);
        next.of = Of::Fire;
        next.lit = [1.0; 3];
        next.lasts = 0.0;
        lick(next);
    }

    /// `delta` seconds of fire. It comes out at `at`, goes where `ahead` says, which is one
    /// long, and gets `reach` metres from `middle`, which is in the open.
    pub fn spray(
        &mut self,
        [middle, at, ahead]: [Vec3; 3],
        reach: f32,
        level: &Level,
        eye: Vec3,
        delta: f32,
    ) {
        self.due += FLOWS * delta;
        while self.due >= 1.0 {
            self.due -= 1.0;
            let mut aside = || self.about() * WIDE;
            let off = Vec3::new(aside(), aside(), aside());
            let ahead = (ahead + off).normalized();
            let open = (level.first_hit(middle, ahead).at - middle).length() - OFF;
            let way = (open.min(reach) - (at - middle).length()).max(0.0);
            let speed = FAST * (1.0 + 0.25 * self.about());
            let size = 1.0 + 0.35 * self.about();
            // Some of these came out since the last picture.
            let age = self.rng.below(1000) as f32 / 1000.0 * delta.min(0.1);
            self.add(|lick| {
                (lick.from, lick.ahead, lick.way) = (at, ahead, way);
                (lick.speed, lick.size, lick.age) = (speed, size, Some(age));
            });
        }
        // One light is all there is, and the nearest fire has it.
        let lit = at + ahead * AHEAD.min(reach);
        if self.light.1 < 1.0 || (lit - eye).length() <= (self.light.0 - eye).length() + 1.0 {
            self.fades = FADES;
            self.light = (lit, 1.0);
        }
    }

    /// A little flame that only shows where the lance is, for `delta` seconds.
    pub fn pilot(&mut self, at: Vec3, delta: f32) {
        if self.rng.below(1000) as f32 >= PILOTS * delta * 1000.0 {
            return;
        }
        self.add(|lick| {
            (lick.from, lick.ahead) = (at, Vec3::new(0.0, 1.0, 0.0));
            (lick.way, lick.speed, lick.size) = (0.12, 0.3, 0.16);
        });
    }

    /// `delta` seconds of a little smoke that goes up from there.
    pub fn smoke(&mut self, at: Vec3, delta: f32) {
        if self.rng.below(1000) as f32 >= PUFFS * delta * 1000.0 {
            return;
        }
        let up = Vec3::new(self.about() * 0.2, 1.0, self.about() * 0.2);
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, up.normalized(), 1.0);
            (lick.speed, lick.size, lick.of) = (0.55, 0.7, Of::Smoke);
        });
    }

    /// How many clouds of dust there are to add after `delta` seconds of a shock.
    pub fn clouds(&mut self, delta: f32) -> usize {
        let many = CLOUDS * delta.min(0.1);
        many as usize + usize::from(self.rng.below(1000) as f32 / 1000.0 < many.fract())
    }

    /// Between -1 and 1, for whoever says where those are.
    pub fn aside(&mut self) -> f32 {
        self.about()
    }

    /// One of them, thrown up from there.
    pub fn dust(&mut self, at: Vec3) {
        let up = Vec3::new(self.about() * 0.5, 1.0, self.about() * 0.5);
        let (speed, size) = (1.6 + 0.8 * self.about(), 1.9 + 0.7 * self.about());
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, up.normalized(), 0.7);
            (lick.speed, lick.size, lick.of) = (speed, size, Of::Dust);
        });
    }

    /// Current jumps out of the floor there.
    pub fn spark(&mut self, at: Vec3) {
        let to = Vec3::new(self.about(), 0.6 + 0.5 * self.about(), self.about());
        let speed = 5.0 + 3.0 * self.about();
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, to.normalized(), 0.5);
            (lick.speed, lick.size, lick.of) = (speed, 0.45, Of::Spark);
        });
    }

    /// `delta` seconds of air that gets out there, away from `from`.
    pub fn vent(&mut self, at: Vec3, from: Vec3, delta: f32) {
        if self.rng.below(1000) as f32 >= VENTS * delta * 1000.0 {
            return;
        }
        self.air(at, (at - from).normalized());
    }

    /// So many puffs of it out of a hole that a hit has just made.
    pub fn puffs(&mut self, at: Vec3, count: usize) {
        for _ in 0..count {
            self.air(at, Vec3::new(0.0, 0.3, 0.0));
        }
    }

    fn air(&mut self, at: Vec3, ahead: Vec3) {
        let off = Vec3::new(self.about(), self.about(), self.about()) * 0.45;
        let speed = 4.0 + self.about();
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, (ahead + off).normalized(), 1.0);
            (lick.speed, lick.size, lick.of) = (speed, 0.8, Of::Air);
        });
    }

    /// `delta` seconds of the smoke of a hot gun, which smokes this much: from 0 to 1, or more with a
    /// silencer. `light` is that of the place.
    pub fn wisp(&mut self, at: Vec3, much: f32, light: [f32; 3], delta: f32) {
        let come = WISPS * (0.3 + 0.7 * much);
        if self.rng.below(1000) as f32 >= come * delta * 1000.0 {
            return;
        }
        let up = Vec3::new(self.about() * 0.25, 1.0, self.about() * 0.25);
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, up.normalized(), 0.5);
            (lick.speed, lick.size) = (0.3, 0.3);
            lick.of = Of::Pale;
            lick.lit = light;
        });
    }

    /// What blasts did to the air.
    pub fn airs(&self) -> &Airs {
        &self.pieces.airs
    }

    /// So many burst out of one place.
    pub fn burst(&mut self, at: Vec3, count: usize) {
        for _ in 0..count {
            let to = Vec3::new(self.about(), self.about() + 0.4, self.about());
            let speed = 3.0 + 2.0 * self.about();
            self.add(|lick| {
                (lick.from, lick.ahead, lick.way) = (at, to.normalized(), 1.1);
                (lick.speed, lick.size) = (speed, 0.7);
            });
        }
        self.fades = FADES;
        self.light = (at, 1.0);
    }

    /// A shell in the air leaves a little of it behind, for `delta` seconds.
    pub fn trail(&mut self, at: Vec3, delta: f32) {
        if self.rng.below(1000) as f32 >= TRAILS * delta * 1000.0 {
            return;
        }
        self.add(|lick| {
            (lick.from, lick.ahead) = (at, Vec3::new(0.0, -1.0, 0.0));
            (lick.way, lick.speed, lick.size) = (0.3, 0.6, 1.5);
        });
    }

    pub fn update(&mut self, eye: Vec3, level: &Level, delta: f32) {
        self.pieces.update(eye, level, delta);
        for lick in &mut self.all {
            let age = lick.age.map(|age| age + delta);
            let lasts = match lick.of {
                _ if lick.lasts > 0.0 => lick.lasts,
                Of::Smoke | Of::Pale => RISES,
                Of::Dust => SETTLES,
                Of::Fire | Of::Air => BURNS,
                Of::Spark => FLASHES,
            };
            lick.age = age.filter(|age| *age < lasts);
            let Some(age) = lick.age else {
                lick.mesh.set_active(false);
                continue;
            };
            let age = (age * POSES).floor() / POSES;
            let part = age / lasts;
            let gone = (lick.speed * age).min(lick.way);
            let rises = Vec3::new(0.0, part * part * 0.35, 0.0);
            // What a wall stopped spreads out there.
            let stopped = lick.way < lick.speed * age;
            let grows = SMALL + (LARGE - SMALL) * (part * 1.5).min(1.0);
            let fades = if part > 0.75 { 0.6 } else { 1.0 };
            let size = grows * lick.size * fades * if stopped { 1.2 } else { 1.0 };
            let at = lick.from + lick.ahead * gone + rises;
            lick.mesh.set_position(vector(at));
            lick.mesh.set_scale(vector(Vec3::new(size, size, size)));
            lick.mesh
                .set_euler(lick.turned, lick.turned * 1.7 + age * 400.0, 0.0);
            let colors: &[_] = match lick.of {
                Of::Smoke => &SMOKE,
                Of::Pale => &PALE,
                Of::Dust => &DUST,
                Of::Air => &AIR,
                Of::Spark => &SPARK,
                Of::Fire => &COLORS,
            };
            let shade = ((part + lick.cools) * colors.len() as f32) as usize;
            let shade = colors[shade.min(colors.len() - 1)];
            // Half is neutral.
            let lit = |i: usize| (shade[i] / 2.0 * lick.lit[i].min(1.2)) as u8;
            let [r, g, b] = [lit(0), lit(1), lit(2)];
            lick.mesh.set_tint(Color::new(r, g, b, SHINES));
            lick.mesh.set_active((at - eye).length() > NEAR);
        }
        self.light.1 = (self.light.1 - delta / self.fades).max(0.0);
    }

    /// Where it lights everything, and how brightly. It flickers with `time`, in seconds.
    pub fn light(&self, time: f32) -> (Vec3, [f32; 3]) {
        let (at, bright) = self.light;
        let time = (time * POSES).floor() / POSES;
        let flickers = 0.85 + 0.15 * (time * 31.0).sin() * (time * 47.0).cos();
        (at, LIGHT.map(|much| much * bright * flickers))
    }
}
