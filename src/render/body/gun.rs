//! What comes out of the front of a gun in somebody's hand: the fire of a shot, and light.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;

use super::Body;
use crate::content::kit::Gun;
use crate::content::models::Shape;
use crate::content::pack::{Shines, Weapon};

/// So near to the grip, in metres, there is no room for another hand.
const NEAR: f32 = 0.09;
/// Where the wrist is for a palm that lies there: behind that and below.
const PALM: Vec3 = Vec3 {
    x: 0.0,
    y: -0.025,
    z: 0.045,
};
/// Where that is then: beside the first one.
const AROUND: Vec3 = Vec3 {
    x: -0.03,
    y: -0.01,
    z: -0.02,
};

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
    /// Each torch and laser on it.
    pub shines: Vec<(Shines, Vec3)>,
}

impl Front {
    pub fn of(gun: &Gun) -> Result<Self> {
        let shape = Shape::of_gun(gun)?;
        let items = gun.items()?;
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
            support: if support.length() < NEAR {
                AROUND
            } else {
                support + PALM
            },
            shines: shines.collect(),
            flashes: weapon.changes(&items).flash > 0.0,
            shells: weapon.throws_shells(),
        })
    }
}
