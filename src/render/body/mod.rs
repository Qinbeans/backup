//! Somebody's body in a pose, with what is worn and held: an enemy, or the player as others see
//! them. Whoever shows one says how its pieces are moved, where it is, and how light it is there.

mod gun;
mod hands;
mod reach;
pub mod swinging;

use std::cell::Cell;
use std::rc::Rc;

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Color, Mesh3D};

use super::view::vector;
use super::voxel::{MeshArrays, VOXEL as FINE};
use crate::content::kit::Gun;
use crate::content::looks::{Colours, Kind};
use crate::content::models::{Placed, Shape, loaded};
use crate::content::outfit::Outfit;
use crate::content::pack::HELD;
use crate::render::hands::arms::{hand, look};
use crate::render::hands::swung;
use crate::utils::rotation::Rotation;
pub use gun::{Front, held_at};
use hands::Hand;
use reach::in_hand;
#[cfg(test)]
pub use reach::misses;
pub use reach::reaches;
use swinging::{Grasped, in_fist};

/// Poses in a second, as in games of that time.
pub const POSES: f32 = 12.0;
/// How much nearer to an eye the lower arms of somebody may be than the rest, in metres.
const ARMS: f32 = 0.2;
/// The pieces that are what somebody holds, or are only there to hold it.
const HOLDS: [&str; 4] = ["hammer", "grasp", "tube", "gun"];
/// The edge of a voxel of a body, in metres.
const COARSE: f32 = 0.03;
/// The same for a gun in somebody's hand. A little larger than life, or one would hardly see it at
/// 240 lines.
const GUN: f32 = FINE * 1.2;

/// What a body is made of.
pub struct Dress {
    /// The pieces that are not there have no voxels.
    pub shape: Shape,
    /// The edge of a voxel, in metres.
    pub voxel: f32,
    /// How large the hands and the gun are, 1 for life.
    pub scale: f32,
    /// What its meshes are called: those of its pieces, and those of its gun.
    pub names: [String; 2],
    /// The colours of its bare hands, in place of those of their model.
    pub skin: Colours,
    /// What its hands look like in gloves, with the name of what is taken off with them.
    pub gloves: Option<(String, String)>,
    pub gun: Option<Gun>,
    /// The folder of the magazine in that, if it is not the one that it comes with.
    pub magazine: Option<String>,
}

impl Dress {
    /// The player, `scale` times as large as in life.
    pub fn of(outfit: &Outfit, name: &str, scale: f32) -> Result<Self> {
        let gloves = outfit
            .gloves
            .map(|folder| -> Result<_> { Ok((folder.to_owned(), look(Some(folder))?)) });
        Ok(Self {
            shape: outfit.shape()?,
            voxel: COARSE * scale,
            scale,
            names: [name.into(), format!("gun of {name}")],
            skin: outfit.looks.colours(Kind::Face),
            gloves: gloves.transpose()?,
            gun: outfit.gun.clone(),
            magazine: None,
        })
    }
}

struct Part {
    mesh: Mesh3D,
    piece: usize,
    /// Its middle, in metres from between the feet.
    middle: Vec3,
}

/// A gun in a hand.
pub struct Held {
    gun: Gun,
    meshes: Vec<Mesh3D>,
    /// What of it swings aside with a magnifier, and the hinge, in metres from the grip.
    swings: Vec<Mesh3D>,
    hinge: Vec3,
    /// What of its sights moves, each with its piece of the gun, and what says how.
    sights: Vec<(usize, Vec<Mesh3D>)>,
    shape: Rc<Shape>,
    /// Where its grip is, in voxels of the gun, and the edge of one of those, in metres.
    grip: Vec3,
    edge: f32,
    /// The piece of the model that has the hand, and where that is, in voxels of the whole.
    piece: usize,
    hand: Vec3,
}

