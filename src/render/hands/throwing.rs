//! A grenade in the hands of whoever plays: it is taken out, the left hand pulls its pin, and the right
//! one throws it, over the shoulder if it is to go far, and from below if not.

use anyhow::Result;
use backup_sim::explosives::{PULLS, THROWS, Throwing};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::arms::Arms;
use super::arms::grasp::{Hand, Pose};
use super::plan::VOXEL;
use crate::content::models::{Placed, Shape};
use crate::content::placeholders;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::utils::rotation::Rotation;

/// Where the grenade is at each moment, seen from the eye, in metres.
const BELOW: Vec3 = Vec3::new(0.14, -0.42, -0.22);
const BEFORE: Vec3 = Vec3::new(0.045, -0.115, -0.36);
const READY: [Vec3; 2] = [
    // From below, and over the shoulder.
    Vec3::new(0.15, -0.20, -0.30),
    Vec3::new(0.20, -0.06, -0.30),
];
const BACK: [Vec3; 2] = [Vec3::new(0.20, -0.36, -0.14), Vec3::new(0.27, 0.02, -0.10)];
const FORWARD: [Vec3; 2] = [Vec3::new(0.09, -0.12, -0.56), Vec3::new(0.05, 0.05, -0.58)];
const AFTER: Vec3 = Vec3::new(-0.02, -0.46, -0.36);
/// The left hand: out of the view, and at the ring, seen from the grenade.
const AWAY: Vec3 = Vec3::new(-0.20, -0.46, -0.24);
const AT_RING: Vec3 = Vec3::new(-0.035, 0.045, 0.012);
const PULLED: Vec3 = Vec3::new(-0.17, -0.02, 0.05);
/// The parts of pulling the pin: it is up, the other hand is at the ring, and it comes out.
const PARTS: [f32; 3] = [0.34, 0.56, 0.78];
/// The parts of the throw: the arm goes back, and it is ahead when the grenade leaves the hand.
const GOES_BACK: f32 = 0.14;
/// Seconds in which most of the way to where a hand should be is done, and in a throw.
const FOLLOWS: f32 = 0.055;
const SWINGS: f32 = 0.022;
/// How the hands and the grenade are turned.
const RIGHT: [f32; 3] = [58.0, 28.0, -38.0];
const LEFT: [f32; 3] = [30.0, -58.0, 34.0];
const TILTS: [f32; 3] = [-14.0, 24.0, -16.0];

struct Kind {
    /// As it is, and without its pin.
    states: [Vec<Mesh3D>; 2],
}

pub struct Thrower {
    kinds: Vec<Kind>,
    /// Where the grenade and the left hand are, if there is one in the hands.
    at: Option<[Vec3; 2]>,
}

impl Thrower {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let state = |folder: &str| -> Result<Vec<Mesh3D>> {
            let model = Shape::load(folder)?.whole();
            let middle = model.size().map(|n| n as f32 / 2.0);
            let arrays = model.whole(VOXEL, middle);
            let nodes = arrays.iter().enumerate().map(|(part, arrays)| {
                let name = format!("{folder} {part} in hand");
                let mesh = crate::render::voxel::node(&name, arrays.upload()?, manager)?;
                mesh.set_shader(&shader.shader);
                mesh.set_active(false);
                camera.add(&mesh);
                Ok(mesh)
            });
            nodes.collect()
        };
        let folders = placeholders::grenades().filter_map(|kind| placeholders::looks(kind).model);
        let kinds = folders.map(|folder| {
            let states = [state(folder)?, state(&format!("{folder}/live"))?];
            anyhow::Ok(Kind { states })
        });
        Ok(Self {
            kinds: kinds.collect::<Result<_>>()?,
            at: None,
        })
    }

    /// Show the one that is in the hands `delta` seconds after the last time, if there is one.
    pub fn show(&mut self, now: Option<&Throwing>, delta: f32, tint: Color, arms: &mut Arms) {
        let nodes = self.kinds.iter().flat_map(|kind| kind.states.iter());
        nodes.flatten().for_each(|mesh| mesh.set_active(false));
        let Some(now) = now else {
            self.at = None;
            return;
        };
        // Its gun is still on its way down.
        if now.lowered() < 1.0 && now.thrown == 0 {
            self.at = Some([BELOW, AWAY]);
            return;
        }
        let wanted = wanted(now);
        let follows = if now.thrown > 0 { SWINGS } else { FOLLOWS };
        let part = 1.0 - (-delta / follows).exp();
        let before = self.at.unwrap_or([BELOW, AWAY]);
        let at: [Vec3; 2] = std::array::from_fn(|i| before[i] + (wanted[i] - before[i]) * part);
        self.at = Some(at);
        if now.lowered() < 1.0 {
            return;
        }
        let turned = |[x, y, z]: [f32; 3]| {
            Rotation::about(0, x)
                .then(Rotation::about(1, y))
                .then(Rotation::about(2, z))
        };
        arms.hold(
            [
                (
                    Pose::RightGuard,
                    at[0] + Vec3::new(0.0, -0.012, 0.0),
                    turned(RIGHT),
                ),
                (Pose::Rack, at[1], turned(LEFT)),
            ],
            tint,
        );
        let kind = self.kinds.get(usize::from(now.kind));
        let Some(kind) = kind.filter(|_| now.is_held()) else {
            return;
        };
        let is_live = f32::from(now.pulled) >= PARTS[2] * f32::from(PULLS);
        let [x, y, z] = turned(TILTS).euler();
        for mesh in &kind.states[usize::from(is_live)] {
            mesh.set_position(vector(at[0]));
            mesh.set_euler(x, y, z);
            mesh.set_tint(tint);
            mesh.set_active(true);
        }
    }
}

/// Where the grenade and the left hand should be now.
fn wanted(now: &Throwing) -> [Vec3; 2] {
    let pulled = f32::from(now.pulled) / f32::from(PULLS);
    let way = usize::from(now.is_far || !now.let_go);
    if now.thrown > 0 {
        let part = f32::from(now.thrown) / f32::from(THROWS);
        let at = match part {
            part if part < GOES_BACK => BACK[way],
            _ if now.is_held() => FORWARD[way],
            _ => AFTER,
        };
        return [at, AWAY];
    }
    let [up, there, out] = PARTS;
    let left = match pulled {
        pulled if pulled < up => AWAY,
        pulled if pulled < there => BEFORE + AT_RING,
        pulled if pulled < out => BEFORE + AT_RING + Vec3::new(-0.02, 0.0, 0.01),
        pulled if pulled < 1.0 => BEFORE + PULLED,
        _ => AWAY,
    };
    [if pulled < 1.0 { BEFORE } else { READY[way] }, left]
}

/// A hand in this pose around something that is there.
pub(super) fn hand(pose: Pose, wrist: Vec3, at: Vec3, turn: Rotation) -> Hand {
    Hand {
        pose,
        wrist: Placed {
            turn,
            by: at + turn.turn(wrist),
        },
    }
}
