//! What gives away somebody who shoots from far off: their scope glints while they aim, and what
//! they fire leaves a streak behind. The shots of other players do so too.

use anyhow::Result;
use backup_sim::enemies::{Enemy, Foe, Mood, Role, Stalks};
use backup_sim::protocol::{Did, Event, Snapshot};
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

/// Whoever shoots further than this has a scope, in metres.
const FAR: f32 = 40.0;
/// As many glints and streaks are seen at once.
const MOST: usize = 8;
/// Of the streaks, so many are left for whoever shoots from far off.
const LEFT: usize = 3;
/// How large a glint is at least, in metres, and as a part of the height of the picture.
const LARGE: f32 = 0.16;
const SEEN: f32 = 0.05;
/// It is drawn no further off than this, in metres, and as large as it is seen, or the fog would hide
/// the only warning there is.
const FURTHEST: f32 = 80.0;
/// How high above the eyes the glass is, and how far before them, in metres.
const GLASS: [f32; 2] = [0.02, 0.35];
/// How fast a streak is, in metres a second, how long and how thick, in metres.
const SPEED: f32 = 420.0;
const LONG: f32 = 9.0;
const THICK: f32 = 0.035;
const THIN: f32 = 0.0022;
/// It shines by itself, which the shader sees by this.
const SHINES: u8 = 250;

const WHITE: Shade = [235, 240, 250];
const YELLOW: Shade = [255, 214, 130];
/// A star that looks the same from all around, one metre large.
const STAR: [Part; 4] = [
    ([-1, -8, -1], [1, 8, 1], WHITE),
    ([-8, -1, -1], [8, 1, 1], WHITE),
    ([-1, -1, -8], [1, 1, 8], WHITE),
    ([-2, -2, -2], [2, 2, 2], WHITE),
];
/// One metre long, along z.
const LINE: [Part; 1] = [([-8, -8, -8], [8, 8, 8], YELLOW)];
const VOXEL: f32 = 1.0 / 16.0;

#[derive(Clone, Copy)]
struct Streak {
    from: Vec3,
    to: Vec3,
    /// In seconds.
    since: f32,
}

pub struct Distant {
    glints: Vec<Mesh3D>,
    lines: Vec<Mesh3D>,
    streaks: Vec<Streak>,
}

fn is_far(enemy: &Enemy) -> bool {
    enemy.kind().attack.hits.is_some() && enemy.kind().attack.reach > FAR
}

/// Hunters go by their eyes alone.
fn has_scope(enemy: &Enemy) -> bool {
    let is_hunter = |stalks: Stalks| stalks.role == Role::Hunter;
    is_far(enemy) && !enemy.kind().stalks.is_some_and(is_hunter)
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
        let all = |name: &str, parts: &[Part]| -> Result<Vec<Mesh3D>> {
            let one = |i: usize| {
                let name = format!("{name} {i}");
                let mesh = boxes::closed(parts, VOXEL).upload()?;
                let mesh = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
                mesh.set_shader(&shader.shader);
                mesh.set_active(false);
                camera.add(&mesh);
                Ok(mesh)
            };
            (0..MOST).map(one).collect()
        };
        Ok(Self {
            glints: all("glint", &STAR)?,
            lines: all("streak", &LINE)?,
            streaks: Vec::new(),
        })
    }

    /// Take in what happened in a step. What misses hits something right after it is fired.
    pub fn follow(&mut self, now: &Snapshot, events: &[Event]) {
        for (i, event) in events.iter().enumerate() {
            let Event::Enemy {
                who,
                did: Did::Fired,
                ..
            } = event
            else {
                continue;
            };
            let enemy = now.enemies.get(usize::from(*who)).and_then(Option::as_ref);
            let Some(enemy) = enemy.filter(|enemy| is_far(enemy)) else {
                continue;
            };
            let to = match events.get(i + 1) {
                Some(Event::Struck { hit }) => hit.at,
                Some(Event::Crossfire { at, .. }) => *at,
                _ => match enemy.foe() {
                    // Past the ear, or it would only be a dot.
                    Foe::Player(who) => now.players[who].eye() + Vec3::new(0.12, -0.3, 0.12),
                    Foe::Enemy { who, .. } => {
                        let other = now.enemies.get(usize::from(who)).and_then(Option::as_ref);
                        other.map_or(glass(enemy), Enemy::middle)
                    }
                },
            };
            if self.streaks.len() < MOST {
                self.streaks.push(Streak {
                    from: glass(enemy),
                    to,
                    since: 0.0,
                });
            }
        }
    }

    /// Another player has fired from there, and this is where it went.
    pub fn shot(&mut self, from: Vec3, to: Vec3) {
        if self.streaks.len() < MOST - LEFT {
            let since = 0.0;
            self.streaks.push(Streak { from, to, since });
        }
    }

    /// `field` is how much one sees from the top to the bottom, in degrees.
    pub fn show(&mut self, raid: &Raid, eye: Vec3, field: f32, time: f32, delta: f32) {
        let (now, level) = (raid.state(), raid.level());
        let high = |away: f32| 2.0 * away * (field.to_radians() / 2.0).tan();
        let aiming = now.enemies.iter().flatten();
        let aiming = aiming.filter(|one| has_scope(one) && one.mood == Mood::WindingUp);
        let mut stars = self.glints.iter();
        let aiming = aiming.map(|enemy| (enemy, glass(enemy)));
        let aiming = aiming.filter(|(_, at)| level.is_open_land(eye, *at));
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

        let mut lines = self.lines.iter();
        for (streak, mesh) in self.streaks.iter_mut().zip(&mut lines) {
            let way = streak.to - streak.from;
            let far = way.length();
            let ahead = way.normalized();
            let front = (streak.since * SPEED).min(far);
            let back = (streak.since * SPEED - LONG).max(0.0).min(far);
            let middle = streak.from + ahead * ((front + back) / 2.0);
            let thick = THICK.max(high((middle - eye).length()) * THIN);
            let up = ahead.y.clamp(-1.0, 1.0).asin().to_degrees();
            let around = (-ahead.x).atan2(-ahead.z).to_degrees();
            let turn = Rotation::about(0, up).then(Rotation::about(1, around));
            let [x, y, z] = turn.euler();
            mesh.set_position(vector(middle));
            mesh.set_euler(x, y, z);
            mesh.set_scale(vector(Vec3::new(thick, thick, (front - back).max(0.01))));
            mesh.set_tint(Color::new(255, 235, 190, SHINES));
            mesh.set_active(front > back);
            streak.since += delta;
        }
        lines.for_each(|mesh| mesh.set_active(false));
        let is_gone = |one: &Streak| one.since * SPEED - LONG > (one.to - one.from).length();
        self.streaks.retain(|one| !is_gone(one));
    }
}
