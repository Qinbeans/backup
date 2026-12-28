//! The arms that hold a gun: hands in several poses, and sleeves from each to its shoulder.
//! Their models are in `packs/core/arms`, the hands once for everything that can be on them.

pub mod grasp;
pub mod reach;

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::carry::{Carried, Moment};
use super::casings::SHELL;
use super::plan::{Plan, VOXEL};
use crate::content::models::{Placed, Shape};
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::{MeshArrays, boxes};
use crate::utils::rotation::Rotation;
use grasp::{Grasp, Pose, Shown, Wrists};
use reach::Side;

/// The edge of one of their voxels, in metres. They are as coarse as people are, and not as
/// fine as guns.
pub const COARSE: f32 = VOXEL * 2.0;
/// What is on the hands of someone who wears nothing on them.
const BARE: &str = "bare_hands";
const SIDES: [Side; 2] = [Side::Right, Side::Left];

/// A model that is moved as a whole. It may have too many voxels for one mesh.
struct Limb(Vec<Mesh3D>);

pub struct Arms {
    /// Each pose is only ever taken by one of the two hands.
    hands: Vec<(Pose, Limb)>,
    /// From the wrist to the elbow, and on to the shoulder.
    sleeves: [[Limb; 2]; 2],
    /// The one that goes in next.
    shell: Mesh3D,
    wrists: Wrists,
    grasp: Grasp,
}

impl Arms {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let limb = |shape: &Shape, joint: &str, name: &str| {
            let joint = point(shape, joint)?;
            Limb::new(shape, joint, name, camera, shader, manager)
        };
        let (mut hands, mut wrists) = (Vec::new(), [Vec3::ZERO; Pose::ALL.len()]);
        for pose in Pose::ALL {
            let shape = hand(pose)?;
            wrists[pose as usize] = wrist(&shape)?;
            hands.push((pose, limb(&shape, "wrist", pose.name())?));
        }
        let shell = boxes::closed(&SHELL, VOXEL).upload()?;
        let shell = super::node("shell in hand", shell, manager)?;
        shell.set_shader(&shader.shader);
        shell.set_active(false);
        camera.add(&shell);
        let lower = Shape::load("arms/sleeve")?;
        let upper = Shape::load("arms/upper_sleeve")?;
        let sleeves = |side: &str| {
            Ok::<_, anyhow::Error>([
                limb(&lower, "wrist", &format!("{side} sleeve"))?,
                limb(&upper, "elbow", &format!("{side} upper sleeve"))?,
            ])
        };
        let sleeves = [sleeves("right")?, sleeves("left")?];
        Ok(Self {
            hands,
            sleeves,
            shell,
            wrists,
            grasp: Grasp::default(),
        })
    }

    /// Show them at a gun, `delta` seconds after the last time.
    pub fn show(&mut self, plan: &Plan, carried: &Carried, now: &Moment, delta: f32, tint: Color) {
        let Shown { hands, shell } = self.grasp.follow(plan, &self.wrists, carried, now, delta);
        for (pose, limb) in &self.hands {
            match hands.iter().find(|hand| hand.pose == *pose) {
                Some(hand) => limb.show(hand.wrist, tint),
                None => limb.hide(),
            }
        }
        for ((hand, side), sleeves) in hands.iter().zip(SIDES).zip(&self.sleeves) {
            let arm = reach::arm(side, hand.wrist.by);
            for (sleeve, at) in sleeves.iter().zip(arm) {
                sleeve.show(at, tint);
            }
        }
        self.shell.set_active(shell.is_some());
        if let Some(at) = shell {
            // It is made lying across.
            let [x, y, z] = Rotation::about(1, 90.0).then(at.turn).euler();
            self.shell.set_position(vector(at.by));
            self.shell.set_euler(x, y, z);
            self.shell.set_tint(tint);
        }
    }

    pub fn hide(&mut self) {
        let hands = self.hands.iter().map(|(_, limb)| limb);
        hands
            .chain(self.sleeves.iter().flatten())
            .for_each(Limb::hide);
        self.shell.set_active(false);
        self.grasp.put_away();
    }
}

impl Limb {
    fn new(
        shape: &Shape,
        origin: [f32; 3],
        name: &str,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let piece = shape.pieces.first().context("an arm has no model")?;
        let arrays = piece.model.whole(COARSE, origin);
        let node = |(i, arrays): (usize, &MeshArrays)| {
            let mesh = super::node(&format!("arm {name} {i}"), arrays.upload()?, manager)?;
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(mesh)
        };
        let nodes = arrays.iter().enumerate().map(node);
        Ok(Self(nodes.collect::<Result<_>>()?))
    }

    fn show(&self, at: Placed, tint: Color) {
        let [x, y, z] = at.turn.euler();
        for mesh in &self.0 {
            mesh.set_position(vector(at.by));
            mesh.set_euler(x, y, z);
            mesh.set_tint(tint);
            mesh.set_active(true);
        }
    }

    fn hide(&self) {
        self.0.iter().for_each(|mesh| mesh.set_active(false));
    }
}

/// The model of a hand.
pub fn hand(pose: Pose) -> Result<Shape> {
    Shape::load(&format!("arms/{BARE}/{}", pose.name()))
}

#[cfg(test)]
pub fn wrists() -> Result<Wrists> {
    let mut wrists = [Vec3::ZERO; Pose::ALL.len()];
    for pose in Pose::ALL {
        wrists[pose as usize] = wrist(&hand(pose)?)?;
    }
    Ok(wrists)
}

fn point(shape: &Shape, name: &str) -> Result<[f32; 3]> {
    let point = shape.point(name);
    point.with_context(|| format!("an arm has no point {name}"))
}

/// From what a hand holds to its wrist, in metres.
fn wrist(shape: &Shape) -> Result<Vec3> {
    let (wrist, hold) = (point(shape, "wrist")?, point(shape, "hold")?);
    let [x, y, z] = std::array::from_fn(|i| (wrist[i] - hold[i]) * COARSE);
    Ok(Vec3::new(x, y, z))
}
