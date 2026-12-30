//! What gives away somebody who shoots from far off: their scope glints while they aim. The shots
//! themselves are not seen.

use anyhow::Result;
use backup_sim::enemies::{Enemy, Mood, Role, Stalks};
use backup_sim::level::clouds::HIDES;
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};

/// Whoever shoots further than this has a scope, in metres.
const FAR: f32 = 40.0;
/// As many glints are seen at once.
const MOST: usize = 8;
/// How large a glint is at least, in metres, and as a part of the height of the picture.
const LARGE: f32 = 0.16;
const SEEN: f32 = 0.05;
/// It is drawn no further off than this, in metres, and as large as it is seen, or the fog would hide
/// the only warning there is.
const FURTHEST: f32 = 80.0;
/// How high above the eyes the glass is, and how far before them, in metres.
const GLASS: [f32; 2] = [0.02, 0.35];
/// It shines by itself, which the shader sees by this.
const SHINES: u8 = 250;

const WHITE: Shade = [235, 240, 250];
/// A star that looks the same from all around, one metre large.
const STAR: [Part; 4] = [
    ([-1, -8, -1], [1, 8, 1], WHITE),
    ([-8, -1, -1], [8, 1, 1], WHITE),
    ([-1, -1, -8], [1, 1, 8], WHITE),
    ([-2, -2, -2], [2, 2, 2], WHITE),
];
const VOXEL: f32 = 1.0 / 16.0;

pub struct Distant {
    glints: Vec<Mesh3D>,
}

fn is_far(enemy: &Enemy) -> bool {
    enemy.kind().attack.hits.is_some() && enemy.kind().attack.reach > FAR
}

/// Of those who stalk only a sniper and a stalker have one, the others go by their eyes alone.
fn has_scope(enemy: &Enemy) -> bool {
    let has_none = |stalks: Stalks| !matches!(stalks.role, Role::Sniper | Role::Stalker { .. });
    is_far(enemy) && !enemy.kind().stalks.is_some_and(has_none)
}

/// Where the glass of somebody is who aims.
fn glass(enemy: &Enemy) -> Vec3 {
    let [up, ahead] = GLASS;
    enemy.feet() + Vec3::new(0.0, enemy.kind().eyes + up, 0.0) + enemy.ahead() * ahead
}

/// How bright a glint is, from 0 to 1: it grows until the shot falls.
fn glints(enemy: &Enemy, time: f32) -> f32 {
    let wind_up = f32::from(enemy.kind().attack.wind_up.max(1));
    let part = (f32::from(enemy.since) / wind_up).min(1.0);
    (0.5 + 0.5 * part) * (0.8 + 0.2 * (time * 31.0).sin())
}

impl Distant {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let one = |i: usize| {
            let name = format!("glint {i}");
            let mesh = boxes::closed(&STAR, VOXEL).upload()?;
            let mesh = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(mesh)
        };
        let glints = (0..MOST).map(one).collect::<Result<_>>()?;
        Ok(Self { glints })
    }

    /// `field` is how much one sees from the top to the bottom, in degrees.
    pub fn show(&self, raid: &Raid, eye: Vec3, field: f32, time: f32) {
        let (now, level) = (raid.state(), raid.level());
        let high = |away: f32| 2.0 * away * (field.to_radians() / 2.0).tan();
        let aiming = now.enemies.iter().flatten();
        let aiming = aiming.filter(|one| has_scope(one) && one.mood == Mood::WindingUp);
        let mut stars = self.glints.iter();
        let aiming = aiming.map(|enemy| (enemy, glass(enemy)));
        let aiming = aiming.filter(|(_, at)| {
            level.is_open_land(eye, *at) && level.clouds_between(eye, *at) < HIDES
        });
        for ((enemy, at), mesh) in aiming.zip(&mut stars) {
            let bright = glints(enemy, time);
            let away = at - eye;
            let at = eye + away * (FURTHEST / away.length().max(1.0)).min(1.0);
            let large = LARGE.max(high((at - eye).length()) * SEEN) * bright;
            mesh.set_position(vector(at));
            mesh.set_euler(0.0, 0.0, time * 40.0 % 360.0);
            mesh.set_scale(vector(Vec3::new(large, large, large)));
            let much = (bright * 255.0) as u8;
            mesh.set_tint(Color::new(much, much, much, SHINES));
            mesh.set_active(true);
        }
        stars.for_each(|mesh| mesh.set_active(false));
    }
}
