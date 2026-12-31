//! The ground around whoever looks, with all that there is to it. It is worked out on a thread of
//! its own while they walk, and takes the place of what is seen from afar.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use anyhow::{Context, Result};
use backup_sim::level::{BLOCK_SIZE, Level};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D};

use super::super::super::Lights;
use super::super::super::material::Material;
use super::super::super::meshes::Meshes;
use super::super::super::shown::Sight;
use super::super::faces::Faces;
use super::super::ground;
use super::SQUARE;
use crate::render::shaders::WorldShader;
use crate::render::textures;
use crate::render::voxel::{MeshArrays, node};

/// All that is nearer than the first is drawn like this, and what is further than the second is not
/// any more, in metres.
const COMES: f32 = 62.0;
const GOES: f32 = 78.0;
/// As many squares can be there at once, each with so many meshes.
const SLOTS: usize = 40;
const MESHES: usize = 9;

type Square = [i32; 2];

/// All of the ground in one square.
pub fn square(level: &Level, lights: &Lights, [from_x, from_z]: Square) -> Meshes {
    let mut meshes = Meshes::default();
    let mut faces = Faces {
        lights,
        meshes: &mut meshes,
    };
    let [wide, _, long] = level.size();
    for z in from_z..(from_z + SQUARE).min(long) {
        for x in from_x..(from_x + SQUARE).min(wide) {
            ground::column(&mut faces, level, [x, z]);
        }
    }
    meshes.joined()
}

struct Slot {
    square: Option<Square>,
    /// Each with its name.
    nodes: Vec<(String, Mesh3D)>,
    /// How many of them have anything in them.
    used: usize,
    middle: Vec3,
    reach: f32,
    is_shown: bool,
}

/// What the thread is asked for, and what it answers.
struct Work {
    asks: Sender<Square>,
    done: Receiver<(Square, Meshes)>,
    /// What it has not answered yet.
    asked: Vec<Square>,
}

pub struct Near {
    size: Square,
    slots: Vec<Slot>,
    is_dry: bool,
    work: Work,
}

/// How far a place is from a square, along the ground.
pub fn away([x, z]: Square, at: Vec3) -> f32 {
    let off = |low: i32, at: f32| {
        let (low, high) = (low as f32 * BLOCK_SIZE, (low + SQUARE) as f32 * BLOCK_SIZE);
        (low - at).max(at - high).max(0.0)
    };
    off(x, at.x).hypot(off(z, at.z))
}

/// The squares of a level that are nearer than that to a place, the nearest first.
pub fn around([wide, long]: Square, at: Vec3, near: f32) -> Vec<Square> {
    let steps = |long: i32| (0..long).step_by(SQUARE as usize);
    let all = steps(long).flat_map(|z| steps(wide).map(move |x| [x, z]));
    let mut all: Vec<Square> = all.filter(|square| away(*square, at) < near).collect();
    all.sort_by(|a, b| away(*a, at).total_cmp(&away(*b, at)));
    all
}

/// Where somebody begins, everything is there at once.
pub fn first(level: &Level, at: Vec3) -> Vec<Square> {
    let [wide, _, long] = level.size();
    around([wide, long], at, COMES)
}

impl Near {
    pub fn new(
        name: &str,
        level: Arc<Level>,
        lights: Arc<Lights>,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let [wide, _, long] = level.size();
        let slot = |slot: usize| -> Result<Slot> {
            let nodes = (0..MESHES).map(|i| {
                let name = format!("{name} near {slot} {i}");
                let node = node(&name, empty().upload()?, manager)?;
                node.set_shader(&shader.shader);
                node.set_active(false);
                camera.add(&node);
                Ok((name, node))
            });
            Ok(Slot {
                square: None,
                nodes: nodes.collect::<Result<_>>()?,
                used: 0,
                middle: Vec3::ZERO,
                reach: 0.0,
                is_shown: false,
            })
        };
        let is_dry = lights.is_dry;
        let (asks, asked) = mpsc::channel::<Square>();
        let (answers, done) = mpsc::channel();
        // It ends when nobody can ask any more.
        let work = move || {
            for at in asked {
                if answers.send((at, square(&level, &lights, at))).is_err() {
                    return;
                }
            }
        };
        let thread = thread::Builder::new().name("ground".into()).spawn(work);
        thread.context("no thread for the ground")?;
        Ok(Self {
            size: [wide, long],
            slots: (0..SLOTS).map(slot).collect::<Result<_>>()?,
            is_dry,
            work: Work {
                asks,
                done,
                asked: Vec::new(),
            },
        })
    }

