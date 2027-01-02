//! What things look like when they lie on the floor: their own models, as large as they are and on
//! their sides.

use anyhow::Result;
use backup_sim::level::Cell;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use crate::content::kit::Gun;
use crate::content::models;
use crate::menus::stash::Shown;
use crate::render::voxel::{Fit, MeshArrays, Model, VOXEL};
use crate::utils::rotation::Rotation;

/// How long the things are, in metres, whose voxels are not as large as those of guns: the longest
/// side of the model in each folder.
const LONG: [(&str, f32); 81] = [
    ("items/antenna", 0.6),
    ("items/assault_carrier", 0.58),
    ("items/assault_helmet", 0.3),
    ("items/backpack", 0.48),
    ("items/bandage", 0.07),
    ("items/breaker_plate", 0.52),
    ("items/bump_helmet", 0.26),
    ("items/car_battery", 0.26),
    ("items/carpathia_weather_page", 0.2),
    ("items/chest_rig", 0.42),
    ("items/combat_helmet", 0.28),
    ("items/cordless_drill", 0.24),
    ("items/dam_blueprint", 0.22),
    ("items/dark_gloves", 0.26),
    ("items/day_pack", 0.46),
    ("items/drawn_face", 0.22),
    ("items/expedition_pack", 0.93),
    ("items/factory_floor_plan", 0.22),
    ("items/familiar_face", 0.22),
    ("items/forest_walking_map", 0.2),
    ("items/fur_hat", 0.3),
    ("items/g5", 0.117),
    ("items/gn", 0.113),
    ("items/go", 0.114),
    ("items/gunner_coat", 0.8),
    ("items/gunner_helmet", 0.32),
    ("items/hard_hat", 0.3),
    ("items/heavy_helmet", 0.32),
    ("items/heavy_skirt", 0.46),
    ("items/heavy_sleeves", 0.36),
    ("items/heavy_suit", 0.8),
    ("items/helmet", 0.28),
    ("items/hiking_pack", 0.66),
    ("items/jaw_guard", 0.17),
    ("items/leather_apron", 0.75),
    ("items/level_ii_insert", 0.3),
    ("items/level_iii_plate", 0.3),
    ("items/level_iii_plus_plate", 0.3),
    ("items/level_iiia_insert", 0.3),
    ("items/level_iv_plate", 0.3),
    ("items/lockbox", 0.24),
    ("items/medkit", 0.22),
    ("items/mesh_mask", 0.17),
    ("items/mk11", 0.13),
    ("items/mk2", 0.111),
    ("items/mk67", 0.09),
    ("items/moor_letter_to_gran", 0.15),
    ("items/moor_range_card", 0.18),
    ("items/moor_relief_note", 0.18),
    ("items/moor_school_letter", 0.16),
    ("items/moor_shop_list", 0.18),
    ("items/moor_station_page", 0.17),
    ("items/nuts_and_bolts", 0.1),
    ("items/padded_jacket", 0.65),
    ("items/pickles", 0.24),
    ("items/plate_carrier", 0.46),
    ("items/quarry_haul_plan", 0.21),
    ("items/rifle_helmet", 0.29),
    ("items/rucksack", 0.68),
    ("items/scrap", 0.16),
    ("items/skull_mask", 0.22),
    ("items/slick_carrier", 0.5),
    ("items/sling_bag", 0.42),
    ("items/small_vest", 0.5),
    ("items/soft_skirt", 0.44),
    ("items/soft_sleeves", 0.34),
    ("items/soft_vest", 0.5),
    ("items/solenya_vest", 0.62),
    ("items/solenya_helmet", 0.29),
    ("items/steel_apron", 0.62),
    ("items/steel_mask", 0.21),
    ("items/strongbox", 0.34),
    ("items/tin", 0.14),
    ("items/venison", 0.34),
    ("items/vest", 0.5),
    ("items/welding_mask", 0.28),
    ("items/welding_rods", 0.35),
    ("items/wiring", 0.3),
    ("items/work_gloves", 0.26),
    ("items/wrench", 0.26),
    ("weapons/breakers_hammer", 0.94),
];
/// The edge of the voxels that rounds are modelled in, in metres, and that of shells.
const ROUND: f32 = 0.0005;
const SHELL: f32 = 0.00065;
/// That of the rounds of launchers.
const BIG: f32 = 0.001;

