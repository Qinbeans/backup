//! The lines that tracers draw. Each follows the flight of its bullet, as the rules know it, from
//! where it lights to where it burns out or hits something. Other shots are not seen.

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::level::Level;
use backup_sim::protocol::{Event, Snapshot, Told};
use backup_sim::raid::{Flight, Volley};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::content::pack::{Ammo, Tracer};
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

/// As many are seen at once. More than that are not fired in the second that one flies.
const MOST: usize = 32;
/// How long a line is, in metres: about what one flies while a picture is seen.
const LONG: f32 = 14.0;
/// How thick it is, in metres, and at least as a part of the height of the picture. Its head is larger.
const THICK: f32 = 0.05;
const THIN: f32 = 0.0075;
const HEAD: f32 = 1.8;
/// A shot is counted from the eye. This is how far beside and below that the muzzle is, in metres, and
/// as far away the line has come to where the sights point.
const MUZZLE: [f32; 2] = [0.1, -0.12];
const MEETS: f32 = 50.0;
/// It shines by itself, also through fog, which the shader sees by this.
const GLOWS: u8 = 235;
/// The line is as bright as this, and the head is white with heat.
const DIMMED: f32 = 0.6;
const HOT: Color = Color::new(255, 176, 128, GLOWS);

/// One metre large.
const CUBE: [Part; 1] = [([-8, -8, -8], [8, 8, 8], [255, 255, 255])];
const VOXEL: f32 = 1.0 / 16.0;

/// Which way one flies.
enum Way {
    /// What a player has fired, and its place among all that flies.
    Falls(usize, Box<Volley>),
    /// What enemies fire goes straight.
    Straight { from: Vec3, ahead: Vec3 },
}

struct Line {
    way: Way,
    flight: Flight,
    tracer: Tracer,
    /// How far it had come at which second of the raid.
    begins: (f32, f32),
    /// It goes no further than this.
    ends: f32,
}

impl Line {
    /// How far the bullet has come, and it never stops.
    fn flown(&self, time: f32) -> f32 {
        let (metres, since) = self.begins;
        self.flight.after(metres, (time - since).max(0.0))
    }

    fn at(&self, metres: f32) -> Vec3 {
        match &self.way {
            Way::Straight { from, ahead } => *from + *ahead * metres,
            Way::Falls(_, volley) => {
                let ahead = volley.place(1.0) - volley.place(0.0);
                let right = Vec3::new(-ahead.z, 0.0, ahead.x).normalized();
                let [aside, up] = MUZZLE.map(|off| off * (1.0 - metres / MEETS).max(0.0));
                volley.place(metres) + right * aside + Vec3::new(0.0, up, 0.0)
            }
        }
    }

    /// From where to where it glows now, in metres, or nothing.
    fn glows(&self, time: f32) -> Option<[f32; 2]> {
        let front = self.flown(time);
        let last = self.ends.min(self.tracer.burns_out.into());
        let back = (front - LONG).max(self.tracer.lights.into());
        (back < front.min(last)).then_some([back, front.min(last)])
    }

    fn is_over(&self, time: f32) -> bool {
        self.flown(time) - LONG > self.ends.min(self.tracer.burns_out.into())
    }
}

pub struct Tracers {
    /// By the number of the round.
    kinds: Vec<(u8, Ammo)>,
    lines: Vec<Line>,
    /// For each the line and its head.
    meshes: Vec<[Mesh3D; 2]>,
}

