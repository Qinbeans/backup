//! Where everything about a gun goes, worked out from the named points of its models.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;

use super::motion::{self, Belongs};
use crate::content::kit;
use crate::content::models::Shape;
use crate::content::pack::{Item, Jump, Weapon};
use crate::render::voxel::Model;

/// The edge of a voxel, in metres: the scale of all guns.
pub const VOXEL: f32 = 0.0025;

pub struct Planned {
    pub name: String,
    pub model: Model,
    /// Which of its voxels is at the gun's grip.
    pub origin: [f32; 3],
    /// The piece of the gun that it is, or is fitted to.
    pub piece: usize,
    pub belongs: Belongs,
}

pub struct Plan {
    pub shape: Shape,
    pub parts: Vec<Planned>,
    /// Whether it is aimed with a light in a glass.
    pub has_dot: bool,
    /// Whether shells fly out of it, and not cases of brass.
    pub throws_shells: bool,
    pub jump: Jump,
    /// From the eye to where it is aimed with, in metres.
    pub eye: f32,
    /// Seconds to raise it to the eye.
    pub raise: f32,
    /// Of the grip.
    pub at_hip: Vec3,
    pub at_eye: Vec3,
    /// Its own middle, from the grip.
    pub middle: Vec3,
}

impl Plan {
    pub fn new(gun: &kit::Gun) -> Result<Self> {
        let folder = gun.folder;
        let weapon = Weapon::load(folder)?;
        let handling = weapon.handling;
        let [right, up, back] = handling.held;
        let shape = Shape::load(folder)?;
        if shape.is_animated() {
            motion::check(&shape).with_context(|| format!("{folder} cannot be animated"))?;
        }
        let need = |shape: &Shape, name: &str| {
            let point = shape.point(name);
            point.with_context(|| format!("{folder} or what is on it has no point {name}"))
        };
        for point in ["muzzle", "port"] {
            need(&shape, point)?;
        }
        let grip = need(&shape, "grip")?;

        let mut parts = Vec::new();
        for (number, piece) in shape.pieces.iter().enumerate() {
            parts.push(Planned {
                name: piece.name.clone(),
                model: piece.model.clone(),
                origin: minus(grip, piece.at.map(|n| n as f32)),
                piece: number,
                belongs: Belongs::of(piece),
            });
        }
        let (mut aim, mut has_dot) = (need(&shape, "aim")?, false);
        for (place, on) in &gun.fitted {
            let item = Item::load(on)?;
            let own = Shape::load(on)?;
            // Its point of that name goes on the gun's.
            let (spot, foot) = (need(&shape, place)?, need(&own, place)?);
            if let Some(looked_from) = own.point("aim") {
                aim = plus(spot, minus(looked_from, foot));
                has_dot = item.dot;
            }
            let whole = own.whole();
            parts.push(Planned {
                name: (*on).into(),
                model: if item.dot {
                    super::dot::without_glass(&whole)
                } else {
                    whole
                },
                origin: plus(foot, minus(grip, spot)),
                piece: shape.piece_with(place).unwrap_or(0),
                belongs: Belongs::ToGun,
            });
        }
        let middle = shape.size.map(|n| n as f32 / 2.0);
        Ok(Self {
            has_dot,
            throws_shells: weapon.tube.is_some(),
            jump: weapon.jump(),
            eye: handling.eye,
            raise: handling.raise_ms as f32 / 1000.0,
            at_hip: Vec3::new(right, up, back),
            at_eye: metres(minus(grip, aim)) - Vec3::new(0.0, 0.0, handling.eye),
            middle: metres(minus(middle, grip)),
            parts,
            shape,
        })
    }

    /// From its muzzle to its other end, in metres.
    pub fn length(&self) -> f32 {
        self.shape.size[2] as f32 * VOXEL
    }