/// How long a model may be until its voxels are taken together, two by two. More of them than
/// there are pixels would only flicker.
const FINE: i32 = 40;
/// Whatever is not much higher than it is wide stands as it is, such as a helmet: up to so many
/// times.
const SQUAT: f32 = 1.25;
/// The most rounds that are seen of a heap, how many lie in a row, and the voxels between them.
const MOST_ROUNDS: u16 = 12;
const ROW: u16 = 4;
const APART: i32 = 2;

/// What a thing looks like. All that are equal share a mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Look {
    /// With what is on it, and the folder of the magazine in it.
    Thing(Gun, Option<&'static str>),
    /// By its folder.
    Magazine(String),
    /// Loose rounds, by their folder, and how many are seen.
    Rounds(String, u8),
}

/// A model as it lies there, with its underside at 0.
pub struct Laid {
    model: Model,
    /// The edge of its voxels, in metres.
    voxel: f32,
}

impl Look {
    /// Of `count` of a thing that is shown so.
    pub fn new(shown: Shown, count: u16) -> Self {
        match shown {
            Shown::Model(gun, magazine) => Self::Thing(gun, magazine),
            Shown::Still(folder, _) if folder.starts_with("ammo/") => {
                Self::Rounds(folder, count.clamp(1, MOST_ROUNDS) as u8)
            }
            Shown::Still(folder, _) => Self::Magazine(folder),
        }
    }

    /// Its model, and the edge of a voxel of that in metres.
    fn model(&self) -> Result<(Model, f32)> {
        Ok(match self {
            Self::Magazine(folder) => (models::solid(folder)?, VOXEL),
            Self::Rounds(folder, _) => {
                let voxel = match folder {
                    folder if is_shell(folder) => SHELL,
                    folder if is_big(folder) => BIG,
                    _ => ROUND,
                };
                (models::solid(folder)?, voxel)
            }
            Self::Thing(gun, magazine) => {
                // Without what is empty around it, as where a part is missing.
                let model = turned(&models::with_fitted(gun, *magazine)?, Rotation::NONE);
                let long = LONG.iter().find(|(folder, _)| *folder == gun.folder);
                let Some((_, long)) = long else {
                    return Ok((model, VOXEL));
                };
                let longest = model.size().into_iter().max().unwrap_or(1).max(1);
                (model, long / longest as f32)
            }
        })
    }

    /// How wide, high and long it is there, in metres.
    pub fn size(&self) -> Result<[f32; 3]> {
        let (model, voxel) = self.model()?;
        if let Self::Rounds(_, many) = self {
            // Those are few voxels.
            return Ok(heap(&model, voxel, *many).size());
        }
        let size = model.size();
        let turned = match up(size) {
            0 => [size[1], size[0], size[2]],
            1 => size,
            _ => [size[1], size[2], size[0]],
        };
        Ok(turned.map(|n| n as f32 * voxel))
    }

    /// Its model as it lies there. That takes a while.
    pub fn laid(&self) -> Result<Laid> {
        let (model, voxel) = self.model()?;
        Ok(match self {
            Self::Rounds(_, many) => heap(&model, voxel, *many),
            _ => laid(&model, voxel),
        })
    }
}

impl Laid {
    /// In metres.
    pub fn size(&self) -> [f32; 3] {
        self.model.size().map(|n| n as f32 * self.voxel)
    }

    /// Around the middle of its underside, in a single mesh.
    pub fn arrays(&self) -> MeshArrays {
        let mut by = 1;
        loop {
            let model = match by {
                1 => self.model.clone(),
                // Seen from above, which it lies with its side to.
                _ => coarser_from_above(&self.model, by),
            };
            let [wide, _, long] = model.size().map(|n| n as f32 / 2.0);
            let voxel = self.voxel * by as f32;
            let mut parts = model.whole(voxel, [wide, 0.0, long]);
            by += 1;
            if parts.len() < 2 {
                return parts.pop().unwrap_or_default();
            }
        }
    }
}

fn is_shell(folder: &str) -> bool {
    let shells = ["00_buck", "no_4_buck", "slug", "flechette"];
    shells.iter().any(|name| folder.ends_with(name))
}

fn is_big(folder: &str) -> bool {
    ["ammo/40mm", "ammo/35mm"]
        .iter()
        .any(|start| folder.starts_with(start))
}

