//! Draws a part that is moved along a rail: the gun without it, its ghost in the slot where it would
//! go, and the part itself at the pointer.

use anyhow::{Result, ensure};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D, Scene, Vector3};

use super::carried::{Making, Wanted};
use crate::logging::events;
use crate::menus::stash::parts::Parts;
use crate::render::shaders::CloseShader;
use crate::render::voxel::{MeshArrays, boxes};
use crate::stage::Stage;

/// How many meshes the gun may take, and the part and its ghost each.
const MOST: [usize; 3] = [12, 4, 4];

struct Node {
    node: Mesh3D,
    key: String,
}

/// Where the part and its ghost are, in metres from where the part is on the gun.
#[derive(Clone, Copy, Debug)]
pub struct Moved {
    pub part: Vec3,
    pub ghost: Vec3,
    pub is_fine: bool,
}

pub struct Ghosts {
    camera: Camera3D,
    shader: CloseShader,
    /// Of the gun, of the part and of its ghost.
    nodes: [Vec<Node>; 3],
    making: Making,
    /// What the nodes show, and whether the ghost is the one that can go there.
    shown: Option<(Wanted, bool)>,
    manager: Manager,
}

impl Ghosts {
    pub fn new(scene: &Scene, stage: &Stage) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new("gunbench, moved", Vector3::default(), ahead);
        camera.set_clear_depth(true);
        camera.set_active(false);
        let shader = CloseShader::new()?;
        let node = |of: usize, i: usize| {
            let key = format!("gunbench, moved {of} {i}");
            let nothing = boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()?;
            let node = Mesh3D::new(&stage.manager, &key, &key, nothing, Vector3::default());
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            anyhow::Ok(Node { node, key })
        };
        let all = |of: usize| (0..MOST[of]).map(|i| node(of, i)).collect::<Result<_>>();
        let nodes = [all(0)?, all(1)?, all(2)?];
        scene.add(&camera);
        Ok(Self {
            camera,
            shader,
            nodes,
            making: Making::default(),
            shown: None,
            manager: stage.manager.clone(),
        })
    }

    pub fn clear(&self) {
        self.camera.set_active(false);
    }

    /// Have it made before it is needed.
    pub fn expect(&mut self, wanted: &Wanted) {
        warn(self.making.get(wanted).map(|_| ()));
    }

    /// Returns whether it is there already.
    pub fn show(&mut self, wanted: &Wanted, parts: &Parts, moved: Moved) -> bool {
        let is_there = self.put(wanted, moved.is_fine);
        let is_there = match is_there {
            Ok(is_there) => is_there,
            Err(error) => {
                warn(Err(error));
                false
            }
        };
        if !is_there {
            return false;
        }
        for (nodes, by) in self.nodes.iter().skip(1).zip([moved.part, moved.ghost]) {
            for Node { node, .. } in nodes {
                node.set_position(Vector3::new(by.x, by.y, by.z));
            }
        }
        parts.aim(&self.camera, &self.shader);
        self.camera.set_active(true);
        true
    }

    fn put(&mut self, wanted: &Wanted, is_fine: bool) -> Result<bool> {
        let Some(made) = self.making.get(wanted)? else {
            return Ok(false);
        };
        let now = (wanted.clone(), is_fine);
        if self.shown.as_ref() == Some(&now) {
            return Ok(true);
        }
        let is_same = self.shown.as_ref().is_some_and(|(of, _)| of == wanted);
        let ghost = &made.ghosts[usize::from(!is_fine)];
        for (i, meshes) in [&made.gun, &made.part, ghost].into_iter().enumerate() {
            // Only the ghost has another colour.
            if i == 2 || !is_same {
                fill(&self.nodes[i], meshes, &self.manager)?;
            }
        }
        self.shown = Some(now);
        Ok(true)
    }
}

fn fill(nodes: &[Node], meshes: &[MeshArrays], manager: &Manager) -> Result<()> {
    ensure!(meshes.len() <= nodes.len(), "it takes too many meshes");
    for (i, Node { node, key }) in nodes.iter().enumerate() {
        node.set_active(i < meshes.len());
        if let Some(mesh) = meshes.get(i) {
            node.set_mesh(manager, key, mesh.upload()?)?;
        }
    }
    Ok(())
}

fn warn(done: Result<()>) {
    if let Err(error) = done {
        let error = format!("{error:#}");
        tracing::warn!(event = events::DETAILS_MISSING, error);
    }
}
