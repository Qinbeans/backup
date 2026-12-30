//! What is seen where something goes off: a flash, light smoke and dust of the ground, bits of that
//! which are thrown up and fall, and flakes that glow, spread out and go dark. Most of the smoke is gone
//! after two seconds, because enemies see through it.

pub mod air;
mod kinds;

use anyhow::Result;
use backup_sim::explosives::Burst;
use backup_sim::level::Level;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::{Flames, Of, SHINES, WHITE};
use crate::render::level::{Lights, to_color};
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::boxes::{self, Part};
use crate::render::voxel::{MeshArrays, Shade};

use air::{Air, Airs};
use kinds::Looks;

/// The most there are of each, for three at once. The oldest go first.
const PUFFS: usize = 200;
const BITS: usize = 400;
/// Puffs are clouds of so many small cubes, in a few shapes. A cube is two or three voxels wide.
const CUBES: usize = 16;
const SHAPES: usize = 5;
/// Nearer than this, in metres, each cube is some smaller ones, or it would look like a plate.
const FINE: f32 = 4.5;
const SPLITS: i32 = 3;
/// How far dust hangs for how far puffs get.
const HAZY: f32 = 2.4;
/// It is in a room if something is above it within so many metres.
const ROOF: f32 = 14.0;
const PUFF_VOXEL: f32 = 0.021;
/// How far from the middle of a puff its cubes are, in voxels.
const LOOSE: f32 = 8.0;
/// Pictures of it in a second, as of other fire.
const POSES: f32 = 30.0;
/// Seconds that the flash is there, and how bright its light is.
const FLASHES: f32 = 0.07;
const BRIGHT: f32 = 3.2;
/// How quickly air stops a puff and a flake, and how fast things fall, for each second.
const AIR: f32 = 5.0;
const AIR_FLAKE: f32 = 1.1;
const FALLS: f32 = 9.8;
/// Nothing is nearer to the eye than this, in metres.
const NEAR: f32 = 1.2;
/// A flake is at least so wide for every metre to it, or it would be lost between two pixels.
const SEEN: f32 = 0.0042;
/// What smoke is mixed with the ground's colour, and how dark its core is for the first moment.
const PALE: [f32; 3] = [186.0, 180.0, 168.0];
const CORE: [f32; 3] = [74.0, 68.0, 60.0];
/// Flakes from the first moment to the last.
const GLOWS: [[f32; 3]; 5] = [
    [255.0, 206.0, 120.0],
    [255.0, 138.0, 36.0],
    [246.0, 70.0, 14.0],
    [168.0, 28.0, 10.0],
    [70.0, 14.0, 8.0],
];
const BIT: [Part; 1] = [([-1, -1, -1], [1, 1, 1], WHITE)];

#[derive(Clone, Copy, PartialEq)]
enum What {
    Flash,
    /// This is its colour, and whether it begins dark.
    Puff([f32; 3], bool),
    Debris([f32; 3]),
    /// Whether it leaves a short line.
    Flake(bool),
}

struct Piece {
    mesh: Mesh3D,
    /// Shown in its place when it is near.
    fine: Option<Mesh3D>,
    what: What,
    at: Vec3,
    speed: Vec3,
    age: Option<f32>,
    lasts: f32,
    size: f32,
    turned: f32,
    /// How bright the place is where it began.
    light: [f32; 3],
    has_bounced: bool,
    rests: bool,
}

/// The pieces of all blasts.
pub struct Pieces {
    puffs: Vec<Piece>,
    bits: Vec<Piece>,
    next: [usize; 2],
    pub airs: Airs,
}

/// Small cubes around the middle, uneven in shade.
fn cloud(rng: &mut Rng) -> Vec<Part> {
    let mut about = || rng.below(2001) as f32 / 1000.0 - 1.0;
    let cube = |_| {
        let to = Vec3::new(about(), about(), about()).normalized() * (LOOSE * about().abs().sqrt());
        let low = [to.x, to.y, to.z].map(|n| n.round() as i32);
        let wide = if about() > 0.3 { 3 } else { 2 };
        let shade = (222.0 + 32.0 * about()) as u8;
        (low, low.map(|n| n + wide), [shade; 3])
    };
    (0..CUBES).map(cube).collect()
}

/// The same cloud with some small cubes in place of each, and gaps between them.
fn finer(cloud: &[Part], rng: &mut Rng) -> Vec<Part> {
    let mut fine = Vec::new();
    for (low, high, shade) in cloud {
        let wide = (high[0] - low[0]) * SPLITS;
        for _ in 0..wide {
            let at = low.map(|n| n * SPLITS + rng.below(wide as u32) as i32);
            fine.push((at, at.map(|n| n + 2), *shade));
        }
    }
    fine
}