/// Along which of its sides something is upright once it lies on the floor: along the shortest.
fn up([x, y, z]: Cell) -> usize {
    if y as f32 <= x.min(z) as f32 * SQUAT {
        1
    } else if x <= z {
        0
    } else {
        2
    }
}

/// Turn all of a model by quarters.
fn turned(model: &Model, by: Rotation) -> Model {
    let turn = |[x, y, z]: [f32; 3]| {
        let at = by.turn(Vec3::new(x, y, z));
        [at.x, at.y, at.z]
    };
    model.moved([0; 3], turn).0
}

/// From its right side up to its upper side up.
fn on_its_side() -> Rotation {
    Rotation::about(2, 90.0)
}

fn coarser_from_above(model: &Model, by: i32) -> Model {
    let side = turned(model, on_its_side().back());
    turned(&side.coarser(by, Fit::Sideways), on_its_side())
}

fn laid(model: &Model, voxel: f32) -> Laid {
    // Whatever comes up is to the right at first, as models are taken together from there.
    let mut side = match up(model.size()) {
        0 => model.clone(),
        1 => turned(model, Rotation::about(2, -90.0)),
        // Its front.
        _ => turned(model, Rotation::about(1, -90.0)),
    };
    let mut voxel = voxel;
    if side.size().into_iter().max() > Some(FINE) {
        side = side.coarser(2, Fit::Sideways);
        voxel *= 2.0;
    }
    Laid {
        model: turned(&side, on_its_side()),
        voxel,
    }
}

