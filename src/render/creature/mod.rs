//! Whoever else is in the raid, as the rules say they are.

mod bearing;
mod behind;
mod distant;
mod eyes;
mod flames;
mod injuries;
mod machine;
mod pose;
mod room;
mod splashes;

use std::cell::Cell;
use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::STEP;
use backup_sim::enemies::{Enemy, Mood};
use backup_sim::explosives::Explosive;
use backup_sim::health::Region;
use backup_sim::level::Level;
use backup_sim::protocol::Did;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh, Mesh3D};

use super::body::{Body, Dress, Front, Stance};
use super::friend::Shining;
use super::hands::arms::look;
use super::hands::flash::Flash;
use super::level::{Lights, to_color};
use super::shaders::WorldShader;
use super::view::vector;
use super::vision::{Sees, warmth};
use super::voxel::nothing;
use crate::content::looks::Colours;
use crate::content::models::Placed;
use crate::content::outfit::glows;
use crate::content::pack::Npc;
use crate::utils::rotation::Rotation;
use bearing::Bearing;
pub use behind::Behind;
pub use distant::Distant;
use eyes::Eyes;
pub use flames::{Flames, Place};
use machine::Machine;
use room::Room;
pub use splashes::Splashes;

/// The edge of a voxel of the fire at a muzzle, and the steps for which that is there.
pub(super) const FIRE: f32 = 0.022;
pub(super) const FLASHES: u16 = 4;
/// How light it always is on what glows a little.
pub(super) const GLOW: f32 = 0.9;

/// Nothing of somebody alive is shown nearer to the eye than this, in metres, but for its lower arms and what they hold:
/// one's own gun is as long, and would seem to be in them.
pub const CLEAR: f32 = 0.62;
/// Whoever is further away than this does not bend that far, in metres.
const BENDS: f32 = 3.0;
/// How often they are moved on, and how far at most, in metres.
const TRIES: usize = 6;
const FURTHEST: f32 = 1.4;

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
    room: Room,
    /// What fire comes out of: the piece that it is on, and where, in voxels of the whole. And
    /// where that was when it was last shown, in metres.
    nozzle: Option<(usize, Vec3)>,
    /// If they glow.
    eyes: Option<Eyes>,
    /// If it is one, and nobody.
    machine: Option<Machine>,
    /// The coils on its back and what is left of them, if it has any, and where sparks come out then.
    coils: Option<[String; 2]>,
    leak: Option<(usize, Vec3)>,
    /// If it shoots with something that is a part of its model.
    flash: Option<Flash>,
    nozzle_at: Cell<Option<Vec3>>,
    /// How it throws back red, green and blue.
    tint: [f32; 3],
    /// Parts that somebody took off it.
    bare: BTreeSet<String>,
    /// Its number, and how many had that before the one that it is.
    who: usize,
    before: u16,
    bearing: Bearing,
    /// Its last blow fell, or its last shot, so what it recovers from is that and not a hit.
    has_struck: bool,
    /// Whether that was with all of its body.
    has_rammed: bool,
    /// How near the nearest of it is to the eye, in metres, if it is seen and alive.
    near: Cell<Option<f32>>,
    /// The last thing that it did was to throw a grenade.
    has_thrown: bool,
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
        scale: npc.gun_size,
        // Many of them have the same meshes.
        names: [npc.model().into(), format!("gun of {}", npc.id)],
        skin: Colours::new(),
        gloves: gloves.transpose()?,
        gun: npc.gun()?,
        magazine: npc.magazine()?,
    })
}