pub struct Body {
    /// All that are alike have the same one.
    pub shape: Rc<Shape>,
    voxel: f32,
    /// Between them, in voxels of the whole.
    feet: Vec3,
    parts: Vec<Part>,
    hands: Vec<Hand>,
    held: Option<Held>,
    /// The ways from the middle of each fist to its wrist, in voxels of the whole, for what is only swung.
    fists: Option<[Vec3; 2]>,
    /// Whether nothing of it is drawn, so that it need not be hidden again in every frame.
    is_hidden: Cell<bool>,
}

/// Where all of it is at a moment.
pub struct Stance {
    placed: Vec<Placed>,
    /// Where it stands, and which way it is turned.
    at: Vec3,
    facing: Rotation,
    /// How far the gun is rolled over to the left in its hand, in degrees.
    rolled: f32,
    /// How far a magnifier on it is swung aside, from 0 to 1.
    aside: f32,
    /// How far its scope is turned, and how far the eye is at its second sight.
    sights: [f32; 2],
    /// How far its muzzle is up out of the way, in degrees, and how far the hand holds it back.
    up: f32,
    back: Vec3,
    /// How what is only swung is in the right fist.
    grasped: Grasped,
}

impl Stance {
    /// Where it stands.
    pub fn at(&self) -> Vec3 {
        self.at
    }

    /// Which way it looks.
    pub fn ahead(&self) -> Vec3 {
        self.facing.turn(Vec3::new(0.0, 0.0, -1.0))
    }

    /// All of it moved by so much.
    pub fn moved_by(mut self, by: Vec3) -> Self {
        self.at += by;
        self
    }

    pub fn with_haft(self, grasped: Grasped) -> Self {
        Self { grasped, ..self }
    }

    pub fn with_gun_kept(self, up: f32, back: Vec3) -> Self {
        Self { up, back, ..self }
    }

    pub fn with_gun_rolled(self, rolled: f32) -> Self {
        Self { rolled, ..self }
    }

    pub fn with_magnifier_aside(self, aside: f32) -> Self {
        Self { aside, ..self }
    }

    /// See [`Shape::turn_sights`].
    pub fn with_sights(self, sights: [f32; 2]) -> Self {
        Self { sights, ..self }
    }
}

