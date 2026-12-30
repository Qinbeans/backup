//! What has been thrown and has not gone off yet, as it flies, bounces, rolls and lies there.

use anyhow::Result;
use backup_sim::explosives::{Explosive, Live, MOST_LIVE};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::level::{Lights, to_color};
use super::shaders::WorldShader;
use super::view::vector;
use crate::content::models::{Placed, Shape};
use crate::content::placeholders;
use crate::render::hands::VOXEL;
use crate::utils::rotation::Rotation;

/// How many of a kind are seen at once. There are seldom more than two.
const MOST: usize = 5;
/// It is a little larger than life, or nobody would see it across a hall.
const LARGER: f32 = 1.35;
/// Where it is held, from the palm, in metres: at the fingers, as inside the fist nobody would see it.
const IN_HAND: Vec3 = Vec3::new(0.0, -0.075, 0.0);
/// How far around it is, for how much it turns while it rolls, and how often it turns over in the air
/// for each metre.
const AROUND: f32 = 0.2;
const TUMBLES: f32 = 200.0;
/// Something so small would be lost in the dark otherwise.
const LEAST: f32 = 0.16;

struct Kind {
    what: Explosive,
    /// Each of them may take several meshes.
    nodes: Vec<Vec<Mesh3D>>,
}

pub struct Thrown {
    kinds: Vec<Kind>,
}

/// The folder of what is seen of it.
fn folder(kind: &str) -> Option<String> {
    let model = placeholders::looks(kind).model?;
    Some(format!("{model}/live"))
}

impl Thrown {
    /// All of them are made here, so that nothing has to be loaded while one flies.
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let grenades = (0..).zip(placeholders::grenades());
        let grenades = grenades.filter_map(|(number, kind)| {
            let folder = folder(kind)?;
            Some((Explosive::Grenade(number), folder))
        });
        let rounds = placeholders::bursting()?.into_iter();
        let rounds =
            rounds.map(|(number, ammo)| (Explosive::Round(number), format!("{ammo}/live")));
        let mut kinds = Vec::new();
        for (what, folder) in grenades.chain(rounds) {
            let model = Shape::load(&folder)?.whole();
            let middle = model.size().map(|n| n as f32 / 2.0);
            let arrays = model.whole(VOXEL * LARGER, middle);
            let node = |number: usize| {
                let parts = arrays.iter().enumerate().map(|(part, arrays)| {
                    let (key, own) = (
                        format!("{folder} {part}"),
                        format!("{folder} {part} thrown {number}"),
                    );
                    let mesh = arrays.upload()?;
                    let mesh = Mesh3D::new(manager, &own, &key, mesh, vector(Vec3::ZERO));
                    mesh.set_shader(&shader.shader);
                    mesh.set_active(false);
                    camera.add(&mesh);
                    anyhow::Ok(mesh)
                });
                parts.collect::<Result<Vec<_>>>()
            };
            let nodes = (0..MOST).map(node).collect::<Result<_>>()?;
            kinds.push(Kind { what, nodes });
        }
        Ok(Self { kinds })
    }

    /// Show them `part` of the way from one step to the next. `held` is what somebody has in their hand
    /// with its pin out, and where.
    pub fn show(
        &self,
        [before, now]: [&[Option<Live>; MOST_LIVE]; 2],
        held: impl Iterator<Item = (Explosive, Placed)>,
        part: f32,
        lights: &Lights,
    ) {
        let mut used = vec![0; self.kinds.len()];
        let mut put = |what: Explosive, at: Vec3, turn: Rotation| {
            let own = self.kinds.iter().position(|kind| kind.what == what);
            let Some(own) = own else { return };
            let Some(node) = self.kinds[own].nodes.get(used[own]) else {
                return;
            };
            used[own] += 1;
            let light = lights.at(at, Vec3::new(0.0, 1.0, 0.0));
            let [r, g, b] = light.map(|channel| to_color(channel.max(LEAST)));
            let [x, y, z] = turn.euler();
            for mesh in node {
                mesh.set_position(vector(at));
                mesh.set_euler(x, y, z);
                mesh.set_tint(Color::rgb(r, g, b));
                mesh.set_active(true);
            }
        };
        for (before, one) in before.iter().zip(now) {
            let Some(one) = one else { continue };
            let from = before.as_ref().filter(|before| before.is_same(one));
            let at = from.map_or(one.at, |from| from.at.lerp(one.at, part));
            put(one.what, at, turned(one));
        }
        for (what, hand) in held {
            put(what, hand.put(IN_HAND), hand.turn);
        }
        for (kind, used) in self.kinds.iter().zip(used) {
            let rest = kind.nodes.iter().skip(used).flatten();
            rest.for_each(|mesh| mesh.set_active(false));
        }
    }
}

/// How it is turned: over and over in the air, and like a wheel once it rolls. What a launcher has fired
/// flies nose ahead.
fn turned(one: &Live) -> Rotation {
    if matches!(one.what, Explosive::Round(_)) && !one.is_dud() {
        let Vec3 { x, y, z } = one.velocity;
        let up = y.atan2(x.hypot(z)).to_degrees();
        return Rotation::about(0, up).then(Rotation::about(1, -x.atan2(-z).to_degrees()));
    }
    let flat = Vec3::new(one.velocity.x, 0.0, one.velocity.z);
    let yaw = flat.x.atan2(-flat.z).to_degrees();
    let rolls = one.rests || one.velocity.y.abs() < 0.6;
    let along = one.at.x + one.at.z;
    if rolls {
        // On its side, and it turns as far as it goes.
        let around = along * 360.0 / (AROUND * std::f32::consts::PI);
        return Rotation::about(1, around)
            .then(Rotation::about(2, 90.0))
            .then(Rotation::about(1, -yaw));
    }
    Rotation::about(0, -(one.flown * TUMBLES) % 360.0).then(Rotation::about(1, -yaw))
}
