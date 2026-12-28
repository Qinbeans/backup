//! Whoever else is in the raid, as the rules say they are.

mod behind;
mod distant;
mod flames;
mod hands;
mod injuries;
mod pose;
mod splashes;

use std::cell::Cell;
use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::enemies::Enemy;
use backup_sim::health::Limb;
use backup_sim::protocol::Did;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::hands::flash::Flash;
use super::level::{Lights, to_color};
use super::shaders::WorldShader;
use super::view::vector;
use crate::content::models::{Placed, Shape};
use crate::content::pack::{HELD, Npc, Weapon};
use crate::utils::rotation::Rotation;
pub use behind::Behind;
pub use distant::Distant;
pub use flames::Flames;
use hands::Hand;
pub use splashes::Splashes;

/// The edge of a voxel of a gun in somebody's hand, in metres. A little larger than life, or
/// one would hardly see it at 240 lines.
const GUN: f32 = 0.003;
/// The same for the fire at its muzzle, and the steps for which that is there.
const FIRE: f32 = 0.022;
const FLASHES: u16 = 4;

struct Part {
    mesh: Mesh3D,
    piece: usize,
    /// Its middle, in metres from between the feet.
    middle: Vec3,
    /// If it is armour, for which limb.
    covers: Option<Limb>,
}

/// A gun in a hand.
struct Held {
    meshes: Vec<Mesh3D>,
    /// The piece of the model that has the hand, and where that is, in voxels of the whole.
    piece: usize,
    hand: Vec3,
    /// In metres from the grip.
    muzzle: Vec3,
    flash: Flash,
    flashes: bool,
}

pub struct Creature {
    shape: Shape,
    /// The edge of a voxel, in metres.
    voxel: f32,
    /// Between them, in voxels of the whole.
    feet: Vec3,
    parts: Vec<Part>,
    held: Option<Held>,
    /// What fire comes out of: the piece that it is on, and where, in voxels of the whole. And
    /// where that was when it was last shown, in metres.
    nozzle: Option<(usize, Vec3)>,
    /// If it shoots with something that is a part of its model.
    flash: Option<Flash>,
    nozzle_at: Cell<Option<Vec3>>,
    hands: Vec<Hand>,
    /// How it throws back red, green and blue.
    tint: [f32; 3],
    /// Parts that somebody took off it.
    bare: BTreeSet<String>,
    /// Its last blow fell, or its last shot, so what it recovers from is that and not a hit.
    has_struck: bool,
    /// So that no two shots look the same.
    shots: u32,
}

