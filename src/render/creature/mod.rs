//! Whoever else is in the raid, as the rules say they are.

mod behind;
mod distant;
mod eyes;
mod flames;
mod injuries;
mod pose;
mod splashes;

use std::cell::Cell;
use std::collections::BTreeSet;

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::enemies::Enemy;
use backup_sim::health::Region;
use backup_sim::level::Level;
use backup_sim::protocol::Did;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::body::{Body, Dress, Front, Stance};
use super::hands::arms::look;
use super::hands::flash::Flash;
use super::level::{Lights, to_color};
use super::shaders::WorldShader;
use super::view::vector;
use super::vision::{Sees, warmth};
use crate::content::looks::Colours;
use crate::content::models::Placed;
use crate::content::outfit::glows;
use crate::content::pack::Npc;
use crate::utils::rotation::Rotation;
pub use behind::Behind;
pub use distant::Distant;
use eyes::Eyes;
pub use flames::Flames;
pub use splashes::Splashes;

/// The edge of a voxel of the fire at a muzzle, and the steps for which that is there.
pub(super) const FIRE: f32 = 0.022;
pub(super) const FLASHES: u16 = 4;
/// How light it always is on what glows a little.
pub(super) const GLOW: f32 = 0.9;

/// The fire of the gun in its hand.
struct Muzzle {
    front: Front,
    flash: Flash,
}

pub struct Creature {
    body: Body,
    /// The pieces that are armour, and for what.
    covers: Vec<(Region, String)>,
    muzzle: Option<Muzzle>,
    /// What fire comes out of: the piece that it is on, and where, in voxels of the whole. And
    /// where that was when it was last shown, in metres.
    nozzle: Option<(usize, Vec3)>,
    /// If they glow.
    eyes: Option<Eyes>,
    /// If it shoots with something that is a part of its model.
    flash: Option<Flash>,
    nozzle_at: Cell<Option<Vec3>>,
    /// How it throws back red, green and blue.
    tint: [f32; 3],
    /// Parts that somebody took off it.
    bare: BTreeSet<String>,
    /// How many had its number before the one that it is.
    before: u16,
    /// Its last blow fell, or its last shot, so what it recovers from is that and not a hit.
    has_struck: bool,
    /// So that no two shots look the same.
    shots: u32,
}

