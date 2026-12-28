//! What comes out of the front of a gun in somebody's hand: the fire of a shot, and light.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;

use super::Body;
use crate::content::kit::Gun;
use crate::content::models::Shape;
use crate::content::pack::{Shines, Weapon};

/// Where that is, in metres from the grip.
#[derive(Clone, Debug)]
pub struct Front {
    pub muzzle: Vec3,
    /// Whether a shot is seen there.
    pub flashes: bool,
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
        let shines = items.iter().filter_map(|(place, item)| {
            let at = point(place).unwrap_or(muzzle);
            Some((item.shines?, Body::on_gun(at - grip)))
        });
        Ok(Self {
            muzzle: Body::on_gun(muzzle - grip),
            shines: shines.collect(),
            flashes: Weapon::load(gun.folder)?.changes(&items).flash > 0.0,
        })
    }
}