impl Body {
    /// `add` makes a mesh, by its name. The gun can be one that another body had in its hand.
    pub fn new(
        dress: Dress,
        held: Option<Held>,
        add: &impl Fn(String, &MeshArrays) -> Result<Mesh3D>,
    ) -> Result<Self> {
        let feet = dress.shape.point("feet");
        let feet = feet.context("the model has no feet")?;
        let mut poses = Hand::all(&dress.shape)?;
        let fists = match &dress.gun {
            Some(gun) if !poses.is_empty() && gun.is_swung()? => Some(fists(&dress)?),
            _ => None,
        };
        if let Some(wrists) = fists {
            let points = ["hand", "support"].map(|name| dress.shape.piece_with(name));
            let hands = ["fist", "left_fist"].into_iter().zip(points).zip(wrists);
            let hands = hands.filter_map(|((pose, piece), wrist)| {
                Some((pose, piece?, dress.shape.joint(piece?) + in_fist(wrist)))
            });
            poses = hands.collect();
        }
        let replaced = |number| poses.iter().any(|(_, piece, _)| *piece == number);
        let [name, name_of_gun] = &dress.names;
        let mut parts = Vec::new();
        for (number, piece) in dress.shape.pieces.iter().enumerate() {
            if replaced(number) {
                continue;
            }
            let size = piece.model.size();
            let origin = std::array::from_fn(|i| feet[i] - piece.at[i] as f32);
            let half = |i: usize| (size[i] as f32 / 2.0 - origin[i]) * dress.voxel;
            for (i, arrays) in piece.model.whole(dress.voxel, origin).iter().enumerate() {
                parts.push(Part {
                    mesh: add(format!("{name} {} {i}", piece.name), arrays)?,
                    piece: number,
                    middle: Vec3::new(half(0), half(1), half(2)),
                });
            }
        }
        let held = dress.gun.as_ref().map(|gun| -> Result<Held> {
            if let Some(held) = held.filter(|held| held.gun == *gun) {
                return Ok(held);
            }
            let shape = match &dress.magazine {
                Some(magazine) => loaded(gun, magazine)?,
                None => Shape::of_gun(gun)?,
            };
            let grip = shape.point("grip").context("there is no point grip")?;
            let joint = shape.hinge();
            let edge = GUN * dress.scale;
            let mesh = |swings: bool| {
                let mut own = shape.clone();
                own.keep(|name| Shape::swings(name) == swings && !shape.is_turned_by_sights(name));
                let model = own.whole();
                let meshes = model.whole(edge, grip);
                let meshes = meshes.iter().enumerate();
                let what = if swings { "magnifier " } else { "" };
                let meshes =
                    meshes.map(|(i, arrays)| add(format!("{name_of_gun} {what}{i}"), arrays));
                meshes.collect::<Result<Vec<_>>>()
            };
            let swings = joint.map(|_| mesh(true)).transpose()?.unwrap_or_default();
            let hinge = joint.unwrap_or_default() - Vec3::new(grip[0], grip[1], grip[2]);
            let hand = dress.shape.point("hand");
            let [x, y, z] = hand.context("there is no point hand")?;
            let fist = poses.first().filter(|_| fists.is_some());
            let hand = fist.map_or(Vec3::new(x, y, z), |(_, _, at)| *at);
            let piece = dress.shape.piece_with("hand");
            let mut sights = Vec::new();
            for (number, own) in shape.pieces.iter().enumerate() {
                if !shape.is_turned_by_sights(&own.name) {
                    continue;
                }
                let origin = std::array::from_fn(|i| grip[i] - own.at[i] as f32);
                let meshes = own.model.whole(edge, origin);
                let meshes = meshes.iter().enumerate();
                let name = |i| format!("{name_of_gun} {} {i}", own.name);
                let meshes = meshes.map(|(i, arrays)| add(name(i), arrays));
                sights.push((number, meshes.collect::<Result<_>>()?));
            }
            let (meshes, grip) = (mesh(false)?, Vec3::new(grip[0], grip[1], grip[2]));
            Ok(Held {
                gun: gun.clone(),
                meshes,
                swings,
                hinge: hinge * edge,
                sights,
                shape: Rc::new(shape),
                grip,
                edge,
                piece: piece.context("nothing has the hand")?,
                hand,
            })
        });
        let held = held.transpose()?;
        let hands = poses.into_iter();
        let hands = hands.map(|(pose, piece, at)| Hand::new(&dress, pose, piece, at, add));
        Ok(Self {
            hands: hands.collect::<Result<_>>()?,
            voxel: dress.voxel,
            feet: Vec3::new(feet[0], feet[1], feet[2]),
            parts,
            held,
            fists,
            is_hidden: Cell::new(false),
            shape: Rc::new(dress.shape),
        })
    }

    /// Another one that looks the same. `add` makes a node with the mesh of one of these.
    pub fn another(&self, add: &impl Fn(&Mesh3D) -> Result<Mesh3D>) -> Result<Self> {
        let all = |meshes: &[Mesh3D]| meshes.iter().map(add).collect::<Result<Vec<_>>>();
        let part = |part: &Part| {
            let mesh = add(&part.mesh)?;
            Ok(Part { mesh, ..*part })
        };
        let held = self.held.as_ref().map(|held| -> Result<Held> {
            Ok(Held {
                gun: held.gun.clone(),
                meshes: all(&held.meshes)?,
                swings: all(&held.swings)?,
                sights: (held.sights.iter())
                    .map(|(piece, meshes)| Ok((*piece, all(meshes)?)))
                    .collect::<Result<_>>()?,
                shape: held.shape.clone(),
                ..*held
            })
        });
        let hands = self.hands.iter().map(|hand| hand.another(&all));
        Ok(Self {
            shape: self.shape.clone(),
            parts: self.parts.iter().map(part).collect::<Result<_>>()?,
            hands: hands.collect::<Result<_>>()?,
            held: held.transpose()?,
            is_hidden: Cell::new(false),
            ..*self
        })
    }

