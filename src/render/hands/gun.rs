use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::casings::Casings;
use super::dot::Dot;
use super::flash::Flash;
use super::motion::{self, Belongs, Motion};
use crate::content::handling;
use crate::content::models::{Placed, Shape};
use crate::content::pack::Weapon;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Model;
use crate::utils::rotation::Rotation;

/// The edge of a voxel, in metres: the scale of all guns.
pub const VOXEL: f32 = 0.0025;
/// Degrees that a gun leans over halfway to the eye.
const LEANING: f32 = 7.0;
/// Degrees that a shot throws up the muzzle at the hip. At the eye it is what the rules say,
/// because there one can see where the gun points.
const THROWN: f32 = 9.0;
/// How far it pushes the gun back at the hip and at the eye, in metres.
const PUSHED: [f32; 2] = [0.030, 0.018];
/// How a gun is held to work on it: where to from the hip, in metres, and how far its muzzle
/// goes up and its top to the left, in degrees. The magazine comes out towards the other hand.
const WORKING: Vec3 = Vec3::new(-0.055, 0.105, -0.050);
const WORKING_TURN: [f32; 2] = [28.0, -22.0];
/// Degrees that the muzzle jerks up when something snaps into place.
const NUDGED: f32 = 3.0;

const RED_DOT: &str = "items/red_dot";
const SHELL_HOLDER: &str = "items/shell_holder";

/// What is fitted to the guns that have a place for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fitted {
    pub red_dot: bool,
    pub shell_holder: bool,
}

/// How a gun is held at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// From 0, at the hip, to 1, at the eye.
    pub aimed: f32,
    /// How far from there it is, by walking and by being taken out, in metres.
    pub moved: Vec3,
    /// How much of a shot's jump is left in it, from 1 to 0, and how many degrees it still
    /// points up.
    pub thrown: f32,
    pub above: f32,
    /// How far it is held up to be worked on, from 0 to 1.
    pub working: f32,
    /// How much is left of something snapping into place, from 1 to 0.
    pub nudged: f32,
    pub motion: Motion,
    /// The number of the shot that still flashes.
    pub flash: Option<u32>,
    pub tint: Color,
}

struct Part {
    mesh: Mesh3D,
    /// The piece of the gun that it is, or is fitted to.
    piece: usize,
    belongs: Belongs,
}

/// A gun as it is seen by the one who holds it.
pub struct Gun {
    shape: Shape,
    /// The origin of all is the grip. Most have too many voxels for one mesh.
    parts: Vec<Part>,
    dot: Option<Dot>,
    flash: Flash,
    casings: Option<Casings>,
    at_hip: Vec3,
    at_eye: Vec3,
}

impl Gun {
    /// `folder` is its place in the core pack. A red dot takes the place of its own sight.
    pub fn new(
        folder: &str,
        fitted: Fitted,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let plan = Plan::new(folder, fitted)?;
        let mut parts = Vec::new();
        for planned in &plan.parts {
            let arrays = planned.model.whole(VOXEL, planned.origin);
            for (i, arrays) in arrays.iter().enumerate() {
                let name = format!("{} on {folder} {i}", planned.name);
                let mesh =
                    Mesh3D::new(manager, &name, &name, arrays.upload()?, vector(plan.at_hip));
                mesh.set_shader(&shader.shader);
                mesh.set_active(false);
                camera.add(&mesh);
                let Planned { piece, belongs, .. } = *planned;
                parts.push(Part {
                    mesh,
                    piece,
                    belongs,
                });
            }
        }
        let dot = plan
            .has_dot
            .then(|| Dot::new(folder, plan.eye, camera, shader, manager));
        let casings = plan
            .fires
            .then(|| Casings::new(folder, camera, shader, manager));
        Ok(Self {
            shape: plan.shape,
            parts,
            dot: dot.transpose()?,
            flash: Flash::new(folder, camera, shader, manager)?,
            casings: casings.transpose()?,
            at_hip: plan.at_hip,
            at_eye: plan.at_eye,
        })
    }

