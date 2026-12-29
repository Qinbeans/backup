//! What was put down and lies on the floor.
//!
//! Nodes and meshes are all made before the raid begins and used over and over, so however much is
//! thrown out, there are never more of them. What the meshes look like is worked out on a thread of
//! its own, as a gun takes longer than a frame.

mod look;

use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::level::{Lights, Sight, to_color};
use super::shaders::WorldShader;
use super::view::vector;
use super::voxel::{MeshArrays, boxes};
use crate::utils::rotation::Rotation;
pub use look::Look;

/// How many things are drawn at most, and how many that look different. The newest come first.
const MOST: usize = 96;
const MOST_LOOKS: usize = 40;
/// Meshes, with some to spare for what is still seen while others take its place.
const MESHES: usize = MOST_LOOKS + 8;
/// What a node shows that shows nothing.
const NOTHING: &str = "nothing on the floor";
/// How far above the floor its light is taken from, in metres, so that the floor is not in it.
const ABOVE: f32 = 0.1;

/// Something that lies there.
#[derive(Clone, Debug, PartialEq)]
pub struct Lies {
    /// How many were put down before it. No two have the same.
    pub number: u64,
    pub look: Look,
    /// The middle of its underside, and how it is turned.
    pub at: Vec3,
    pub turn: Rotation,
    /// How far it reaches from there, in metres.
    pub reach: f32,
}

struct Node {
    mesh: Mesh3D,
    lies: Option<Lies>,
    /// The number of the mesh that it shows now. While another one is made, that is still the
    /// one before.
    shows: Option<usize>,
}

/// A mesh, and what it is of.
#[derive(Default)]
struct Made {
    look: Option<Look>,
    is_ready: bool,
}

/// Works out meshes, one after another.
struct Maker {
    asks: Sender<(usize, Look)>,
    answers: Receiver<(usize, Look, Result<MeshArrays>)>,
}

impl Maker {
    fn new() -> Result<Self> {
        let (asks, asked) = channel::<(usize, Look)>();
        let (answer, answers) = channel();
        let work = move || {
            // It ends with the raid, when nobody can ask any more.
            for (mesh, look) in asked {
                let arrays = look.laid().map(|laid| laid.arrays());
                if answer.send((mesh, look, arrays)).is_err() {
                    break;
                }
            }
        };
        let thread = thread::Builder::new().name("floor".into());
        thread.spawn(work).context("no thread for the floor")?;
        Ok(Self { asks, answers })
    }
}

pub struct Floor {
    nodes: Vec<Node>,
    made: Vec<Made>,
    maker: Maker,
    /// How many meshes are being made.
    waits: usize,
    /// Which node is lit again in the next frame.
    next: usize,
}

fn key(mesh: usize) -> String {
    format!("mesh {mesh} on the floor")
}

fn nothing() -> Result<beam::Mesh> {
    boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()
}

/// Those of all things that are drawn: the newest, as long as there are not too many or too many
/// that look different.
fn drawn(mut all: Vec<Lies>) -> Vec<Lies> {
    all.sort_by_key(|lies| std::cmp::Reverse(lies.number));
    let mut looks: Vec<Look> = Vec::new();
    all.retain(|lies| {
        let is_known = looks.contains(&lies.look);
        if !is_known && looks.len() < MOST_LOOKS {
            looks.push(lies.look.clone());
            return true;
        }
        is_known
    });
    all.truncate(MOST);
    all
}

impl Floor {
    /// All of its nodes are made here, because they cannot be added easily later.
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let mut nodes = Vec::new();
        for i in 0..MOST {
            let name = format!("thing {i} on the floor");
            let mesh = Mesh3D::new(manager, &name, NOTHING, nothing()?, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            nodes.push(Node {
                mesh,
                lies: None,
                shows: None,
            });
        }
        Ok(Self {
            nodes,
            made: (0..MESHES).map(|_| Made::default()).collect(),
            maker: Maker::new()?,
            waits: 0,
            next: 0,
        })
    }

    /// These are all the things that lie there from now on.
    pub fn set(&mut self, all: Vec<Lies>, lights: &Lights, manager: &Manager) -> Result<()> {
        let mut new = drawn(all);
        for node in &mut self.nodes {
            let Some(lies) = &mut node.lies else { continue };
            match new.iter().position(|one| one.number == lies.number) {
                // It can have another part on it, but it stays where it is.
                Some(same) => *lies = new.swap_remove(same),
                None => node.clear(manager)?,
            }
        }
        let mut free = self.nodes.iter_mut().filter(|node| node.lies.is_none());
        for lies in new {
            let Some(node) = free.next() else { break };
            let [x, y, z] = lies.turn.euler();
            node.mesh.set_position(vector(lies.at));
            node.mesh.set_euler(x, y, z);
            node.mesh.set_tint(lit(lies.at, lights));
            node.lies = Some(lies);
        }
        self.assign(manager)
    }