    /// How the pieces are moved in a clip, after so many seconds. One that it does not
    /// have leaves it as it was made.
    pub fn moved(&self, clip: &str, seconds: f32) -> Vec<Placed> {
        let Ok(clip) = self.shape.clip(clip) else {
            return vec![Placed::AT_REST; self.shape.pieces.len()];
        };
        let pieces = self.shape.pieces.iter();
        let moved = pieces.map(|piece| clip.moved(&piece.name, seconds));
        moved
            .map(|moved| moved.unwrap_or(Placed::AT_REST))
            .collect()
    }

    /// With its pieces moved like this, standing there, and turned that way.
    pub fn stance(&self, moved: &[Placed], at: Vec3, facing: Rotation) -> Stance {
        Stance {
            placed: self.shape.placed(moved),
            at,
            facing,
            rolled: 0.0,
            aside: 0.0,
            sights: [0.0; 2],
            up: 0.0,
            back: Vec3::ZERO,
            grasped: Grasped::ALONE,
        }
    }

    /// Where a spot on one of its pieces is, in voxels of the whole, and how that is turned.
    pub fn put(&self, stance: &Stance, piece: usize, spot: Vec3) -> Placed {
        let own = stance.placed[piece];
        let by = (own.put(spot) - self.feet) * self.voxel;
        Placed {
            turn: own.turn.then(stance.facing),
            by: stance.facing.turn(by) + stance.at,
        }
    }

    /// How near the nearest of it is to an eye, in metres, without what is in its hands. Its lower arms may be nearer
    /// than the rest by [`ARMS`]. Each of its pieces counts as a box.
    pub fn nearest(&self, stance: &Stance, eye: Vec3) -> f32 {
        let of = |part: &Part| {
            let piece = &self.shape.pieces[part.piece];
            let own = stance.placed[part.piece];
            // The eye as that piece has it, in voxels.
            let eye = stance.facing.back().turn(eye - stance.at) * (1.0 / self.voxel) + self.feet;
            let eye = own.turn.back().turn(eye - own.by);
            let [low, size] = [piece.at, piece.model.size()].map(|v| v.map(|n| n as f32));
            let beside = |i: usize, at: f32| (low[i] - at).max(at - low[i] - size[i]).max(0.0);
            let beside = Vec3::new(beside(0, eye.x), beside(1, eye.y), beside(2, eye.z));
            let is_forearm = piece.name.starts_with("forearm");
            beside.length() * self.voxel + if is_forearm { ARMS } else { 0.0 }
        };
        let counts = |part: &&Part| {
            let name = &self.shape.pieces[part.piece].name;
            !HOLDS.contains(&name.as_str())
        };
        (self.parts.iter().filter(counts))
            .map(of)
            .fold(f32::INFINITY, f32::min)
    }

    /// Where the grip of its gun is, and how that is turned.
    pub fn gun(&self, stance: &Stance) -> Option<Placed> {
        let held = self.held.as_ref()?;
        let Placed { turn, by } = self.put(stance, held.piece, held.hand);
        if self.fists.is_some() {
            let turn = Rotation::about(2, stance.grasped.rolled).then(turn);
            let up = turn.turn(Vec3::new(0.0, 0.0, -stance.grasped.up));
            return Some(Placed { turn, by: by - up });
        }
        let turn = Rotation::about(0, stance.up)
            .then(in_hand(stance.rolled))
            .then(turn);
        let by = by + stance.back;
        Some(Placed { turn, by })
    }

    /// How large something on its gun is, in metres, that is so many of the gun's voxels.
    pub fn on_gun(v: Vec3) -> Vec3 {
        v * GUN
    }