    pub fn show(&self, pose: Pose) {
        let Pose {
            aimed,
            moved,
            working,
            motion,
            flash,
            tint,
            ..
        } = pose;
        let held = self.held(&pose, moved);
        let placed = motion.place(&self.shape);
        for part in &self.parts {
            let at = in_hand(&self.shape, held, placed[part.piece]);
            let [x, y, z] = at.turn.euler();
            part.mesh.set_position(vector(at.by));
            part.mesh.set_euler(x, y, z);
            part.mesh.set_tint(tint);
            part.mesh.set_active(part.belongs.is_seen(motion.magazine));
        }
        let point = |name: &str| {
            let (at, piece) = (self.shape.point(name)?, self.shape.piece_with(name)?);
            Some(in_hand(&self.shape, held, placed[piece]).put(self.place_of(at)))
        };
        if let Some(dot) = &self.dot {
            // The glass moves with the slide, and turned away from the eye it shows nothing.
            let glass = self.at_eye * -1.0 - Vec3::new(0.0, 0.0, dot.away());
            let piece = self.shape.piece_with("sight").unwrap_or(0);
            let glass = in_hand(&self.shape, held, placed[piece]).put(glass);
            let up = pose.above * aimed + (1.0 - aimed) * THROWN * pose.thrown;
            if working > 0.0 {
                dot.hide();
            } else {
                dot.show(glass + Vec3::new(0.0, 0.0, dot.away()), up);
            }
        }
        if let Some(muzzle) = point("muzzle") {
            self.flash.show(flash, muzzle, held.turn);
        }
        if let Some(casings) = &self.casings {
            casings.show(tint);
        }
    }

    /// Where its grip is, and how it is turned around that.
    fn held(&self, pose: &Pose, moved: Vec3) -> Placed {
        let Pose {
            aimed,
            thrown,
            working,
            ..
        } = *pose;
        let either = |[hip, eye]: [f32; 2]| hip + (eye - hip) * aimed;
        // Slow to start and to stop.
        let part = aimed * aimed * (3.0 - 2.0 * aimed);
        let pushed = Vec3::new(0.0, 0.0, either(PUSHED) * thrown);
        let up = either([THROWN * thrown, pose.above])
            + WORKING_TURN[0] * working
            + NUDGED * pose.nudged;
        let leaning = (part * std::f32::consts::PI).sin() * LEANING + WORKING_TURN[1] * working;
        Placed {
            turn: Rotation::about(0, up).then(Rotation::about(2, leaning)),
            by: self.at_hip.lerp(self.at_eye, part) + moved + WORKING * working + pushed,
        }
    }

    /// Throw out the casing of a shot.
    pub fn eject(&mut self, pose: &Pose, shot: u32) {
        let held = self.held(pose, pose.moved);
        let port = self.shape.point("port").map(|at| self.place_of(at));
        if let (Some(casings), Some(port)) = (&mut self.casings, port) {
            casings.throw(held.put(port), shot);
        }
    }

    /// Let what has left the gun fly on.
    pub fn update(&mut self, delta: f32) {
        if let Some(casings) = &mut self.casings {
            casings.update(delta);
        }
    }

    /// A point of the whole, in metres from the grip.
    fn place_of(&self, at: [f32; 3]) -> Vec3 {
        metres(minus(at, grip(&self.shape)))
    }

    pub fn hide(&self) {
        for part in &self.parts {
            part.mesh.set_active(false);
        }
        if let Some(dot) = &self.dot {
            dot.hide();
        }
        if let Some(casings) = &self.casings {
            casings.hide();
        }
        self.flash.hide();
    }
}

fn grip(shape: &Shape) -> [f32; 3] {
    shape.point("grip").unwrap_or_default()
}

/// A piece that is `placed` in a gun, which is `held` by its grip. What it is `put` on is in
/// metres from the grip.
fn in_hand(shape: &Shape, held: Placed, placed: Placed) -> Placed {
    let [x, y, z] = grip(shape);
    let grip = Vec3::new(x, y, z);
    let from_grip = Placed {
        turn: placed.turn,
        by: (placed.put(grip) - grip) * VOXEL,
    };
    from_grip.on(held)
}