/// So many of a round beside each other, a little out of line.
fn heap(round: &Model, voxel: f32, many: u8) -> Laid {
    let by = (VOXEL / voxel).round().max(1.0) as i32;
    // They are hollow, and seen from the side.
    let round = round.coarser(by, Fit::Sideways);
    let [wide, high, long] = round.size();
    let across = turned(&round, Rotation::about(1, 90.0));
    let mut rng = Rng::new(u64::from(many));
    let mut jitter = |most: i32| rng.below(most as u32 + 1) as i32;
    let (many, row) = (i32::from(many), i32::from(ROW));
    // Every other row lies across, so that it looks poured out and not laid out.
    let mut placed: Vec<(bool, Cell)> = Vec::new();
    let mut down = 0;
    for i in 0..many {
        let (at, is_across) = (i % row, i / row % 2 == 1);
        if at == 0 && i > 0 {
            down += APART
                + if is_across {
                    long + 2
                } else {
                    (wide + APART) * 2 + 1
                };
        }
        placed.push(match is_across {
            false => (false, [at * (wide + APART + 1), 0, down + jitter(2)]),
            true => {
                let (x, z) = (at % 2 * (long + APART), at / 2 * (wide + APART));
                (true, [x + jitter(2), 0, down + z + jitter(1)])
            }
        });
    }
    let models = || {
        let placed = placed.iter();
        placed.map(|(is_across, low)| (if *is_across { &across } else { &round }, *low))
    };
    let end = |i: usize| {
        models()
            .map(move |(model, low)| low[i] + model.size()[i])
            .max()
    };
    let size = [end(0), Some(high), end(2)].map(|n| n.unwrap_or(1));
    Laid {
        model: Model::together(size, models()),
        voxel: voxel * by as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::placeholders;
    use crate::render::voxel::VOXEL;

    fn looks() -> impl Iterator<Item = (&'static str, Look)> {
        let all = placeholders::tagged().unwrap().into_iter();
        all.map(|(kind, _)| {
            let shown = Shown::new_of(kind);
            let shown = shown.unwrap_or_else(|| panic!("{kind} has no model to lie there with"));
            (kind, Look::new(shown, 30))
        })
    }

    #[test]
    fn everything_has_a_model_and_is_as_large_as_it_says() {
        let mut count = 0;
        for (kind, look) in looks() {
            let laid = look.laid().unwrap();
            let (said, size) = (look.size().unwrap(), laid.size());
            for i in 0..3 {
                let off = (said[i] - size[i]).abs();
                assert!(off <= laid.voxel + 1e-4, "{kind}: {said:?} {size:?}");
            }
            let arrays = laid.arrays();
            assert!(!arrays.is_full() && !arrays.indices.is_empty(), "{kind}");
            let ends = |i: usize| {
                let along = arrays.vertices.iter().skip(i).step_by(3);
                along.fold((f32::MAX, f32::MIN), |(low, high), at| {
                    (low.min(*at), high.max(*at))
                })
            };
            assert!(
                ends(1).0.abs() < 0.021,
                "{kind} is not on the floor: {:?}",
                ends(1)
            );
            for i in [0, 2] {
                let (low, high) = ends(i);
                assert!(
                    (low + high).abs() < 0.05,
                    "{kind} is beside its middle: {low} {high}"
                );
            }
            count += 1;
        }
        assert!(count > 100, "{count}");
    }

    /// From a trigger to a rifle, and nothing on its edge.
    #[test]
    fn things_are_as_large_as_in_life_and_lie_flat() {
        for (kind, look) in looks() {
            let [wide, high, long] = look.size().unwrap();
            assert!(
                wide.max(long) < 1.15 && wide.max(long) > 0.012,
                "{kind}: {wide} {long}"
            );
            assert!(
                high <= wide.min(long) * SQUAT + 0.01,
                "{kind}: {wide} {high} {long}"
            );
            // As many tiles as it has say how large it is, about.
            let tiles = placeholders::size(kind);
            let tiles = f32::from(tiles.wide.max(tiles.high));
            assert!(wide.max(long) < tiles * 0.35 + 0.1, "{kind}: {wide} {long}");
        }
        let long = |kind: &str| {
            let (_, look) = looks().find(|(own, _)| own.ends_with(kind)).unwrap();
            let [wide, _, long] = look.size().unwrap();
            wide.max(long)
        };
        assert!((long(":smg9") - 242.0 * VOXEL).abs() < 0.001);
        assert!((long(":helmet") - 0.28).abs() < 0.001);
    }

    /// Whoever adds something that is neither on a gun nor in it has to say how long it is.
    #[test]
    fn nothing_is_as_small_as_its_voxels_by_mistake() {
        let catalogue = placeholders::catalogue().unwrap();
        for (kind, look) in looks() {
            let Look::Thing(gun, _) = &look else { continue };
            let is_part = {
                let item = catalogue.new_item(kind);
                let is_armour = placeholders::armour(kind).is_some();
                catalogue.is_fitted(&item) && !is_armour
            };
            let is_known = LONG.iter().any(|(folder, _)| *folder == gun.folder);
            let is_gun = placeholders::is_gun(kind);
            assert_eq!(is_known, !is_part && !is_gun, "{kind}");
        }
    }

    #[test]
    fn a_gun_lies_with_its_right_side_up() {
        let mut model = Model::empty([2, 6, 9]);
        let [red, blue] = [[200, 0, 0], [0, 0, 200]];
        let one = |shade| {
            let mut one = Model::empty([1; 3]);
            one = Model::together([1; 3], [(&one, [0; 3])]);
            one.paint([0; 3], shade);
            one
        };
        let (left, right) = (one(red), one(blue));
        for (y, z) in (0..6).flat_map(|y| (0..9).map(move |z| (y, z))) {
            let both = [(&model, [0; 3]), (&left, [0, y, z]), (&right, [1, y, z])];
            model = Model::together([2, 6, 9], both);
        }
        let laid = laid(&model, 1.0);
        assert_eq!(laid.model.size(), [6, 2, 9]);
        assert_eq!(laid.model.at([3, 1, 4]), Some(blue), "above");
        assert_eq!(laid.model.at([3, 0, 4]), Some(red), "below");
    }

    #[test]
    fn a_few_rounds_are_a_smaller_heap() {
        let rounds = |count| {
            let shown = Shown::Still("ammo/9mm".into(), None);
            Look::new(shown, count).size().unwrap()
        };
        let area = |[wide, _, long]: [f32; 3]| wide * long;
        assert!(area(rounds(1)) < area(rounds(3)) && area(rounds(3)) < area(rounds(12)));
        assert_eq!(rounds(12), rounds(60), "no more are seen");
        // All of each is there, though they are hollow.
        let look = Look::Rounds("ammo/300_blk_subsonic".into(), 1);
        let one = look.laid().unwrap().model;
        let [wide, high, long] = one.size();
        for z in 1..long - 1 {
            let cells = (0..wide).flat_map(|x| (0..high).map(move |y| [x, y, z]));
            assert!(
                cells.filter(|cell| one.at(*cell).is_some()).count() >= 4,
                "{z}"
            );
        }
    }
}
