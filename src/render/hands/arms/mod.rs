//! The arms that hold a gun: hands in several poses, and sleeves from each to its shoulder.
//! Their models are in `packs/core/arms`, the hands once for everything that can be on them.

pub mod grasp;
pub mod reach;

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::carry::{Carried, Moment};
use super::casings::{BIG, SHELL};
use super::plan::{BREECH, Plan, VOXEL};
use crate::content::looks::{Colours, Kind, Looks};
use crate::content::models::{Placed, Shape};
use crate::content::pack::Item;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::vision::warmth;
use crate::render::voxel::{MeshArrays, boxes};
use crate::utils::rotation::Rotation;
use grasp::{Grasp, Hand, Pose, Shown, Wrists};
use reach::Side;

/// The edge of one of their voxels, in metres. They are as coarse as people are, and not as
/// fine as guns.
pub const COARSE: f32 = VOXEL * 2.0;
/// What is on the hands of someone who wears nothing on them.
const BARE: &str = "bare_hands";
/// What blood leaves of red, green and blue light.
const BLOODY: [f32; 3] = [0.6, 0.27, 0.25];
const SIDES: [Side; 2] = [Side::Right, Side::Left];

/// A model that is moved as a whole. It may have too many voxels for one mesh.
struct Limb(Vec<Mesh3D>);

pub struct Arms {
    /// The folder in `arms` of what they look like.
    look: String,
    /// What the skin has instead of the colours of the model.
    skin: Colours,
    /// Each pose is only ever taken by one of the two hands.
    hands: Vec<(Pose, Limb)>,
    /// From the wrist to the elbow, and on to the shoulder.
    sleeves: [[Limb; 2]; 2],
    /// The one that goes in next.
    shell: Mesh3D,
    /// The same for a launcher.
    big: Mesh3D,
    wrists: Wrists,
    grasp: Grasp,
    /// Which of them are broken, the left and the right one.
    pub hurt: [bool; 2],
    /// How much the left one is at the goggles, and how high those are.
    pub lifts: (f32, f32),
    /// Whether they are marked as warm, for goggles that show that.
    pub are_warm: bool,
}

impl Arms {
    pub fn new(
        gloves: Option<&str>,
        looks: Looks,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let shirt = looks.colours(Kind::Shirt);
        let limb = |shape: &Shape, joint: &str, name: &str| {
            let joint = point(shape, joint)?;
            Limb::new(shape, joint, &shirt, name, camera, shader, manager)
        };
        let round = |parts: &[_], name: &str| {
            let mesh = boxes::closed(parts, VOXEL).upload()?;
            let mesh = crate::render::voxel::node(name, mesh, manager)?;
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            anyhow::Ok(mesh)
        };
        let shell = round(&SHELL, "shell in hand")?;
        let big = round(&BIG, "round in hand")?;
        let lower = Shape::load("arms/sleeve")?;
        let upper = Shape::load("arms/upper_sleeve")?;
        let sleeves = |side: &str| {
            Ok::<_, anyhow::Error>([
                limb(&lower, "wrist", &format!("{side} sleeve"))?,
                limb(&upper, "elbow", &format!("{side} upper sleeve"))?,
            ])
        };
        let sleeves = [sleeves("right")?, sleeves("left")?];
        let mut arms = Self {
            look: String::new(),
            skin: looks.colours(Kind::Face),
            hands: Vec::new(),
            sleeves,
            shell,
            big,
            wrists: [Vec3::ZERO; Pose::ALL.len()],
            grasp: Grasp::default(),
            hurt: [false; 2],
            lifts: (0.0, 0.0),
            are_warm: false,
        };
        arms.wear(gloves, camera, shader, manager)?;
        Ok(arms)
    }