fn metres(voxels: [f32; 3]) -> Vec3 {
    let [x, y, z] = voxels.map(|n| n * VOXEL);
    Vec3::new(x, y, z)
}

struct Planned {
    name: String,
    model: Model,
    /// Which of its voxels is at the gun's grip.
    origin: [f32; 3],
    /// The piece of the gun that it is, or is fitted to.
    piece: usize,
    belongs: Belongs,
}

/// Where everything about a gun goes, worked out from the named points of its models.
struct Plan {
    shape: Shape,
    parts: Vec<Planned>,
    has_dot: bool,
    /// Whether it can be fired yet.
    fires: bool,
    eye: f32,
    /// Of the grip.
    at_hip: Vec3,
    at_eye: Vec3,
}

impl Plan {
    fn new(folder: &str, fitted: Fitted) -> Result<Self> {
        let handling = handling::of(folder)?;
        let [right, up, back] = handling.held;
        let gun = Shape::load(folder)?;
        let fires = Weapon::load(folder)?.is_some();
        if fires {
            motion::check(&gun).with_context(|| format!("{folder} cannot be animated"))?;
            for point in ["muzzle", "port"] {
                gun.point(point)
                    .with_context(|| format!("{folder} has no point {point}"))?;
            }
        }
        let need = |shape: &Shape, name: &str| {
            let point = shape.point(name);
            point.with_context(|| format!("{folder} or what is on it has no point {name}"))
        };
        let grip = need(&gun, "grip")?;

        let mut parts = Vec::new();
        for (number, piece) in gun.pieces.iter().enumerate() {
            parts.push(Planned {
                name: piece.name.clone(),
                model: piece.model.clone(),
                origin: minus(grip, piece.at.map(|n| n as f32)),
                piece: number,
                belongs: Belongs::of(piece),
            });
        }
        // Put the point of that name of another model on the gun's.
        let mut fit = |other: &str, point: &str, change: fn(Model) -> Model| {
            let shape = Shape::load(other)?;
            let (place, foot) = (need(&gun, point)?, need(&shape, point)?);
            parts.push(Planned {
                name: other.into(),
                model: change(shape.whole()),
                origin: plus(foot, minus(grip, place)),
                piece: gun.piece_with(point).unwrap_or(0),
                belongs: Belongs::ToGun,
            });
            anyhow::Ok(shape)
        };
        let has_dot = fitted.red_dot && gun.point("sight").is_some();
        let mut aim = need(&gun, "aim")?;
        let sight = if has_dot {
            Some(fit(RED_DOT, "sight", |model| {
                super::dot::without_glass(&model)
            })?)
        } else {
            let own = handling::own_sight(folder);
            own.map(|sight| fit(sight, "sight", |model| model))
                .transpose()?
        };
        if let Some(sight) = sight {
            let up = minus(need(&sight, "aim")?, need(&sight, "sight")?);
            aim = plus(need(&gun, "sight")?, up);
        }
        if fitted.shell_holder && gun.point("side").is_some() {
            fit(SHELL_HOLDER, "side", |model| model)?;
        }

        Ok(Self {
            has_dot,
            fires,
            eye: handling.eye,
            at_hip: Vec3::new(right, up, back),
            at_eye: metres(minus(grip, aim)) - Vec3::new(0.0, 0.0, handling.eye),
            parts,
            shape: gun,
        })
    }
}

