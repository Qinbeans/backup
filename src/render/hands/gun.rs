use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::dot::Dot;
use crate::content::handling::{self, Handling};
use crate::content::models;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Model;

/// The edge of a voxel, in metres: the scale of all guns.
pub const VOXEL: f32 = 0.0025;
/// Degrees that a gun leans over halfway to the eye.
const LEANING: f32 = 7.0;
pub const RED_DOT: &str = "items/red_dot";

/// How a gun is held at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// From 0, at the hip, to 1, at the eye.
    pub aimed: f32,
    /// How far from there it is, by walking and by being taken out, in metres.
    pub moved: Vec3,
    pub tint: Color,
}

/// A gun as it is seen by the one who holds it.
pub struct Gun {
    /// All turn around the grip. It has too many voxels for one mesh.
    parts: Vec<Mesh3D>,
    dot: Option<Dot>,
    at_hip: Vec3,
    at_eye: Vec3,
}

impl Gun {
    /// `folder` is its place in the core pack. With `red_dot`, that takes the place of its
    /// own sight, if there is a place for it.
    pub fn new(
        folder: &str,
        red_dot: bool,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let plan = Plan::new(folder, red_dot)?;
        let mut parts = Vec::new();
        for (name, model, origin) in &plan.models {
            for (i, arrays) in model.whole(VOXEL, *origin).iter().enumerate() {
                let name = format!("{name} on {folder} {i}");
                let part =
                    Mesh3D::new(manager, &name, &name, arrays.upload()?, vector(plan.at_hip));
                part.set_shader(&shader.shader);
                part.set_active(false);
                camera.add(&part);
                parts.push(part);
            }
        }
        let dot = plan
            .has_dot
            .then(|| Dot::new(folder, plan.eye, camera, shader, manager));
        Ok(Self {
            parts,
            dot: dot.transpose()?,
            at_hip: plan.at_hip,
            at_eye: plan.at_eye,
        })
    }

    pub fn show(&self, pose: Pose) {
        let Pose { aimed, moved, tint } = pose;
        // Slow to start and to stop.
        let part = aimed * aimed * (3.0 - 2.0 * aimed);
        let at = self.at_hip.lerp(self.at_eye, part) + moved;
        let leaning = (part * std::f32::consts::PI).sin() * LEANING;
        for part in &self.parts {
            part.set_position(vector(at));
            part.set_euler(0.0, 0.0, leaning);
            part.set_tint(tint);
            part.set_active(true);
        }
        if let Some(dot) = &self.dot {
            let off = at - self.at_eye;
            dot.show(off);
        }
    }

    pub fn hide(&self) {
        for part in &self.parts {
            part.set_active(false);
        }
        if let Some(dot) = &self.dot {
            dot.hide();
        }
    }
}

/// Where everything about a gun goes, worked out from the named points of its models.
struct Plan {
    /// A name, a model, and which of its points is at the gun's grip, in voxels.
    models: Vec<(&'static str, Model, [f32; 3])>,
    has_dot: bool,
    eye: f32,
    /// Of the grip.
    at_hip: Vec3,
    at_eye: Vec3,
}

impl Plan {
    fn new(folder: &str, red_dot: bool) -> Result<Self> {
        let handling = handling::of(folder).with_context(|| format!("nobody can hold {folder}"))?;
        let Handling {
            model,
            held: [right, up, back],
            eye,
            sight,
            ..
        } = *handling;
        let grip = models::point(model, "grip")?;
        let place = models::point(model, "sight").ok().filter(|_| red_dot);
        let has_dot = place.is_some();
        let sight = if has_dot { Some(RED_DOT) } else { sight };

        let mut parts = vec![(model, models::load(model)?, grip)];
        let mut aim = models::point(model, "aim")?;
        if let Some(sight) = sight {
            let place = models::point(model, "sight")?;
            let foot = models::point(sight, "sight")?;
            let mut loaded = models::load(sight)?;
            if has_dot {
                loaded = super::dot::without_glass(&loaded);
            }
            parts.push((sight, loaded, plus(foot, minus(grip, place))));
            aim = plus(place, minus(models::point(sight, "aim")?, foot));
        }
        let [x, y, z] = minus(grip, aim).map(|voxels| voxels * VOXEL);
        Ok(Self {
            models: parts,
            has_dot,
            eye,
            at_hip: Vec3::new(right, up, back),
            at_eye: Vec3::new(x, y, z - eye),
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
        let meshes = |(_, model, origin): &(_, Model, _)| model.whole(VOXEL, *origin);
        let arrays: Vec<_> = plan.models.iter().flat_map(meshes).collect();
        let corners = arrays.iter().flat_map(|part| part.vertices.chunks_exact(3));
        corners
            .map(|c| grip + Vec3::new(c[0], c[1], c[2]))
            .collect()
    }

    #[test]
    fn every_weapon_can_be_held() {
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.expect("a model");
            assert!(handling::of(folder).is_some(), "{folder}");
        }
    }

    #[test]
    fn no_gun_reaches_the_eye() {
        for gun in handling::GUNS {
            let plan = Plan::new(gun.model, false).unwrap();
            for corner in corners(&plan, plan.at_hip) {
                assert!(corner.z < -0.06, "{} at {corner:?}", gun.model);
            }
        }
    }

    /// Cut open by the camera, a gun shows that it is hollow.
    #[test]
    fn nothing_is_too_near_while_aiming() {
        let half = (super::super::FIELD_OF_VIEW[1] / 2.0).to_radians().tan();
        for gun in handling::GUNS {
            let plan = Plan::new(gun.model, false).unwrap();
            for corner in corners(&plan, plan.at_eye) {
                let away = -corner.z;
                // Twice as wide as high is wider than most screens.
                let seen = corner.y.abs() < away * half && corner.x.abs() < away * half * 2.0;
                let near = (0.0..0.03).contains(&away);
                assert!(!(near && seen), "{} at {corner:?}", gun.model);
            }
        }
    }

    /// When a gun is up, its front sight ends at the middle of the view, give or take a
    /// voxel, and nothing hides what is above it.
    #[test]
    fn the_sights_are_in_line_with_the_eye() {
        for (gun, red_dot) in handling::GUNS
            .iter()
            .map(|gun| (gun, false))
            .chain([(&handling::GUNS[0], true), (&handling::GUNS[1], true)])
        {
            let plan = Plan::new(gun.model, red_dot).unwrap();
            let corners = corners(&plan, plan.at_eye);
            // A line of sight just above the middle.
            // With the red dot it is in the glass, which nothing may hide at all.
            for (_, model, origin) in &plan.models {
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
                    assert!(!hidden, "{} is in the way at {cell:?}", gun.model);
                }
            }
            if red_dot {
                continue;
            }
            // The furthest thing near the middle of the view is the front sight.
            let near = |c: &&Vec3| c.x.abs() < VOXEL * 1.01 && c.y.abs() < VOXEL * 1.01;
            let front = corners.iter().filter(near).map(|c| c.z);
            let front = front.min_by(f32::total_cmp).expect("a front sight");
            assert!(front < -gun.eye - 0.1, "{}: {front}", gun.model);
        }
    }
}