impl Creature {
    /// `who` is its number among the enemies. It takes much less time if there is somebody `like` it, who is
    /// the same npc.
    pub fn new(
        who: usize,
        npc: &Npc,
        like: Option<&Self>,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let on = |key: &str, who: usize| format!("{key} on enemy {who}");
        // If there is a mesh with this key already, that is taken, and not this one.
        let node = |key: &str, mesh: Mesh| {
            let mesh = Mesh3D::new(manager, &on(key, who), key, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            mesh
        };
        let body = match like {
            Some(like) => {
                let end = on("", like.who);
                like.body.another(&|mesh| {
                    let name = mesh.get_name();
                    let key = name.strip_suffix(&end).context("a mesh without a key")?;
                    Ok(node(key, nothing()?))
                })?
            }
            None => Body::new(dress(npc)?, None, &|key, arrays| {
                Ok(node(&key, arrays.upload()?))
            })?,
        };
        let name = format!("enemy {who}");
        let flash = || Flash::new(&name, FIRE, camera, shader, manager);
        let front = match like {
            Some(like) => like.muzzle.as_ref().map(|muzzle| muzzle.front.clone()),
            None => {
                let front = npc.fires()?.map(|carried| Front::of(&carried));
                front.transpose()?.map(|front| Front {
                    muzzle: front.muzzle * npc.gun_size,
                    ..front
                })
            }
        };
        let muzzle = front.map(|front| -> Result<Muzzle> {
            Ok(Muzzle {
                front,
                flash: flash()?,
            })
        });
        let muzzle = muzzle.transpose()?;
        let nozzle = body.shape.point("nozzle");
        let nozzle = nozzle.zip(body.shape.piece_with("nozzle"));
        let is_own = nozzle.is_some() && npc.shoots() && muzzle.is_none();
        let eyes = Eyes::new(&name, &body.shape, camera, shader, manager)?;
        let machine = npc
            .is_machine()
            .then(|| Machine::new(&name, &body.shape, camera, shader, manager));
        let covers = npc.covers()?.into_iter();
        let leak = body.shape.point("leak");
        let leak = leak.zip(body.shape.piece_with("leak"));
        Ok(Self {
            nozzle: nozzle.map(|([x, y, z], piece)| (piece, Vec3::new(x, y, z))),
            nozzle_at: Cell::new(None),
            eyes,
            coils: npc.coils().map(|parts| parts.map(String::from)),
            leak: leak.map(|([x, y, z], piece)| (piece, Vec3::new(x, y, z))),
            machine: machine.transpose()?,
            flash: is_own.then(flash).transpose()?,
            covers: covers.map(|(region, part)| (region, part.into())).collect(),
            body,
            muzzle,
            room: Room::default(),
            tint: npc.tint,
            bare: BTreeSet::new(),
            who,
            before: 0,
            bearing: Bearing::new(who, 0),
            has_struck: false,
            has_rammed: false,
            near: Cell::new(None),
            has_thrown: false,
            shots: 0,
        })
    }

    pub fn follow(&mut self, did: Did) {
        match did {
            Did::Swung | Did::Rammed | Did::Sprayed => {
                self.has_struck = true;
                self.has_rammed = did == Did::Rammed;
            }
            Did::Fired | Did::Launched => {
                self.has_struck = true;
                self.shots += 1;
            }
            Did::WoundUp | Did::Braced | Did::Reared | Did::Leaked | Did::Levelled => {
                self.has_struck = false
            }
            Did::Noticed
            | Did::Stepped { .. }
            | Did::Charged
            | Did::Crashed
            | Did::Died
            | Did::Signalled
            | Did::Pinned
            | Did::Threw
            | Did::Scared
            | Did::Knelt
            | Did::Fumbled
            | Did::Called
            | Did::Quaked
            | Did::Stamped => {}
        }
        if !matches!(did, Did::Stepped { .. }) {
            self.has_thrown = did == Did::Threw;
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
            self.bearing = Bearing::new(self.who, before);
            self.bare.clear();
            self.room.forget();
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

    /// The grenade in its hand while it is about to throw that, and where it is.
    pub fn about_to_throw(&self, now: &Enemy) -> Option<(Explosive, Placed)> {
        let throws = now.kind().wits.throws?;
        if now.mood != Mood::Throwing {
            return None;
        }
        let shape = &self.body.shape;
        let (at, piece) = (shape.point("support")?, shape.piece_with("support")?);
        let stance = self.stance(now, now, 0.0, 0.0);
        let hand = self
            .body
            .put(&stance, piece, Vec3::new(at[0], at[1], at[2]));
        Some((Explosive::Grenade(throws.grenade.kind), hand))
    }

    /// Draw nothing of it, until it is shown again as it was.
    pub fn leave(&self) {
        self.near.set(None);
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
        if let Some(machine) = &self.machine {
            machine.glow(None);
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
        let shape = &self.body.shape;
        let own = self.bearing.time(time);
        let throws = pose::throws(now, self.has_thrown, part);
        let (clip, seconds) =
            throws.unwrap_or_else(|| pose::of(shape, now, self.has_struck, part, own));
        let clip = match clip {
            "swing" if self.has_rammed && shape.clip(pose::RAMMED).is_ok() => pose::RAMMED,
            _ => clip,
        };
        // That it has them was checked when it was loaded.
        let mut moved = self.body.moved(clip, seconds);
        if self.machine.is_some() {
            machine::show(shape, now, &mut moved);
        } else {
            self.bearing.show(shape, now, time, &mut moved);
            injuries::show(shape, now, &mut moved);
        }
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

    /// Where its lamp is, if it has one that is on, also if nobody sees the rest of it.
    pub fn shining(&self, [before, now]: [&Enemy; 2], [part, time]: [f32; 2]) -> Option<Shining> {
        let (piece, at) = self
            .machine
            .as_ref()?
            .lamp
            .filter(|_| machine::is_lit(now))?;
        let stance = self.stance(before, now, part, time);
        Some(machine::shining(self.body.put(&stance, piece, at)))
    }

    /// Where smoke comes out of what is left of it.
    pub fn smokes(&self, now: &Enemy) -> Option<Vec3> {
        let (piece, at) = self.machine.as_ref()?.smoke?;
        let smokes = Machine::smokes(now);
        smokes.then(|| {
            self.body
                .put(&self.stance(now, now, 0.0, 0.0), piece, at)
                .by
        })
    }

    /// Where sparks come out of its coils, if those are broken.
    pub fn leaks(&self, now: &Enemy) -> Option<Vec3> {
        let (piece, at) = self.leak.filter(|_| now.leaks())?;
        let stance = self.stance(now, now, 0.0, 0.0);
        Some(self.body.put(&stance, piece, at).by)
    }

    /// Show it `part` of the way from one step to the next. `time` is in seconds.
    pub fn show(
        &self,
        before: &Enemy,
        now: &Enemy,
        part: f32,
        time: f32,
        eye: Vec3,
        (level, lights, sees): (&Level, &Lights, Sees),
    ) {
        let mut stance = self.stance(before, now, part, time);
        let muzzle = self.muzzle.as_ref().filter(|_| !now.is_dead());
        if let Some((muzzle, held)) = muzzle.zip(self.body.gun(&stance)) {
            let chest = before.middle().lerp(now.middle(), part);
            let gun = (&held, muzzle.front.muzzle);
            stance = self.room.keep(stance, level, gun, chest, time);
        }
        if now.is_dead() {
            // Whoever lies there is in nobody's way any more, however near they were a moment ago.
            self.near.set(None);
        } else {
            stance = self.clear_of(stance, eye);
        }
        let holds = |region: Region| now.health.armour[region as usize].holds > 0;
        let is_there = |name: &str| {
            if let Some([coils, torn]) = &self.coils
                && (name == torn && !now.leaks() || name == coils && now.leaks())
            {
                return false;
            }
            let covers = self.covers.iter().find(|(_, part)| part == name);
            covers.is_none_or(|(region, _)| holds(*region))
                && !self.bare.contains(name)
                && (self.machine.is_none() || machine::has(name, now))
        };
        let dead = now.is_dead().then(|| f32::from(now.since) * STEP);
        let lit = |at, piece: &str| {
            let least = if glows(piece) { GLOW } else { 0.0 };
            let lit = self.lit(at, eye, lights, least);
            match sees {
                Sees::Heat => warmth(piece, dead, lit),
                Sees::Eye | Sees::Night { .. } => lit,
            }
        };
        self.body.show(&stance, &lit, &is_there);
        if let Some(machine) = &self.machine {
            let lamp = machine.lamp.filter(|_| machine::is_lit(now));
            machine.glow(lamp.map(|(piece, at)| self.body.put(&stance, piece, at)));
        }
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

    /// How near the nearest of it was to the eye when it was shown last, in metres.
    pub fn near(&self) -> Option<f32> {
        self.near.get()
    }

    /// The same a bit further away, if one would see into it otherwise. The large ones bend over whoever is
    /// before them, and the rules only know how far away their feet are.
    fn clear_of(&self, mut stance: Stance, eye: Vec3) -> Stance {
        let mut near = f32::INFINITY;
        let away = stance.at() - eye;
        let away = Vec3::new(away.x, 0.0, away.z);
        if away.length() > BENDS {
            self.near.set(None);
            return stance;
        }
        // Whoever stands right in it looks at where it comes from.
        let way = match away.length() < 0.05 {
            true => stance.ahead() * -1.0,
            false => away.normalized(),
        };
        let mut moved = 0.0;
        for _ in 0..TRIES {
            near = self.body.nearest(&stance, eye);
            if near >= CLEAR || moved >= FURTHEST {
                break;
            }
            let by = (CLEAR - near).max(0.02);
            moved += by;
            stance = stance.moved_by(way * by);
        }
        self.near.set(Some(near));
        stance
    }

    /// How light it is there, for something that is seen from `eye`: `least` if it glows.
    fn lit(&self, at: Vec3, eye: Vec3, lights: &Lights, least: f32) -> Color {
        let light = lights.at(at, (eye - at).normalized());
        let [r, g, b] = std::array::from_fn(|i| to_color((light[i] * self.tint[i]).max(least)));
        Color::rgb(r, g, b)
    }
}