impl Pieces {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let mut rng = Rng::new(0x501d);
        let shapes: Vec<_> = (0..SHAPES).map(|_| cloud(&mut rng)).collect();
        let fine: Vec<_> = shapes.iter().map(|shape| finer(shape, &mut rng)).collect();
        // Each shape once, and not for every puff: that took seconds before each raid.
        let arrays = |shapes: &[Vec<Part>], voxel| -> Vec<_> {
            let one = |shape: &Vec<Part>| boxes::closed(shape, voxel);
            shapes.iter().map(one).collect()
        };
        let shapes = arrays(&shapes, PUFF_VOXEL);
        let fine = arrays(&fine, PUFF_VOXEL / SPLITS as f32);
        let bit_arrays = boxes::closed(&BIT, 0.5);
        let node = |name: String, key: String, arrays: &MeshArrays| {
            let mesh = arrays.upload()?;
            let mesh = Mesh3D::new(manager, &name, &key, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            anyhow::Ok(mesh)
        };
        let piece = |mesh: Mesh3D, fine: Option<Mesh3D>| Piece {
            mesh,
            fine,
            what: What::Flash,
            at: Vec3::ZERO,
            speed: Vec3::ZERO,
            age: None,
            lasts: 0.0,
            size: 1.0,
            turned: 0.0,
            light: [0.0; 3],
            has_bounced: false,
            rests: false,
        };
        let puff = |i: usize| {
            let shape = i % SHAPES;
            let key = format!("puff {shape}");
            let near = format!("fine {key}");
            let near = node(format!("fine puff {i}"), near, &fine[shape])?;
            let mesh = node(format!("puff {i}"), key, &shapes[shape])?;
            anyhow::Ok(piece(mesh, Some(near)))
        };
        let bit = |i| {
            let mesh = node(format!("blast bit {i}"), "blast bit".into(), &bit_arrays)?;
            anyhow::Ok(piece(mesh, None))
        };
        Ok(Self {
            puffs: (0..PUFFS).map(puff).collect::<Result<_>>()?,
            bits: (0..BITS).map(bit).collect::<Result<_>>()?,
            next: [0; 2],
            airs: Airs::default(),
        })
    }

    fn add(&mut self, what: What, (at, speed): (Vec3, Vec3), [size, lasts]: [f32; 2], more: More) {
        let is_puff = matches!(what, What::Puff(..) | What::Flash);
        let own = if is_puff {
            &mut self.puffs
        } else {
            &mut self.bits
        };
        let next = &mut self.next[usize::from(is_puff)];
        *next = (*next + 1) % own.len();
        let piece = &mut own[*next];
        (piece.what, piece.at, piece.speed) = (what, at, speed);
        (piece.size, piece.lasts, piece.age) = (size, lasts, Some(0.0));
        (piece.turned, piece.light) = (more.turned, more.light);
        (piece.has_bounced, piece.rests) = (false, false);
    }

    pub fn update(&mut self, eye: Vec3, level: &Level, delta: f32) {
        self.airs.update(delta.min(0.1));
        for piece in self.puffs.iter_mut().chain(&mut self.bits) {
            piece.update(eye, level, delta.min(0.1));
        }
    }
}

struct More {
    turned: f32,
    light: [f32; 3],
}

