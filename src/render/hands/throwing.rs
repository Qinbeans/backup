//! A grenade in the hands of whoever plays: it is taken out, the left hand pulls its pin, and the right
//! one throws it, over the shoulder if it is to go far, and from below if not.

use anyhow::Result;
use backup_sim::explosives::{Cooking, PULLS, THROWS, Throwing};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::arms::Arms;
use super::arms::grasp::{Hand, Pose};
use super::arms::reach::{self, Side};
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
const AT_RING: Vec3 = Vec3::new(-0.030, 0.042, 0.008);
const PULLED: Vec3 = Vec3::new(-0.17, -0.02, 0.05);
/// The parts of pulling the pin: it is up, the other hand is at the ring, and it comes out.
const PARTS: [f32; 3] = [0.34, 0.56, 0.78];
/// The parts of the throw: the arm goes back, and it is ahead when the grenade leaves the hand.
const GOES_BACK: f32 = 0.14;
/// Seconds in which most of the way to where a hand should be is done, and in a throw.
const FOLLOWS: f32 = 0.055;
const SWINGS: f32 = 0.022;
/// The middle of the room in the right hand, seen from what it is said to hold.
const IN_HAND: Vec3 = Vec3::new(-0.005, 0.0, 0.0);
/// Which way the elbows would rather be: the left arm comes from its side to the ring.
const ELBOWS: [Vec3; 2] = [reach::DOWN, reach::OUT];
/// How the hands would like to be turned. They go with their arms from there.
const RIGHT: [f32; 3] = [18.0, 12.0, 8.0];
const LEFT: [f32; 3] = [0.0, 0.0, 35.0];
/// How the grenade is turned in the hand: its ring is on the side of the left one, and its lever below the
/// thumb.
const LEVER: f32 = 200.0;

struct Kind {
    /// As it is, without its pin, and without its lever as well.
    states: [Vec<Mesh3D>; 3],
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
            let arrays = model.whole(VOXEL, middle(model.size()));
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
            let without = |what: &str| state(&format!("{folder}/{what}"));
            let states = [state(folder)?, without("pulled")?, without("live")?];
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
        let [right, left] = [
            ((Side::Right, ELBOWS[0]), Pose::RightCup, at[0], RIGHT),
            ((Side::Left, ELBOWS[1]), Pose::Pull, at[1], LEFT),
        ]
        .map(|(side, pose, at, how)| (pose, at, arms.along(side, (pose, at, turned(how)))));
        arms.hold([right, left], ELBOWS, tint);
        let kind = self.kinds.get(usize::from(now.kind));
        let Some(kind) = kind.filter(|_| now.is_held()) else {
            return;
        };
        let state = match now.cooking {
            Cooking::For(_) => 2,
            Cooking::No => usize::from(f32::from(now.pulled) >= PARTS[2] * f32::from(PULLS)),
        };
        // It goes with the hand that it is in.
        let [x, y, z] = Rotation::about(1, LEVER).then(right.2).euler();
        let by = at[0] + right.2.turn(IN_HAND);
        for mesh in &kind.states[state] {
            mesh.set_position(vector(by));
            mesh.set_euler(x, y, z);
            mesh.set_tint(tint);
            mesh.set_active(true);
        }
    }
}

/// The thickest part of a grenade of this size. Its body is round and as wide as the model; the lever is
/// ahead of it, and what is screwed in is above.
fn middle([wide, _, high]: [i32; 3]) -> [f32; 3] {
    let half = wide as f32 / 2.0;
    [half, half, high as f32 * 0.4]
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