/// The body of an npc.
fn dress(npc: &Npc) -> Result<Dress> {
    let mut shape = npc.shape()?;
    pose::check(&shape, npc)?;
    shape.keep(|piece| npc.shows(piece));
    let gloves = npc
        .gloves()?
        .map(|(part, folder)| -> Result<_> { Ok((part.to_owned(), look(Some(&folder))?)) });
    Ok(Dress {
        shape,
        voxel: npc.voxel,
        scale: 1.0,
        // Many of them have the same meshes.
        names: [npc.model().into(), format!("gun of {}", npc.id)],
        skin: Colours::new(),
        gloves: gloves.transpose()?,
        gun: npc.gun()?,
    })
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
        let add = |key: String, arrays: &super::voxel::MeshArrays| -> Result<Mesh3D> {
            let name = format!("{key} on enemy {who}");
            let mesh = arrays.upload()?;
            let mesh = Mesh3D::new(manager, &name, &key, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(mesh)
        };
        let body = Body::new(dress(npc)?, None, &add)?;
        let name = format!("enemy {who}");
        let flash = || Flash::new(&name, FIRE, camera, shader, manager);
        let muzzle = npc.gun()?.map(|carried| -> Result<Muzzle> {
            Ok(Muzzle {
                front: Front::of(&carried)?,
                flash: flash()?,
            })
        });
        let muzzle = muzzle.transpose()?;
        let nozzle = body.shape.point("nozzle");
        let nozzle = nozzle.zip(body.shape.piece_with("nozzle"));
        let is_own = nozzle.is_some() && npc.shoots() && muzzle.is_none();
        let eyes = Eyes::new(&name, &body.shape, camera, shader, manager)?;
        let covers = npc.covers()?.into_iter();
        Ok(Self {
            nozzle: nozzle.map(|([x, y, z], piece)| (piece, Vec3::new(x, y, z))),
            nozzle_at: Cell::new(None),
            eyes,
            flash: is_own.then(flash).transpose()?,
            covers: covers.map(|(region, part)| (region, part.into())).collect(),
            body,
            muzzle,
            tint: npc.tint,
            bare: BTreeSet::new(),
            before: 0,
            has_struck: false,
            shots: 0,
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

    /// It is the one who came after so many others. Nothing has been taken off a new one.
    pub fn is_now(&mut self, before: u16) {
        if self.before != before {
            self.before = before;
            self.bare.clear();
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
        if let Some(muzzle) = &self.muzzle {
            muzzle.flash.hide();
        }
        if let Some(eyes) = &self.eyes {
            eyes.hide();
        }
        self.body.hide();
    }

    /// How it stands `part` of the way from one step to the next. `time` is in seconds.
    fn stance(&self, before: &Enemy, now: &Enemy, part: f32, time: f32) -> Stance {
        let at = before.feet().lerp(now.feet(), part);
        let turned = now.facing.0.wrapping_sub(before.facing.0) as i16;
        let facing = f32::from(before.facing.0) + f32::from(turned) * part;
        // The rules count to the right, and turning around y goes to the left.
        let facing = Rotation::about(1, -facing * 360.0 / 65536.0);
        let (clip, seconds) = pose::of(now, self.has_struck, part, time);
        // That it has them was checked when it was loaded.
        let mut moved = self.body.moved(clip, seconds);
        injuries::show(&self.body.shape, now, &mut moved);
        self.body.stance(&moved, at, facing)
    }

    /// Show the eyes, if they glow, also where the fog hides the rest of it. `field` is how much one
    /// sees from the top to the bottom, in degrees.
    pub fn glow(
        &self,
        [before, now]: [&Enemy; 2],
        [part, time]: [f32; 2],
        level: &Level,
        eye: Vec3,
        (field, sees): (f32, Sees),
    ) {
        let Some(eyes) = &self.eyes else { return };
        // They are bright, but not warm.
        if now.is_dead() || sees == Sees::Heat {
            return eyes.hide();
        }
        let stance = self.stance(before, now, part, time);
        let placed = eyes
            .spots
            .map(|(piece, at)| self.body.put(&stance, piece, at));
        eyes.show(placed, level, eye, field);
    }

    /// Show it `part` of the way from one step to the next. `time` is in seconds.
    pub fn show(
        &self,
        before: &Enemy,
        now: &Enemy,
        part: f32,
        time: f32,
        eye: Vec3,
        (lights, sees): (&Lights, Sees),
    ) {
        let stance = self.stance(before, now, part, time);
        let holds = |region: Region| now.health.armour[region as usize].holds > 0;
        let is_there = |name: &str| {
            let covers = self.covers.iter().find(|(_, part)| part == name);
            covers.is_none_or(|(region, _)| holds(*region)) && !self.bare.contains(name)
        };
        let dead = now.is_dead().then(|| f32::from(now.since) * STEP);
        let lit = |at, piece: &str| match sees {
            Sees::Heat => warmth(piece, dead),
            Sees::Eye | Sees::Night { .. } => {
                let least = if glows(piece) { GLOW } else { 0.0 };
                self.lit(at, eye, lights, least)
            }
        };
        self.body.show(&stance, &lit, &is_there);
        let nozzle = self.nozzle;
        let nozzle = nozzle.map(|(piece, nozzle)| self.body.put(&stance, piece, nozzle));
        self.nozzle_at.set(nozzle.map(|nozzle| nozzle.by));
        let fires = !now.is_dead() && now.since_shot < FLASHES;
        if let (Some(flash), Some(Placed { turn, by })) = (&self.flash, nozzle) {
            flash.show(fires.then_some(self.shots), by, turn);
        }
        if let (Some(muzzle), Some(Placed { turn, by })) = (&self.muzzle, self.body.gun(&stance)) {
            let fires = fires && muzzle.front.flashes;
            let at = by + turn.turn(muzzle.front.muzzle);
            muzzle.flash.show(fires.then_some(self.shots), at, turn);
        }
    }

    /// How light it is there, for something that is seen from `eye`: `least` if it glows.
    fn lit(&self, at: Vec3, eye: Vec3, lights: &Lights, least: f32) -> Color {
        let light = lights.at(at, (eye - at).normalized());
        let [r, g, b] = std::array::from_fn(|i| to_color((light[i] * self.tint[i]).max(least)));
        Color::rgb(r, g, b)
    }
}