impl Piece {
    fn update(&mut self, eye: Vec3, level: &Level, delta: f32) {
        let Some(age) = self.age.filter(|age| *age < self.lasts) else {
            if self.age.take().is_some() {
                self.mesh.set_active(false);
                self.fine.iter().for_each(|mesh| mesh.set_active(false));
            }
            return;
        };
        self.age = Some(age + delta);
        if !self.rests {
            self.fly(age, level, delta);
        }
        let part = age / self.lasts;
        let far = (self.at - eye).length();
        let pose = (age * POSES).floor();
        let mut turn = [self.turned, self.turned * 1.7, 0.0];
        let (size, color, shines) = match self.what {
            What::Flash => (Vec3::new(1.0, 1.0, 1.0) * self.size, GLOWS[0], true),
            What::Puff(color, is_core) => {
                turn[1] += age * 24.0;
                // It opens at once, grows on slowly, and in the end there is less and less of it.
                let grown = 0.45 + 1.1 * (age * 5.0).min(1.0) + 0.5 * part;
                let thins = ((1.0 - part) * 2.0).min(1.0);
                let dark = if is_core {
                    (1.0 - age * 4.0).max(0.0)
                } else {
                    0.0
                };
                let color = std::array::from_fn(|i| color[i] + (CORE[i] - color[i]) * dark);
                let size = self.size * grown * thins;
                (Vec3::new(size, size, size), color, false)
            }
            What::Debris(color) => {
                let spins = if self.rests { 0.0 } else { pose * 31.0 };
                turn = [self.turned + spins, self.turned * 1.7, spins];
                let shrinks = ((1.0 - part) * 5.0).min(1.0);
                (
                    Vec3::new(1.0, 0.7, 1.3) * (self.size * shrinks),
                    color,
                    false,
                )
            }
            What::Flake(has_line) => {
                // It goes dark, and flickers on the way.
                let flickers = ((pose * 7.0 + self.turned).sin() * 0.5 + 0.5) * 0.7;
                let at = (part * GLOWS.len() as f32 + flickers) as usize;
                let size = self.size.max(far * SEEN);
                let speed = self.speed.length();
                let long = if has_line && !self.rests {
                    speed * 0.035
                } else {
                    0.0
                };
                if long > size {
                    let Vec3 { x, y, z } = self.speed;
                    turn = [
                        y.atan2(x.hypot(z)).to_degrees(),
                        (-x).atan2(-z).to_degrees(),
                        0.0,
                    ];
                }
                let size = Vec3::new(size, size, size.max(long));
                (size, GLOWS[at.min(GLOWS.len() - 1)], true)
            }
        };
        let tint = match shines {
            // Half is neutral.
            true => {
                let [r, g, b] = color.map(|channel| (channel / 2.0) as u8);
                Color::new(r, g, b, SHINES)
            }
            false => {
                let lit = |i: usize| to_color(self.light[i] * color[i] / 255.0);
                Color::rgb(lit(0), lit(1), lit(2))
            }
        };
        let is_fine = far < FINE && self.fine.is_some();
        self.mesh.set_active(far > NEAR && !is_fine);
        let mut shown = &self.mesh;
        if let Some(fine) = &self.fine {
            fine.set_active(far > NEAR && is_fine);
            shown = if is_fine { fine } else { shown };
        }
        shown.set_position(vector(self.at));
        shown.set_scale(vector(size));
        shown.set_euler(turn[0], turn[1], turn[2]);
        shown.set_tint(tint);
    }

    /// Walls, ground and ceilings stop all of it.
    fn fly(&mut self, age: f32, level: &Level, delta: f32) {
        let (air, falls) = match self.what {
            What::Flash => return,
            What::Puff(..) => (AIR, if age > 0.3 { -2.0 } else { 0.0 }),
            What::Debris(_) => (0.4, FALLS),
            What::Flake(_) => (AIR_FLAKE, FALLS * 0.75),
        };
        self.speed = self.speed * (1.0 - air * delta).max(0.0);
        self.speed.y -= falls * delta;
        let far = self.speed.length() * delta;
        if far < 1e-4 {
            return;
        }
        let ahead = self.speed.normalized();
        let hit = level.first_hit_within(self.at, ahead, far + 0.03);
        let free = (hit.at - self.at).length();
        if free >= far + 0.02 {
            self.at += ahead * far;
            return;
        }
        self.at += ahead * (free - 0.03).max(0.0);
        let into = hit.normal * self.speed.dot(hit.normal);
        match self.what {
            // It spreads along what it meets.
            What::Puff(..) => self.speed = self.speed - into,
            _ if hit.normal.y < 0.5 => self.speed = (self.speed - into * 1.3) * 0.5,
            What::Debris(_) if !self.has_bounced => {
                self.has_bounced = true;
                self.speed = (self.speed - into * 1.4) * 0.5;
            }
            _ => {
                self.rests = true;
                // Some glow on for a while on the ground.
                let stays = match self.what {
                    What::Flake(has_line) if has_line => 1.0,
                    What::Flake(_) => 0.12,
                    _ => 0.4,
                };
                self.lasts = self.lasts.min(age + stays).max(age + 0.05);
            }
        }
    }
}

/// Where something goes off.
pub struct Place<'a> {
    pub at: Vec3,
    /// The colour of what it stands or lies on, if that is near.
    pub soil: Option<Shade>,
    pub is_water: bool,
    pub lights: &'a Lights,
    pub level: &'a Level,
}

/// Less of a colour, and closer to grey.
fn dimmed(color: [f32; 3]) -> [f32; 3] {
    let grey = color.iter().sum::<f32>() / 3.0;
    color.map(|channel| (channel * 0.7 + grey * 0.3) * 0.5)
}

