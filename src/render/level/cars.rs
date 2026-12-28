//! Cars, from the models in the pack's `cars`. They are lit where they stand, like the level.

use std::collections::HashMap;
use std::fs;

use anyhow::{Context, Result, ensure};
use backup_sim::level::{BLOCK_SIZE, Car, CarKind, Cell, Level};
use backup_sim::utils::vec3::Vec3;

use super::light::{Lights, to_color};
use super::material::Material;
use super::meshes::Meshes;
use crate::config::paths;
use crate::render::voxel::{Model, Shade, mesh};

/// The edge of their voxels, in metres.
const VOXEL: f32 = 0.08;
/// The colour that all panes have, and the one that they have with light behind them.
const GLASS: Shade = [30, 40, 46];
const LIT: Shade = [150, 104, 52];
/// Light is worked out so many voxels apart, and smooth in between.
const APART: i32 = 5;
/// How much light there is on the ground below one, and how far out its shadow gets, in metres.
const BELOW: f32 = 0.3;
const SOFT: f32 = 0.55;

/// The name of its file in the pack.
fn file(kind: CarKind) -> &'static str {
    match kind {
        CarKind::Saloon => "saloon",
        CarKind::Hatchback => "hatchback",
        CarKind::Van => "van",
        CarKind::Lorry => "lorry",
    }
}

/// One of each colour.
fn load(kind: CarKind) -> Result<Vec<Model>> {
    let path = paths::core_pack()?.join(format!("cars/{}.vox", file(kind)));
    let shown = path.display();
    let bytes = fs::read(&path).with_context(|| format!("could not read {shown}"))?;
    let models = Model::read(&bytes).with_context(|| format!("{shown} is broken"))?;
    let colours = models.len();
    ensure!(
        colours == CarKind::PAINTS as usize,
        "{shown} has {colours} models"
    );
    Ok(models)
}

/// The meshes of every car, in their order.
pub fn all(level: &Level, lights: &Lights) -> Result<Vec<Meshes>> {
    let mut models = HashMap::new();
    let mut all = Vec::new();
    for car in &level.cars {
        let kind = file(car.kind);
        if !models.contains_key(kind) {
            models.insert(kind, load(car.kind)?);
        }
        let model = models[kind].get(usize::from(car.paint));
        let model = model.context("there is no car of that colour")?;
        all.push(one(car, model, lights));
    }
    Ok(all)
}

fn one(car: &Car, model: &Model, lights: &Lights) -> Meshes {
    let mut meshes = Meshes::default();
    let [ahead, right] = car.axes();
    let [wide, _, long] = model.size();
    let from_middle = |[x, y, z]: [f32; 3]| {
        let (x, z) = (x - wide as f32 / 2.0, z - long as f32 / 2.0);
        [x * VOXEL, y * VOXEL, z * VOXEL]
    };
    // It would stand in its own light.
    let mut known: HashMap<(Cell, Cell), [f32; 3]> = HashMap::new();
    let mut light = |corner: Cell, normal: Cell| {
        let [nx, ny, nz] = normal.map(|n| n as f32);
        let out = right * nx + Vec3::new(0.0, ny, 0.0) - ahead * nz;
        let low = corner.map(|n| n.div_euclid(APART));
        let part = corner.map(|n| n.rem_euclid(APART) as f32 / APART as f32);
        let mut sum = [0.0; 3];
        for i in 0..8 {
            let away = [i & 1, i >> 1 & 1, i >> 2];
            let share: f32 = (0..3)
                .map(|i| if away[i] == 1 { part[i] } else { 1.0 - part[i] })
                .product();
            if share == 0.0 {
                continue;
            }
            let cell: Cell = std::array::from_fn(|i| low[i] + away[i]);
            let found = known.entry((cell, normal)).or_insert_with(|| {
                let at = car.place(from_middle(cell.map(|n| (n * APART) as f32)));
                lights.without_shadows(at + out * 0.1, out)
            });
            sum = std::array::from_fn(|i| sum[i] + found[i] * share);
        }
        sum
    };
    for tile in mesh([0; 3], model.size(), |cell| model.at(cell)) {
        // Nobody gets to see it from below.
        if tile.normal[1] < 0 && tile.cell[1] < 5 {
            continue;
        }
        let at = tile.corners.map(|corner| {
            let at = car.place(from_middle(corner.map(|n| n as f32)));
            [at.x, at.y, at.z]
        });
        if tile.material == GLASS {
            let shade = |i: usize| LIT.map(|n| (f32::from(n) * (0.8 + 0.05 * i as f32)) as u8);
            let shades = [0, 1, 2, 3].map(shade);
            let pane = meshes.push(Material::Pane, &tile, at, [[0.0; 2]; 4], shades);
            pane.lit_by([1.0; 4]);
            continue;
        }
        let lit = [0, 1, 2, 3].map(|i: usize| {
            let open = 0.64 + 0.12 * f32::from(tile.openness[i]);
            light(tile.corners[i], tile.normal).map(|channel| channel * open)
        });
        let shade = tile.material.map(|n| f32::from(n) / 255.0);
        let colors = lit.map(|light| std::array::from_fn(|i| to_color(shade[i] * light[i])));
        let painted = meshes.push(Material::Painted, &tile, at, [[0.0; 2]; 4], colors);
        painted.lit_by(lit.map(|light| light.iter().sum::<f32>() / 3.0));
    }
    meshes
}