    /// The corners of a box around it, in metres from the grip.
    pub fn corners(&self) -> [Vec3; 8] {
        let grip = self.shape.point("grip").unwrap_or_default();
        std::array::from_fn(|corner| {
            let end = |i: usize| {
                if corner >> i & 1 == 1 {
                    self.shape.size[i]
                } else {
                    0
                }
            };
            metres(minus(std::array::from_fn(|i| end(i) as f32), grip))
        })
    }

    /// A named point, in metres from the grip.
    pub fn point(&self, name: &str) -> Option<Vec3> {
        let grip = self.shape.point("grip").unwrap_or_default();
        Some(metres(minus(self.shape.point(name)?, grip)))
    }
}

fn metres(voxels: [f32; 3]) -> Vec3 {
    let [x, y, z] = voxels.map(|n| n * VOXEL);
    Vec3::new(x, y, z)
}

fn plus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::content::pack::Item;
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

    /// Every weapon there is, with everything that can be fitted to it, one at a time, and
    /// plain if it can be aimed like that.
    pub fn guns() -> Vec<kit::Gun> {
        let mut guns = Vec::new();
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.expect("a model");
            let weapon = Weapon::load(folder).unwrap();
            if weapon.comes_with.is_empty() {
                guns.push(kit::Gun::plain(folder));
            }
            for (place, items) in &weapon.places {
                for item in items {
                    let item: &'static str = Item::folder(item).unwrap().leak();
                    guns.push(kit::Gun::plain(folder).with(place, item));
                }
            }
        }
        assert!(guns.len() >= 8);
        guns
    }

    #[test]
    fn everything_that_fits_is_on_the_gun() {
        for gun in guns() {
            let plan = Plan::new(&gun).unwrap();
            for (place, item) in &gun.fitted {
                let part = plan.parts.iter().find(|part| part.name == *item).unwrap();
                let [wide, ..] = part.model.size();
                let right = (wide as f32 - part.origin[0]) * VOXEL;
                assert!(place != "side" || right < 0.0, "it is on the left: {right}");
                // It moves with what it is on.
                assert_eq!(plan.shape.piece_with(place), Some(part.piece), "{gun:?}");
            }
        }
    }

    #[test]
    fn no_gun_reaches_the_eye() {
        for gun in guns() {
            let plan = Plan::new(&gun).unwrap();
            for corner in corners(&plan, plan.at_hip) {
                assert!(corner.z < -0.06, "{gun:?} at {corner:?}");
            }
        }
    }

    /// Cut open by the camera, a gun shows that it is hollow.
    #[test]
    fn nothing_is_too_near_while_aiming() {
        let half = (super::super::FIELD_OF_VIEW[1] / 2.0).to_radians().tan();
        for gun in guns() {
            let plan = Plan::new(&gun).unwrap();
            for corner in corners(&plan, plan.at_eye) {
                let away = -corner.z;
                // Twice as wide as high is wider than most screens.
                let seen = corner.y.abs() < away * half && corner.x.abs() < away * half * 2.0;
                let near = (0.0..0.03).contains(&away);
                assert!(!(near && seen), "{gun:?} at {corner:?}");
            }
        }
    }

    /// When a gun is up, its front sight ends at the middle of the view, give or take a
    /// voxel, and nothing hides what is above it.
    #[test]
    fn the_sights_are_in_line_with_the_eye() {
        for gun in guns() {
            let plan = Plan::new(&gun).unwrap();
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
                    assert!(!hidden, "{gun:?} is in the way at {cell:?}");
                }
            }
            if plan.has_dot {
                continue;
            }
            // The furthest thing near the middle of the view is the front sight.
            let near = |c: &&Vec3| c.x.abs() < VOXEL * 1.01 && c.y.abs() < VOXEL * 1.01;
            let front = corners.iter().filter(near).map(|c| c.z);
            let front = front.min_by(f32::total_cmp).expect("a front sight");
            assert!(front < -plan.eye - 0.1, "{gun:?}: {front}");
        }
    }
}
