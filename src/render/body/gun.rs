//! What comes out of the front of a gun in somebody's hand: the fire of a shot, and light.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;

use super::Body;
use crate::content::kit::Gun;
use crate::content::models::{Shape, ZOOM};
use crate::content::pack::{Dot, Shines, Weapon, first_dot};
use crate::render::hands::{dial, front};

/// So near to the grip, in metres, there is no room for another hand.
const NEAR: f32 = 0.09;
/// Where the wrist is for a palm that lies there: behind that and below.
const PALM: Vec3 = Vec3 {
    x: 0.0,
    y: -0.025,
    z: 0.045,
};
/// From a lever to the wrist of the hand that has it: out from the ring, and below and behind, as the
/// hand goes up from there.
const BEYOND: f32 = 0.008;
const FROM_LEVER: Vec3 = Vec3 {
    x: 0.0,
    y: -0.08,
    z: 0.03,
};
/// Where that is then: beside the first one.
const AROUND: Vec3 = Vec3 {
    x: -0.03,
    y: -0.01,
    z: -0.02,
};

/// Where the wrist of the other hand of a friend is for what it holds this far from the grip, in metres
/// as their gun is.
pub fn held_at(support: Vec3) -> Vec3 {
    // One without room for it is held around the first hand.
    match support.length() < NEAR {
        true => AROUND,
        false => support + PALM,
    }
}

/// Where that is, in metres from the grip.
#[derive(Clone, Debug)]
pub struct Front {
    pub muzzle: Vec3,
    /// Where the other hand holds it, in metres from the grip.
    pub support: Vec3,
    /// Whether a shot is seen there.
    pub flashes: bool,
    /// Whether it fires shells, and not rounds.
    pub shells: bool,
    /// Its scope, if the ring of that has a lever, as it is on the gun.
    pub scope: Option<(Dot, Box<Shape>)>,
    /// Each torch and laser on it.
    pub shines: Vec<(Shines, Vec3)>,
}

impl Front {
    pub fn of(gun: &Gun) -> Result<Self> {
        let mut shape = Shape::of_gun(gun)?;
        let items = gun.items()?;
        front::hold(&mut shape, gun)?;
        let point = |name: &str| shape.point(name).map(|[x, y, z]| Vec3::new(x, y, z));
        let need = |name: &str| point(name).with_context(|| format!("there is no point {name}"));
        let grip = need("grip")?;
        let muzzle = need("muzzle")?;
        let support = point("fore").or_else(|| point("support"));
        let support = support.map_or(Vec3::ZERO, |at| Body::on_gun(at - grip));
        let shines = items.iter().filter_map(|(place, item)| {
            let at = point(place).unwrap_or(muzzle);
            Some((item.shines?, Body::on_gun(at - grip)))
        });
        let weapon = Weapon::load(gun.folder)?;
        Ok(Self {
            muzzle: Body::on_gun(muzzle - grip),
            // One without room for it is held around the first hand.
            support: held_at(support),
            shines: shines.collect(),
            flashes: weapon.changes(&items).flash > 0.0,
            shells: weapon.throws_shells(),
            scope: first_dot(&items)
                .filter(|_| point(ZOOM).is_some())
                .map(|dot| (dot.clone(), Box::new(shape.clone()))),
        })
    }

    /// Whether the other hand goes to a lever when its sight is set.
    pub fn has_lever(&self) -> bool {
        self.scope.is_some()
    }

    /// How far its scope is turned when it is set in this way, from its least to its most.
    pub fn zoomed(&self, setting: u8) -> f32 {
        dial::zoomed(self.scope.as_ref().map(|(dot, _)| dot), setting)
    }

    /// Where the wrist is at the lever of that, in metres from the grip, while it is turned so far.
    pub fn at_lever(&self, zoomed: f32) -> Option<Vec3> {
        let (_, shape) = self.scope.as_ref()?;
        let [lever, axis] = shape.lever(zoomed)?;
        let [x, y, z] = shape.point("grip")?;
        let out = lever - axis;
        // Only around the ring, not along it.
        let out = Vec3::new(out.x, out.y, 0.0).normalized();
        Some(Body::on_gun(lever - Vec3::new(x, y, z)) + out * BEYOND + FROM_LEVER)
    }
}