    /// Have what is in this folder of the pack on the hands from now on, or nothing.
    pub fn wear(
        &mut self,
        gloves: Option<&str>,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<()> {
        let look = look(gloves)?;
        if look == self.look {
            return Ok(());
        }
        // Before the new ones come, as they have the same names.
        for (_, limb) in self.hands.drain(..) {
            for mesh in &limb.0 {
                camera.remove(mesh);
            }
        }
        let nothing = Colours::new();
        let colours = if look == BARE { &self.skin } else { &nothing };
        for pose in Pose::ALL {
            let shape = posed(&look, pose)?;
            let (joint, name) = (point(&shape, "wrist")?, format!("{pose:?}"));
            self.wrists[pose as usize] = wrist(&shape)?;
            let limb = Limb::new(&shape, joint, colours, &name, camera, shader, manager)?;
            self.hands.push((pose, limb));
        }
        self.look = look;
        Ok(())
    }

    /// Show them at a gun, `delta` seconds after the last time.
    pub fn show(&mut self, plan: &Plan, carried: &Carried, now: &Moment, delta: f32, tint: Color) {
        let Shown { mut hands, shell } = self.grasp.follow(plan, &self.wrists, carried, now, delta);
        if self.lifts.0 > 0.0 {
            hands[1] = lifting(hands[1], self.lifts);
        }
        self.put(hands, [reach::DOWN; 2], tint);
        let is_big = plan.shape.point(BREECH).is_some();
        for (mesh, is_own) in [(&self.shell, !is_big), (&self.big, is_big)] {
            let at = shell.filter(|_| is_own);
            mesh.set_active(at.is_some());
            if let Some(at) = at {
                // It is made lying across.
                let [x, y, z] = Rotation::about(1, 90.0).then(at.turn).euler();
                mesh.set_position(vector(at.by));
                mesh.set_euler(x, y, z);
                mesh.set_tint(tint);
            }
        }
    }

    /// `rather` is which way each elbow would rather be.
    fn put(&self, hands: [Hand; 2], rather: [Vec3; 2], tint: Color) {
        let own = |side: Side| {
            let own = match self.hurt[side as usize] {
                true => bloody(tint),
                false => tint,
            };
            match self.are_warm {
                true => warmth("hand", None, own),
                false => own,
            }
        };
        for (pose, limb) in &self.hands {
            match hands.iter().zip(SIDES).find(|(hand, _)| hand.pose == *pose) {
                Some((hand, side)) => limb.show(hand.wrist, own(side)),
                None => limb.hide(),
            }
        }
        for (i, (hand, side)) in hands.iter().zip(SIDES).enumerate() {
            let arm = reach::arm(side, rather[i], hand.wrist.by);
            let sleeves = &self.sleeves[i];
            for (sleeve, at) in sleeves.iter().zip(arm) {
                sleeve.show(at, own(side));
            }
        }
    }

    /// Show them without a gun: what each hand is shaped for, where the middle of what it holds is, and how
    /// it is turned. The right one comes first.
    pub fn hold(&mut self, held: [(Pose, Vec3, Rotation); 2], rather: [Vec3; 2], tint: Color) {
        let hands = held.map(|(pose, at, turn)| {
            super::throwing::hand(pose, self.wrists[pose as usize], at, turn)
        });
        self.put(hands, rather, tint);
        self.shell.set_active(false);
        self.big.set_active(false);
        self.grasp.put_away();
    }

    /// Show them as fists around a haft that goes this way through both of them. The right one comes first. One is
    /// at the goggles instead while those are turned up or down.
    pub fn swing(&mut self, fists: [Vec3; 2], haft: Vec3, elbows: [Vec3; 2], tint: Color) {
        let mut hands = std::array::from_fn(|i| {
            let (pose, side) = ([Pose::Fist, Pose::LeftFist][i], SIDES[i]);
            let wrist = self.wrists[pose as usize];
            let turn = reach::around(side, wrist, haft, |wrist| {
                reach::forearm(side, elbows[i], fists[i] + wrist)
            });
            super::throwing::hand(pose, wrist, fists[i], turn)
        });
        if self.lifts.0 > 0.0 {
            hands[1] = lifting(hands[1], self.lifts);
        }
        self.put(hands, elbows, tint);
        self.shell.set_active(false);
        self.big.set_active(false);
        self.grasp.put_away();
    }

    /// How a hand is turned that would be turned like this, with a straight wrist.
    pub fn along(
        &self,
        (side, rather): (Side, Vec3),
        (pose, at, turn): (Pose, Vec3, Rotation),
    ) -> Rotation {
        reach::along(side, rather, self.wrists[pose as usize], at, turn)
    }

    pub fn hide(&mut self) {
        let hands = self.hands.iter().map(|(_, limb)| limb);
        hands
            .chain(self.sleeves.iter().flatten())
            .for_each(Limb::hide);
        self.shell.set_active(false);
        self.big.set_active(false);
        self.grasp.put_away();
    }
}

/// Where the left hand holds goggles that are before the eyes, seen from those, and how it is turned there: from
/// below, the fingers up. And how far up it goes with them, for each half of the view's height, and at most.
const AT_GOGGLES: Vec3 = Vec3::new(-0.085, -0.085, -0.25);
const AT_GOGGLES_TURN: [f32; 3] = [62.0, -24.0, 0.0];
const WITH_GOGGLES: (f32, f32) = (0.13, 1.5);

/// The left hand on its way from what it does to the goggles.
fn lifting(hand: Hand, (there, raised): (f32, f32)) -> Hand {
    let [up, left, over] = AT_GOGGLES_TURN;
    let turn = Rotation::about(0, up)
        .then(Rotation::about(1, left))
        .then(Rotation::about(2, over));
    let (metres, most) = WITH_GOGGLES;
    let at = AT_GOGGLES + Vec3::new(0.0, raised.min(most) * metres, 0.0);
    let from = hand.wrist;
    let way = from.turn.back().then(turn).as_one() * there;
    Hand {
        pose: if there > 0.5 { Pose::Guard } else { hand.pose },
        wrist: Placed {
            turn: from.turn.then(Rotation::of_one(way)),
            by: from.by + (at - from.by) * there,
        },
    }
}

/// The same light on an arm that is covered in blood.
fn bloody(tint: Color) -> Color {
    let all = [tint.r, tint.g, tint.b];
    let [r, g, b] = std::array::from_fn(|i| (f32::from(all[i]) * BLOODY[i]) as u8);
    Color::rgb(r, g, b)
}

impl Limb {
    fn new(
        shape: &Shape,
        origin: [f32; 3],
        colours: &Colours,
        name: &str,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let piece = shape.pieces.first().context("an arm has no model")?;
        let arrays = piece.model.recoloured(colours).whole(COARSE, origin);
        let node = |(i, arrays): (usize, &MeshArrays)| {
            let mesh =
                crate::render::voxel::node(&format!("arm {name} {i}"), arrays.upload()?, manager)?;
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

/// What hands look like with this on them.
pub fn look(gloves: Option<&str>) -> Result<String> {
    let Some(folder) = gloves else {
        return Ok(BARE.into());
    };
    let look = Item::load(folder)?.hands;
    look.with_context(|| format!("{folder} is not for hands"))
}

/// The model of a hand that looks like that, in this pose.
pub fn posed(look: &str, pose: Pose) -> Result<Shape> {
    let shape = hand(look, pose.name())?;
    Ok(if pose.is_mirrored() {
        shape.mirrored()
    } else {
        shape
    })
}

/// The model of a hand that looks like that, by the name of its pose.
pub fn hand(look: &str, pose: &str) -> Result<Shape> {
    Shape::load(&format!("arms/{look}/{pose}"))
}

#[cfg(test)]
pub fn wrists() -> Result<Wrists> {
    let mut wrists = [Vec3::ZERO; Pose::ALL.len()];
    for pose in Pose::ALL {
        wrists[pose as usize] = wrist(&posed(BARE, pose)?)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is on them, hands are held in the same way.
    #[test]
    fn gloves_have_every_pose_that_bare_hands_have() {
        for gloves in ["items/work_gloves", "items/dark_gloves"] {
            let look = look(Some(gloves)).unwrap();
            assert_ne!(look, BARE);
            for pose in Pose::ALL {
                let [bare, gloved] = [BARE, &look].map(|look| hand(look, pose.name()).unwrap());
                assert_eq!(wrist(&bare).unwrap(), wrist(&gloved).unwrap(), "{pose:?}");
            }
        }
        assert!(look(Some("items/helmet")).is_err());
    }
}