impl Creature {
    /// `who` is its number among the enemies.
    pub fn new(
        who: usize,
        npc: &Npc,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let shape = npc.shape()?;
        pose::check(&shape, npc)?;
        let feet = shape.point("feet").context("the model has no feet")?;
        let covers = npc.covers()?;
        // Many of them have the same meshes.
        let add = |key: String, arrays: &super::voxel::MeshArrays| -> Result<Mesh3D> {
            let name = format!("{key} on enemy {who}");
            let mesh = arrays.upload()?;
            let mesh = Mesh3D::new(manager, &name, &key, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(mesh)
        };
        let hands = Hand::all(&shape)?;
        let replaced = |number| hands.iter().any(|(_, piece, _)| *piece == number);
        let mut parts = Vec::new();
        for (number, piece) in shape.pieces.iter().enumerate() {
            if !npc.shows(&piece.name) || replaced(number) {
                continue;
            }
            let size = piece.model.size();
            let origin = std::array::from_fn(|i| feet[i] - piece.at[i] as f32);
            let half = |i: usize| (size[i] as f32 / 2.0 - origin[i]) * npc.voxel;
            let covers = covers.iter().find(|(_, part)| *part == piece.name);
            for (i, arrays) in piece.model.whole(npc.voxel, origin).iter().enumerate() {
                parts.push(Part {
                    mesh: add(format!("{} {} {i}", npc.model(), piece.name), arrays)?,
                    piece: number,
                    middle: Vec3::new(half(0), half(1), half(2)),
                    covers: covers.map(|(limb, _)| *limb),
                });
            }
        }
        let held = npc.gun()?.map(|carried| -> Result<Held> {
            let gun = Shape::of_gun(&carried)?;
            let changes = Weapon::load(carried.folder)?.changes(&carried.items()?);
            let point = |shape: &Shape, name: &str| {
                let at = shape.point(name);
                at.with_context(|| format!("there is no point {name}"))
            };
            let (grip, muzzle) = (point(&gun, "grip")?, point(&gun, "muzzle")?);
            let model = gun.whole();
            let meshes = model.whole(GUN, grip);
            let meshes = meshes.iter().enumerate();
            let meshes = meshes.map(|(i, arrays)| add(format!("gun of {} {i}", npc.id), arrays));
            let hand = point(&shape, "hand")?;
            Ok(Held {
                meshes: meshes.collect::<Result<_>>()?,
                piece: shape.piece_with("hand").context("nothing has the hand")?,
                hand: Vec3::new(hand[0], hand[1], hand[2]),
                muzzle: Vec3::new(muzzle[0], muzzle[1], muzzle[2])
                    - Vec3::new(grip[0], grip[1], grip[2]),
                flash: Flash::new(&format!("enemy {who}"), FIRE, camera, shader, manager)?,
                flashes: changes.flash > 0.0,
            })
        });
        let hands = hands.into_iter();
        let hands = hands.map(|(pose, piece, at)| Hand::new(npc, pose, piece, at, &add));
        let hands = hands.collect::<Result<_>>()?;
        let nozzle = shape.point("nozzle").zip(shape.piece_with("nozzle"));
        let is_own = nozzle.is_some() && npc.shoots() && npc.gun()?.is_none();
        let name = format!("enemy {who}");
        let flash = is_own.then(|| Flash::new(&name, FIRE, camera, shader, manager));
        Ok(Self {
            nozzle: nozzle.map(|([x, y, z], piece)| (piece, Vec3::new(x, y, z))),
            nozzle_at: Cell::new(None),
            flash: flash.transpose()?,
            hands,
            voxel: npc.voxel,
            feet: Vec3::new(feet[0], feet[1], feet[2]),
            parts,
            held: held.transpose()?,
            tint: npc.tint,
            bare: BTreeSet::new(),
            has_struck: false,
            shots: 0,
            shape,
        })
    }

    pub fn follow(&mut self, did: Did) {
        match did {
            Did::Swung | Did::Sprayed => self.has_struck = true,
            Did::Fired => {
                self.has_struck = true;
                self.shots += 1;
            }
            Did::WoundUp | Did::Braced => self.has_struck = false,
            Did::Noticed | Did::Stepped { .. } | Did::Charged | Did::Crashed | Did::Died => {}
        }
    }

    /// Whether it still has a part of its model, which somebody may have taken off it.
    pub fn has(&mut self, part: &str, still: bool) {
        if still {
            self.bare.remove(part);
        } else {
            self.bare.insert(part.to_owned());
        }
    }

    /// Nobody has its number.
    pub fn hide(&mut self) {
        self.bare.clear();
        self.leave();
    }

    /// Where its fire comes out, if it is seen and has any.
    pub fn nozzle(&self) -> Option<Vec3> {
        self.nozzle_at.get()
    }

    /// Draw nothing of it, until it is shown again as it was.
    pub fn leave(&self) {
        self.nozzle_at.set(None);
        if let Some(flash) = &self.flash {
            flash.hide();
        }
        let held = self.held.iter();
        let held = held.inspect(|held| held.flash.hide());
        let guns = held.flat_map(|held| &held.meshes);
        let hands = self.hands.iter().flat_map(Hand::meshes);
        let parts = self.parts.iter().map(|part| &part.mesh);
        for mesh in parts.chain(guns).chain(hands) {
            mesh.set_active(false);
        }
    }

    /// Show it `part` of the way from one step to the next. `time` is in seconds.
    pub fn show(
        &self,
        before: &Enemy,
        now: &Enemy,
        part: f32,
        time: f32,
        eye: Vec3,
        lights: &Lights,
    ) {
        let at = before.feet().lerp(now.feet(), part);
        let turned = now.facing.0.wrapping_sub(before.facing.0) as i16;
        let facing = f32::from(before.facing.0) + f32::from(turned) * part;
        // The rules count to the right, and turning around y goes to the left.
        let facing = Rotation::about(1, -facing * 360.0 / 65536.0);
        let (clip, seconds) = pose::of(now, self.has_struck, part, time);
        let mut moved: Vec<Placed> = match self.shape.clip(clip) {
            Ok(clip) => {
                let pieces = self.shape.pieces.iter();
                let moved = pieces.map(|piece| clip.moved(&piece.name, seconds));
                moved
                    .map(|moved| moved.unwrap_or(Placed::AT_REST))
                    .collect()
            }
            // Checked when it was loaded.
            Err(_) => vec![Placed::AT_REST; self.shape.pieces.len()],
        };
        injuries::show(&self.shape, &now.injuries, &mut moved);
        let placed = self.shape.placed(&moved);
        for part in &self.parts {
            let own = placed[part.piece];
            let world = Placed {
                turn: own.turn.then(facing),
                by: facing.turn((own.put(self.feet) - self.feet) * self.voxel) + at,
            };
            let [x, y, z] = world.turn.euler();
            part.mesh.set_position(vector(world.by));
            part.mesh.set_euler(x, y, z);
            let middle = world.put(part.middle);
            part.mesh.set_tint(self.lit(middle, eye, lights));
            let holds = |limb| now.health.armour(limb).holds > 0;
            let name = &self.shape.pieces[part.piece].name;
            let is_there = part.covers.is_none_or(holds) && !self.bare.contains(name);
            part.mesh.set_active(is_there);
        }
        self.nozzle_at.set(self.nozzle.map(|(piece, nozzle)| {
            facing.turn((placed[piece].put(nozzle) - self.feet) * self.voxel) + at
        }));
        if let (Some(flash), Some((piece, _)), Some(at)) =
            (&self.flash, self.nozzle, self.nozzle_at.get())
        {
            let fires = !now.is_dead() && now.since_shot < FLASHES;
            let turn = placed[piece].turn.then(facing);
            flash.show(fires.then_some(self.shots), at, turn);
        }
        for hand in &self.hands {
            let own = placed[hand.piece];
            let by = facing.turn((own.put(hand.at) - self.feet) * self.voxel) + at;
            let turn = hand.rest.then(own.turn).then(facing);
            let light = self.lit(by, eye, lights);
            hand.show(&Placed { turn, by }, light, &self.bare);
        }
        let Some(held) = &self.held else { return };
        let own = placed[held.piece];
        let by = facing.turn((own.put(held.hand) - self.feet) * self.voxel) + at;
        // At rest the arm hangs, and what is in the hand points down.
        let turn = Rotation::about(0, -90.0).then(own.turn).then(facing);
        let [x, y, z] = turn.euler();
        let light = self.lit(by, eye, lights);
        for mesh in &held.meshes {
            mesh.set_position(vector(by));
            mesh.set_euler(x, y, z);
            mesh.set_tint(light);
            mesh.set_active(!self.bare.contains(HELD));
        }
        let fires = held.flashes && !now.is_dead() && now.since_shot < FLASHES;
        let muzzle = by + turn.turn(held.muzzle * GUN);
        held.flash.show(fires.then_some(self.shots), muzzle, turn);
    }

    /// How light it is there, for something that is seen from `eye`.
    fn lit(&self, at: Vec3, eye: Vec3, lights: &Lights) -> Color {
        let light = lights.at(at, (eye - at).normalized());
        let [r, g, b] = std::array::from_fn(|i| to_color(light[i] * self.tint[i]));
        Color::rgb(r, g, b)
    }
}