fn plus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::placeholders;

    /// The corners of a gun whose grip is here.
    fn corners(plan: &Plan, grip: Vec3) -> Vec<Vec3> {
        let meshes = |part: &Planned| part.model.whole(VOXEL, part.origin);
        let arrays: Vec<_> = plan.parts.iter().flat_map(meshes).collect();
        let corners = arrays.iter().flat_map(|part| part.vertices.chunks_exact(3));
        corners
            .map(|c| grip + Vec3::new(c[0], c[1], c[2]))
            .collect()
    }

    const PLAIN: Fitted = Fitted {
        red_dot: false,
        shell_holder: false,
    };

    /// Every weapon there is, by its folder.
    fn guns() -> impl Iterator<Item = &'static str> {
        placeholders::weapons().map(|kind| placeholders::looks(kind).model.expect("a model"))
    }

    #[test]
    fn the_shell_holder_goes_on_the_side_of_shotguns() {
        let fitted = Fitted {
            shell_holder: true,
            ..PLAIN
        };
        for gun in guns() {
            let plan = Plan::new(gun, fitted).unwrap();
            let holder = plan.parts.iter().find(|part| part.name == SHELL_HOLDER);
            assert_eq!(
                holder.is_some(),
                ["weapons/bernard", "weapons/add"].contains(&gun),
                "{gun}"
            );
            if let Some(holder) = holder {
                let [wide, ..] = holder.model.size();
                let right = (wide as f32 - holder.origin[0]) * VOXEL;
                assert!(right < 0.0, "it is on the left: {right}");
            }
        }
    }

    #[test]
    fn no_gun_reaches_the_eye() {
        for gun in guns() {
            let plan = Plan::new(gun, PLAIN).unwrap();
            for corner in corners(&plan, plan.at_hip) {
                assert!(corner.z < -0.06, "{} at {corner:?}", gun);
            }
        }
    }

    /// Cut open by the camera, a gun shows that it is hollow.
    #[test]
    fn nothing_is_too_near_while_aiming() {
        let half = (super::super::FIELD_OF_VIEW[1] / 2.0).to_radians().tan();
        for gun in guns() {
            let plan = Plan::new(gun, PLAIN).unwrap();
            for corner in corners(&plan, plan.at_eye) {
                let away = -corner.z;
                // Twice as wide as high is wider than most screens.
                let seen = corner.y.abs() < away * half && corner.x.abs() < away * half * 2.0;
                let near = (0.0..0.03).contains(&away);
                assert!(!(near && seen), "{} at {corner:?}", gun);
            }
        }
    }

    /// When a gun is up, its front sight ends at the middle of the view, give or take a
    /// voxel, and nothing hides what is above it.
    #[test]
    fn the_sights_are_in_line_with_the_eye() {
        let with_dot = [("weapons/g9", true), ("weapons/smg9", true)];
        for (gun, red_dot) in guns().map(|gun| (gun, false)).chain(with_dot) {
            let plan = Plan::new(gun, Fitted { red_dot, ..PLAIN }).unwrap();
            let corners = corners(&plan, plan.at_eye);
            // A line of sight just above the middle.
            // With the red dot it is in the glass, which nothing may hide at all.
            for Planned { model, origin, .. } in &plan.parts {
                let [wide, high, long] = model.size();
                for z in 0..long {
                    let away = (z as f32 + 0.5 - origin[2]) * VOXEL + plan.at_eye.z;
                    if away > 0.0 {
                        continue;
                    }
                    let x = (0.0 - plan.at_eye.x) / VOXEL + origin[0];
                    let y = (0.0 - plan.at_eye.y) / VOXEL + origin[1] + 1.5;
                    let cell = [(x - 0.25).floor() as i32, y.floor() as i32, z];
                    let inside = (0..wide).contains(&cell[0]) && (0..high).contains(&cell[1]);
                    let hidden = inside && model.at(cell).is_some();
                    assert!(!hidden, "{gun} is in the way at {cell:?}");
                }
            }
            if red_dot {
                continue;
            }
            // The furthest thing near the middle of the view is the front sight.
            let near = |c: &&Vec3| c.x.abs() < VOXEL * 1.01 && c.y.abs() < VOXEL * 1.01;
            let front = corners.iter().filter(near).map(|c| c.z);
            let front = front.min_by(f32::total_cmp).expect("a front sight");
            assert!(front < -plan.eye - 0.1, "{gun}: {front}");
        }
    }
}