    /// `lit` says how light it is at a place for a piece, or how warm that is, and `is_there` whether it still has something, by
    /// the name of the piece, of the gloves, or [`HELD`].
    pub fn show(
        &self,
        stance: &Stance,
        lit: &impl Fn(Vec3, &str) -> Color,
        is_there: &impl Fn(&str) -> bool,
    ) {
        self.is_hidden.set(false);
        for part in &self.parts {
            // Its mesh is around the feet.
            let world = self.put(stance, part.piece, self.feet);
            let name = &self.shape.pieces[part.piece].name;
            place(&part.mesh, &world, lit(world.put(part.middle), name));
            part.mesh.set_active(is_there(name));
        }
        for hand in &self.hands {
            let Placed { turn, by } = self.put(stance, hand.piece, hand.at);
            let turn = hand.rest.then(turn);
            hand.show(&Placed { turn, by }, lit(by, "hand"), is_there);
        }
        if let (Some(held), Some(at)) = (&self.held, self.gun(stance)) {
            let light = lit(at.by, HELD);
            for mesh in &held.meshes {
                place(mesh, &at, light);
                mesh.set_active(is_there(HELD));
            }
            // What is on the hinge turns around that, and not around the grip.
            let own = swung(stance.aside).turn;
            let aside = Placed {
                turn: own.then(at.turn),
                by: at.put(held.hinge - own.turn(held.hinge)),
            };
            for mesh in &held.swings {
                place(mesh, &aside, light);
                mesh.set_active(is_there(HELD));
            }
            if held.sights.is_empty() {
                return;
            }
            let mut moved = vec![Placed::AT_REST; held.shape.pieces.len()];
            held.shape.turn_sights(&mut moved, stance.sights);
            let placed = held.shape.placed(&moved);
            for (piece, meshes) in &held.sights {
                // As everything on a gun, around its grip.
                let own = placed[*piece];
                let own = Placed {
                    turn: own.turn.then(at.turn),
                    by: at.put((own.put(held.grip) - held.grip) * held.edge),
                };
                for mesh in meshes {
                    place(mesh, &own, light);
                    mesh.set_active(is_there(HELD));
                }
            }
        }
    }

    /// Take this gun out of its hand, if it has that, for the next one. A gun takes longer to make
    /// than all the rest.
    pub fn hand_over(&mut self, gun: Option<&Gun>) -> Option<Held> {
        self.held.take_if(|held| Some(&held.gun) == gun)
    }

    pub fn meshes(&self) -> impl Iterator<Item = &Mesh3D> {
        let guns = self.held.iter();
        let guns = guns.flat_map(|held| {
            let sights = held.sights.iter().flat_map(|(_, meshes)| meshes);
            held.meshes.iter().chain(&held.swings).chain(sights)
        });
        let hands = self.hands.iter().flat_map(Hand::meshes);
        let parts = self.parts.iter().map(|part| &part.mesh);
        parts.chain(guns).chain(hands)
    }

    pub fn hide(&self) {
        if !self.is_hidden.replace(true) {
            self.meshes().for_each(|mesh| mesh.set_active(false));
        }
    }
}

/// From the middle of the right and the left fist to its wrist, in voxels of the body.
fn fists(dress: &Dress) -> Result<[Vec3; 2]> {
    let shape = hand(&look(None)?, "fist")?;
    let point = |name: &str| {
        let at = shape.point(name).context("a fist has no such point")?;
        anyhow::Ok(Vec3::new(at[0], at[1], at[2]))
    };
    let way = (point("wrist")? - point("hold")?) * (GUN * 2.0 * dress.scale / dress.voxel);
    Ok([way, Vec3::new(-way.x, way.y, way.z)])
}

fn place(mesh: &Mesh3D, at: &Placed, tint: Color) {
    let [x, y, z] = at.turn.euler();
    mesh.set_position(vector(at.by));
    mesh.set_euler(x, y, z);
    mesh.set_tint(tint);
}