impl Tracers {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let one = |name: String| {
            let mesh = boxes::closed(&CUBE, VOXEL).upload()?;
            let mesh = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            anyhow::Ok(mesh)
        };
        let both = |i| {
            Ok([
                one(format!("tracer {i}"))?,
                one(format!("tracer head {i}"))?,
            ])
        };
        Ok(Self {
            kinds: Ammo::tracers()?,
            lines: Vec::new(),
            meshes: (0..MOST).map(both).collect::<Result<_>>()?,
        })
    }

    /// Take in what has become of all that flies in a step.
    pub fn follow(&mut self, now: &Snapshot, told: &[Told], level: &Level) {
        let time = now.step as f32 * STEP;
        for line in &mut self.lines {
            if let Way::Falls(place, volley) = &line.way {
                let still = now.flying[*place].is_some_and(|now| now.is_same(volley));
                if !still {
                    // It has hit somebody, or something.
                    line.ends = line.ends.min(line.flown(time));
                }
            }
            let [from, to] = [time - STEP, time].map(|time| line.flown(time));
            if from < line.ends {
                let [at, next] = [from, to].map(|metres| line.at(metres));
                let near = (level.first_hit(at, (next - at).normalized()).at - at).length();
                if near < to - from {
                    line.ends = line.ends.min(from + near);
                }
            }
        }
        self.lines.retain(|line| !line.is_over(time));
        for (place, volley) in now.flying.iter().enumerate() {
            let Some((volley, round)) = volley.and_then(|one| Some((one, one.tracer()?))) else {
                continue;
            };
            let is_known = |line: &Line| match &line.way {
                Way::Falls(at, known) => *at == place && known.is_same(&volley),
                Way::Straight { .. } => false,
            };
            if !self.lines.iter().any(is_known) {
                let way = Way::Falls(place, Box::new(volley));
                self.light(
                    way,
                    round,
                    Some(volley.flight()),
                    (volley.flown(), time),
                    f32::MAX,
                );
            }
        }
        for told in told {
            if let Event::Traced { round, from, to } = told.event {
                let ahead = (to - from).normalized();
                let ends = (to - from).length();
                self.light(
                    Way::Straight { from, ahead },
                    round,
                    None,
                    (0.0, time),
                    ends,
                );
            }
        }
    }

    fn light(
        &mut self,
        way: Way,
        round: u8,
        flight: Option<Flight>,
        begins: (f32, f32),
        ends: f32,
    ) {
        let kind = self.kinds.iter().find(|(number, _)| *number == round);
        let Some((ammo, tracer)) = kind.and_then(|(_, ammo)| Some((ammo, ammo.tracer?))) else {
            return;
        };
        if self.lines.len() < MOST {
            let flight = flight.unwrap_or_else(|| ammo.flight(ammo.speed));
            self.lines.push(Line {
                way,
                flight,
                tracer,
                begins,
                ends,
            });
        }
    }

    /// `field` is how much one sees from the top to the bottom, in degrees, `time` the second of the raid,
    /// and `hides` how far off the fog hides the land.
    pub fn show(&self, level: &Level, eye: Vec3, field: f32, time: f32, hides: f32) {
        let mut meshes = self.meshes.iter();
        for (line, [tail, head]) in self.lines.iter().zip(&mut meshes) {
            let glows = line.glows(time).map(|both| both.map(|at| line.at(at)));
            // Land that is hidden by fog is not drawn, and would not hide it.
            let is_seen = |[_, front]: &[Vec3; 2]| {
                (*front - eye).length() < hides || level.is_open_land(eye, *front)
            };
            let Some([back, front]) = glows.filter(is_seen) else {
                tail.set_active(false);
                head.set_active(false);
                continue;
            };
            let way = front - back;
            let middle = back + way * 0.5;
            let ahead = way.normalized();
            let up = ahead.y.clamp(-1.0, 1.0).asin().to_degrees();
            let around = (-ahead.x).atan2(-ahead.z).to_degrees();
            let [x, y, z] = (Rotation::about(0, up).then(Rotation::about(1, around))).euler();
            let half = (field.to_radians() / 2.0).tan();
            let thick = |at: Vec3| THICK.max(2.0 * (at - eye).length() * half * THIN);
            // Seen from behind it is no thicker than its far end.
            let (wide, large) = (thick(middle), thick(front) * HEAD);
            let color = line.tracer.color.map(|one| (f32::from(one) * DIMMED) as u8);
            for (mesh, at, [wide, long], tint) in [
                (
                    tail,
                    middle,
                    [wide, way.length()],
                    Color::new(color[0], color[1], color[2], GLOWS),
                ),
                (head, front, [large; 2], HOT),
            ] {
                mesh.set_position(vector(at));
                mesh.set_euler(x, y, z);
                mesh.set_scale(vector(Vec3::new(wide, wide, long.max(0.01))));
                mesh.set_tint(tint);
                mesh.set_active(true);
            }
        }
        for [tail, head] in meshes {
            tail.set_active(false);
            head.set_active(false);
        }
    }
}