    /// Whether a square is drawn by this.
    pub fn has(&self, square: Square) -> bool {
        self.slots.iter().any(|slot| slot.square == Some(square))
    }

    /// Ask for what is near by now, leave out what is far, and take in one that is done. Returns
    /// whether anything has changed.
    pub fn follow(&mut self, eye: Vec3, manager: &Manager) -> Result<bool> {
        let mut is_new = false;
        for slot in &mut self.slots {
            if slot.square.is_some_and(|square| away(square, eye) > GOES) {
                slot.square = None;
                slot.show(false);
                is_new = true;
            }
        }
        for square in around(self.size, eye, COMES) {
            let is_asked = self.work.asked.contains(&square);
            // One at a time, so that whoever turns back does not wait for the others.
            if !is_asked && !self.has(square) && self.work.asked.len() < 2 {
                self.work.asked.push(square);
                self.work.asks.send(square).ok();
            }
        }
        if let Ok((square, meshes)) = self.work.done.try_recv() {
            self.work.asked.retain(|asked| *asked != square);
            if away(square, eye) < GOES {
                self.put(square, meshes, manager)?;
                is_new = true;
            }
        }
        Ok(is_new)
    }

    /// Draw a square like this from now on.
    pub fn put(&mut self, square: Square, meshes: Meshes, manager: &Manager) -> Result<()> {
        let free = self.slots.iter_mut().find(|slot| slot.square.is_none());
        let slot = free.context("too much ground is near")?;
        let [low, high] = meshes.bounds().map(|[x, y, z]| Vec3::new(x, y, z));
        (slot.middle, slot.reach) = (low.lerp(high, 0.5), (high - low).length() / 2.0);
        slot.used = 0;
        for (material, arrays) in meshes.0 {
            let node = slot.nodes.get(slot.used);
            let (name, node) = node.context("too much in one square of the ground")?;
            let arrays = match material {
                Material::Water => arrays.flowing(),
                _ => arrays,
            };
            node.set_mesh(manager, name, arrays.upload()?)?;
            if let Some(texture) = material.texture(self.is_dry) {
                textures::load(manager, texture)?;
                node.set_texture(manager, texture)?;
            }
            slot.used += 1;
        }
        slot.square = Some(square);
        slot.is_shown = false;
        Ok(())
    }

    /// Every node that has something in it. Each has the name of its mesh.
    pub fn nodes(&self) -> impl Iterator<Item = &Mesh3D> {
        let there = self.slots.iter().filter(|slot| slot.used > 0);
        there.flat_map(|slot| slot.nodes.iter().map(|(_, node)| node))
    }

    /// Draw what can be seen from now on.
    pub fn see(&mut self, sight: &Sight) {
        for slot in &mut self.slots {
            let is_shown = slot.square.is_some() && sight.has(slot.middle, slot.reach);
            if is_shown != slot.is_shown {
                slot.show(is_shown);
            }
        }
    }
}

impl Slot {
    fn show(&mut self, is_shown: bool) {
        self.is_shown = is_shown;
        for (_, node) in &self.nodes[..self.used] {
            node.set_active(is_shown);
        }
    }
}

/// A triangle that is too small to be seen, as there is no mesh of nothing.
fn empty() -> MeshArrays {
    let mut arrays = MeshArrays::default();
    let at = |x: f32, z: f32| [x * 0.001, -50.0, z * 0.001];
    let corners = [at(0.0, 0.0), at(0.0, 1.0), at(1.0, 0.0)];
    arrays.triangle(corners, [[0.0; 2]; 3], [[0; 3]; 3]);
    arrays
}