    /// Give each node its mesh if there is one, and have those made that are missing.
    fn assign(&mut self, manager: &Manager) -> Result<()> {
        for i in 0..self.nodes.len() {
            let Some(look) = self.nodes[i].lies.as_ref().map(|lies| lies.look.clone()) else {
                continue;
            };
            let is_it = |made: &Made| made.look.as_ref() == Some(&look);
            if let Some(mesh) = self.made.iter().position(is_it) {
                let node = &mut self.nodes[i];
                if self.made[mesh].is_ready && node.shows != Some(mesh) {
                    node.mesh.use_mesh(manager, &key(mesh))?;
                    node.shows = Some(mesh);
                }
                continue;
            }
            let Some(mesh) = self.free() else { continue };
            self.made[mesh] = Made {
                look: Some(look.clone()),
                is_ready: false,
            };
            let asked = self.maker.asks.send((mesh, look));
            asked.ok().context("nobody makes what lies on the floor")?;
            self.waits += 1;
        }
        Ok(())
    }

    /// A mesh that nothing needs: one that was never made, or whose things are gone.
    fn free(&self) -> Option<usize> {
        let is_free = |mesh: &usize| {
            let look = self.made[*mesh].look.as_ref();
            !self.nodes.iter().any(|node| {
                let wants = node.lies.as_ref().map(|lies| &lies.look);
                node.shows == Some(*mesh) || (look.is_some() && wants == look)
            })
        };
        let mut all = 0..self.made.len();
        let new = all.clone().find(|mesh| self.made[*mesh].look.is_none());
        new.or_else(|| all.find(is_free))
    }

    /// Take what has been made since the last frame: one at a time, or all of it if `waits` says
    /// that every frame has to be complete.
    fn take(&mut self, waits: bool, manager: &Manager) -> Result<()> {
        while self.waits > 0 {
            let answer = if waits {
                self.maker.answers.recv().ok()
            } else {
                match self.maker.answers.try_recv() {
                    Err(TryRecvError::Empty) => return Ok(()),
                    answer => answer.ok(),
                }
            };
            let (mesh, look, arrays) = answer.context("the floor's thread has stopped")?;
            self.waits -= 1;
            // Meanwhile it may have become something else.
            if self.made[mesh].look.as_ref() != Some(&look) {
                continue;
            }
            let arrays = arrays?;
            let wants = |node: &&mut Node| node.lies.as_ref().is_some_and(|l| l.look == look);
            let Some(node) = self.nodes.iter_mut().find(wants) else {
                self.made[mesh] = Made::default();
                continue;
            };
            node.mesh.set_mesh(manager, &key(mesh), arrays.upload()?)?;
            node.shows = Some(mesh);
            self.made[mesh].is_ready = true;
            self.assign(manager)?;
            if !waits {
                break;
            }
        }
        Ok(())
    }

    /// Draw whatever can be seen of it.
    pub fn show(
        &mut self,
        sight: &Sight,
        lights: &Lights,
        waits: bool,
        manager: &Manager,
    ) -> Result<()> {
        self.take(waits, manager)?;
        // It gets dark slowly, so one of them in each frame will do.
        self.next = (self.next + 1) % MOST;
        let next = self.nodes.get(self.next);
        if let Some((node, lies)) = next.and_then(|node| Some((node, node.lies.as_ref()?))) {
            node.mesh.set_tint(lit(lies.at, lights));
        }
        for node in &self.nodes {
            let seen = node.lies.as_ref().filter(|_| node.shows.is_some());
            let seen = seen.is_some_and(|lies| sight.has(lies.at, lies.reach));
            node.mesh.set_active(seen);
        }
        Ok(())
    }

    /// Let go of all the meshes. beam keeps one under every name, so those are nothing then.
    pub fn free_all(&mut self, manager: &Manager) -> Result<()> {
        for node in &mut self.nodes {
            node.clear(manager)?;
        }
        let Some(node) = self.nodes.first() else {
            return Ok(());
        };
        for (mesh, made) in self.made.iter_mut().enumerate() {
            if made.is_ready {
                node.mesh.set_mesh(manager, &key(mesh), nothing()?)?;
            }
            *made = Made::default();
        }
        Ok(node.mesh.use_mesh(manager, NOTHING)?)
    }
}

impl Node {
    fn clear(&mut self, manager: &Manager) -> Result<()> {
        self.lies = None;
        self.mesh.set_active(false);
        if self.shows.take().is_some() {
            self.mesh.use_mesh(manager, NOTHING)?;
        }
        Ok(())
    }
}

/// As light as the floor around it.
fn lit(at: Vec3, lights: &Lights) -> Color {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let [r, g, b] = lights.at(at + up * ABOVE, up).map(to_color);
    Color::rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lies(number: u64, look: usize) -> Lies {
        Lies {
            number,
            look: Look::Magazine(format!("{look}")),
            at: Vec3::ZERO,
            turn: Rotation::NONE,
            reach: 0.1,
        }
    }

    #[test]
    fn only_the_newest_are_drawn_when_there_are_too_many() {
        let numbers = |all| drawn(all).iter().map(|one| one.number).collect::<Vec<_>>();
        let alike = (0..200).map(|i| lies(i, 0)).collect();
        assert_eq!(numbers(alike), (104..200).rev().collect::<Vec<_>>());
        let different = (0..200).map(|i| lies(i, i as usize)).collect();
        assert_eq!(numbers(different), (160..200).rev().collect::<Vec<_>>());
        // An old one that looks like a new one costs little.
        let mixed = (0..60).map(|i| lies(i, if i == 0 { 59 } else { i as usize }));
        let mixed = numbers(mixed.collect());
        assert!(mixed.contains(&0) && !mixed.contains(&1) && mixed.len() == 41);
    }
}