impl Flames {
    /// Something goes off. `is_fired` is whether it came out of a launcher.
    pub fn go_off(&mut self, burst: &Burst, is_fired: bool, place: Place) {
        let looks = Looks::of(burst, is_fired);
        let at = place.at + Vec3::new(0.0, 0.12, 0.0);
        let light = place
            .lights
            .at(at + Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 1.0, 0.0));
        self.light = (at + Vec3::new(0.0, 0.5, 0.0), BRIGHT);
        self.fades = FLASHES / BRIGHT * 2.0;
        let ground = place.soil.map(|soil| soil.map(f32::from));
        for _ in 0..5 {
            let off = Vec3::new(self.about(), self.about().abs(), self.about()) * 0.28;
            let more = self.more(light);
            let size = 1.3 + 0.4 * self.about();
            self.pieces
                .add(What::Flash, (at + off, Vec3::ZERO), [size, FLASHES], more);
        }
        // Little is kicked up from the air.
        let part = if ground.is_some() { 1.0 } else { 0.55 };
        let own = ground.filter(|_| !place.is_water).unwrap_or(PALE);
        let color: [f32; 3] =
            std::array::from_fn(|i| (own[i] * 0.5 + PALE[i] * 0.5) / 255.0 * light[i]);
        // It keeps its colour, however bright the sun is.
        let most = color
            .iter()
            .fold(0.76_f32, |most: f32, channel: &f32| most.max(*channel));
        let color = color.map(|channel| channel * 0.76 / most);
        // Under a roof all around it is dark, and there it is not to shine, nor to fill all that is seen.
        let up = Vec3::new(0.0, 1.0, 0.0);
        let roof = place.level.first_hit_within(at, up, ROOF);
        let (color, thin) = match roof.block.is_solid() {
            true => (dimmed(color), 0.72),
            false => (color, 1.0),
        };
        let much = [looks.wave, looks.haze * part * thin];
        let air = Air::new(place.at, looks.wide * HAZY, color, much, place.level);
        self.pieces.airs.add(air);
        let some = |count: usize, part: f32| (count as f32 * part) as usize;
        for i in 0..some(looks.puffs, part) {
            let to = Vec3::new(self.about(), self.about().abs() * 0.8 + 0.12, self.about());
            let far = looks.wide * (0.62 + 0.38 * self.about());
            let shade = 1.0 + 0.12 * self.about();
            let own = ground.unwrap_or(PALE);
            let color = std::array::from_fn(|i| (own[i] * 0.55 + PALE[i] * 0.45) * shade);
            let color = if place.is_water { PALE } else { color };
            let lasts = 1.15 + 0.45 * self.about() + if i % 7 == 0 { 0.8 } else { 0.0 };
            let (size, more) = (1.0 + 0.4 * self.about(), self.more(light));
            let speed = to.normalized() * (far * AIR);
            self.pieces.add(
                What::Puff(color, i % 3 == 0),
                (at, speed),
                [size, lasts],
                more,
            );
        }
        // What glows does not lie in water.
        let flakes = if place.is_water {
            looks.flakes / 3
        } else {
            looks.flakes
        };
        for i in 0..flakes {
            let to = Vec3::new(self.about(), self.about() * 0.7 + 0.35, self.about());
            let speed = to.normalized() * (looks.fast * (0.65 + 0.35 * self.about()));
            let (size, lasts) = (0.02 + 0.007 * self.about(), 1.0 + 0.45 * self.about());
            let more = self.more(light);
            self.pieces
                .add(What::Flake(i % 3 == 0), (at, speed), [size, lasts], more);
        }
        let Some(ground) = ground else { return };
        let dust = if place.is_water { 0 } else { looks.dust };
        for _ in 0..dust {
            let to = Vec3::new(self.about(), 0.02, self.about()).normalized();
            let speed = to * (looks.wide * 2.5 * AIR * (0.75 + 0.25 * self.about()));
            let shade = 1.0 + 0.12 * self.about();
            let color = ground.map(|channel| (channel * 0.8 + 38.0) * shade);
            let (size, lasts) = (0.7 + 0.25 * self.about(), 0.85 + 0.35 * self.about());
            let more = self.more(light);
            self.pieces
                .add(What::Puff(color, false), (at, speed), [size, lasts], more);
        }
        let debris = looks.debris * if place.is_water { 2 } else { 1 };
        for _ in 0..debris {
            let to = Vec3::new(self.about() * 0.8, 1.0, self.about() * 0.8).normalized();
            let speed = to * (5.4 + 2.8 * self.about());
            let shade = 0.95 + 0.3 * self.about();
            let color = ground.map(|channel| channel * shade);
            let (size, lasts) = (0.035 + 0.02 * self.about(), 1.7 + 0.3 * self.about());
            let more = self.more(light);
            self.pieces
                .add(What::Debris(color), (at, speed), [size, lasts], more);
        }
    }

    fn more(&mut self, light: [f32; 3]) -> More {
        let turned = self.about() * 180.0;
        More { turned, light }
    }

    /// `delta` seconds of what a round in the air leaves behind it, so that one sees it come.
    pub fn streak(&mut self, at: Vec3, delta: f32) {
        if self.rng.below(1000) as f32 >= 60.0 * delta * 1000.0 {
            return;
        }
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, Vec3::new(0.0, 1.0, 0.0), 0.12);
            (lick.speed, lick.size, lick.lasts) = (0.2, 0.8, 0.5);
            lick.of = Of::Pale;
        });
    }
}