/// Those that throw a shadow on a part of a level.
pub fn near(level: &Level, low: Cell, high: Cell) -> Vec<Car> {
    let is_near = |car: &&Car| {
        let [wide, long] = car.kind.size();
        let reach = wide.hypot(long) / 2.0 + SOFT;
        [0, 1, 2].into_iter().all(|axis| {
            let [low, high] = [low, high].map(|cell| cell[axis] as f32 * BLOCK_SIZE);
            (low - reach..=high + reach).contains(&car.at[axis])
        })
    };
    level.cars.iter().filter(is_near).copied().collect()
}

/// How much of the light gets to a place on the ground, from 0 to 1, between them and under them.
pub fn shade(cars: &[Car], [x, y, z]: [f32; 3]) -> f32 {
    let under = |car: &Car| {
        let to = Vec3::new(x, y, z) - car.at;
        if to.y.abs() > BLOCK_SIZE {
            return 1.0;
        }
        let [ahead, right] = car.axes();
        let [wide, long] = car.kind.size();
        let aside = (to.dot(right).abs() - wide / 2.0).max(0.0);
        let along = (to.dot(ahead).abs() - long / 2.0).max(0.0);
        let out = (aside.hypot(along) / SOFT).min(1.0);
        BELOW + (1.0 - BELOW) * out
    };
    cars.iter().map(under).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever shoots at what they see hits it, and nothing beside it: give or take two voxels,
    /// as the boxes have no slopes and wheels are round.
    #[test]
    fn a_car_looks_like_what_stops_shots() {
        for kind in CarKind::ALL {
            let models = load(kind).unwrap();
            let [wide, long] = kind.size();
            for model in &models {
                let [x, y, z] = model.size().map(|n| n as f32 * VOXEL);
                let is_as_large = (x - wide).abs() < 0.01 && (z - long).abs() < 0.01;
                assert!(is_as_large, "{kind:?}: {x} {y} {z}");
                let near = |at: [f32; 3], much: f32| {
                    kind.parts().iter().any(|(low, high)| {
                        (0..3).all(|i| (low[i] - much..=high[i] + much).contains(&at[i]))
                    })
                };
                let [sx, sy, sz] = model.size();
                let cells = (0..sx).flat_map(|x| (0..sy).map(move |y| (x, y)));
                for cell in cells.flat_map(|(x, y)| (0..sz).map(move |z| [x, y, z])) {
                    let middle = |i: usize| (cell[i] as f32 + 0.5) * VOXEL;
                    let at = [middle(0) - wide / 2.0, middle(1), middle(2) - long / 2.0];
                    let is_seen = model.at(cell).is_some();
                    assert!(!is_seen || near(at, 0.09), "{kind:?}: seen at {at:?}");
                    assert!(is_seen || !near(at, -0.17), "{kind:?}: nothing at {at:?}");
                }
            }
        }
    }
}
