//! Which voxel of a gun belongs to which of its places, so that a part can be clicked anywhere.

use std::sync::Arc;

use anyhow::Result;
use backup_sim::level::Cell;

use super::{Piece, Shape};
use crate::content::kit::Gun;
use crate::render::voxel::{Model, Shade};

/// Nothing is there, or only the gun itself.
const NOTHING: u8 = 0;
const ITSELF: u8 = 1;

/// What a gun with everything on it is made of. It is cheap to copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Whose {
    pub size: Cell,
    places: Vec<String>,
    /// For each cell one of the above, or two more than the number of a place.
    cells: Arc<[u8]>,
}

impl Whose {
    pub fn of(gun: &Gun, shape: &Shape) -> Self {
        let places: Vec<String> = gun.fitted.keys().cloned().collect();
        // A magazine is on nothing's list, but is a piece of the gun.
        let places: Vec<_> = places.into_iter().chain([super::MAGAZINE.into()]).collect();
        let is_from = |name: &str, folder: &str| {
            let rest = name.strip_prefix(folder);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        let is_at = |piece: &Piece, place: &str| {
            let folder = gun.fitted.get(place);
            let by_name = || folder.is_some_and(|folder| is_from(&piece.name, folder));
            // The same thing can be at two places.
            let known = piece
                .place
                .as_deref()
                .filter(|at| gun.fitted.contains_key(*at));
            piece.name == place || known.map_or_else(by_name, |at| at == place)
        };
        let place_of = |piece: &Piece| {
            // What is on a part belongs to it, unless it is one itself.
            let mut on = std::iter::successors(Some(piece), |one| shape.pieces.get(one.parent?));
            let place = on.find_map(|one| places.iter().position(|place| is_at(one, place)));
            place.map_or(ITSELF, |place| place as u8 + 2)
        };
        let [wide, deep, high] = shape.size;
        let mut cells = vec![NOTHING; (wide * deep * high) as usize];
        for piece in &shape.pieces {
            let own = place_of(piece);
            let [a, b, c] = piece.model.size();
            for (z, y, x) in (0..c).flat_map(|z| {
                let rows = (0..b).map(move |y| (z, y));
                rows.flat_map(move |(z, y)| (0..a).map(move |x| (z, y, x)))
            }) {
                if piece.model.at([x, y, z]).is_none() {
                    continue;
                }
                let at = [piece.at[0] + x, piece.at[1] + y, piece.at[2] + z];
                if let Some(cell) = index(shape.size, at) {
                    cells[cell] = own;
                }
            }
        }
        Self {
            size: shape.size,
            places,
            cells: cells.into(),
        }
    }

    /// Give every voxel of a place another colour, in a model of the same gun.
    pub fn colour(&self, model: &mut Model, place: &str, to: impl Fn(Shade) -> Shade) {
        let Some(place) = self.places.iter().position(|own| own == place) else {
            return;
        };
        if model.size() != self.size {
            return;
        }
        let [wide, high, _] = self.size;
        for (i, _) in (0..)
            .zip(self.cells.iter())
            .filter(|(_, cell)| usize::from(**cell) == place + 2)
        {
            let at = [i % wide, i / wide % high, i / wide / high];
            if let Some(shade) = model.at(at) {
                model.paint(at, to(shade));
            }
        }
    }

    /// The place of the first voxel on a line, or `Some(None)` if it is one of the gun itself. The
    /// line is in voxels from the middle, and begins outside.
    pub fn first_on(&self, from: [f32; 3], along: [f32; 3]) -> Option<Option<&str>> {
        let long = along.iter().map(|n| n * n).sum::<f32>().sqrt();
        let along = along.map(|n| n / long);
        // From where it is nearest to the middle, half of the model either way is enough.
        let nearest = -(0..3).map(|i| from[i] * along[i]).sum::<f32>();
        let half = self.size.map(|n| (n * n) as f32).iter().sum::<f32>().sqrt() / 2.0;
        let steps = (half * 4.0) as usize;
        let first = (0..=steps).find_map(|step| {
            let far = nearest - half + step as f32 / 2.0;
            let at = std::array::from_fn(|i| {
                (from[i] + along[i] * far + self.size[i] as f32 / 2.0).floor() as i32
            });
            let cell = self.cells[index(self.size, at)?];
            (cell != NOTHING).then_some(cell)
        })?;
        let place = usize::from(first).checked_sub(2);
        Some(place.and_then(|at| self.places.get(at)).map(String::as_str))
    }
}

fn index(size: Cell, at: Cell) -> Option<usize> {
    let is_inside = (0..3).all(|i| (0..size[i]).contains(&at[i]));
    is_inside.then(|| (at[0] + size[0] * (at[1] + size[1] * at[2])) as usize)
}

/// Which voxels belong to what, for a gun with everything that is on it and this magazine.
pub fn whose(gun: &Gun, magazine: Option<&str>) -> Result<Whose> {
    Ok(Whose::of(gun, &super::with_magazine(gun, magazine)?))
}
