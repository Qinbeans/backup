//! Models from the voxel editor, in MagicaVoxel's `.vox` files.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use backup_sim::level::Cell;

use super::{MeshArrays, Shade, mesh, shaded};

/// How many tiles a mesh can hold.
const MOST_TILES: usize = 1 << 14;

/// What has to stay within the size a picture has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    /// All of it, however it turns around the vertical, when it is drawn this much higher
    /// for being further away.
    Turning { lean: f32 },
    /// Its side.
    Sideways,
}

/// Voxels with x to the right, y up, and the front towards -z, like everything else here.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    size: Cell,
    voxels: Vec<Option<Shade>>,
}

impl Model {
    pub fn empty(size: Cell) -> Self {
        let count = size.iter().product::<i32>() as usize;
        Self {
            size,
            voxels: vec![None; count],
        }
    }

    fn index(&self, cell: Cell) -> Option<usize> {
        let inside = (0..3).all(|i| (0..self.size[i]).contains(&cell[i]));
        let [x, y, z] = cell;
        inside.then(|| (x + self.size[0] * (y + self.size[1] * z)) as usize)
    }

    pub fn at(&self, cell: Cell) -> Option<Shade> {
        self.voxels[self.index(cell)?]
    }

    pub fn size(&self) -> Cell {
        self.size
    }

    /// Whether the two share a voxel, when this one begins at `at` of the other.
    pub fn meets(&self, other: &Self, at: Cell) -> bool {
        // Only where both of them are at all.
        let low = at.map(|by| (-by).max(0));
        let high: Cell = std::array::from_fn(|i| self.size[i].min(other.size[i] - at[i]));
        (low[0]..high[0]).any(|x| {
            (low[1]..high[1]).any(|y| {
                (low[2]..high[2]).any(|z| {
                    let there = [x + at[0], y + at[1], z + at[2]];
                    self.at([x, y, z]).is_some() && other.at(there).is_some()
                })
            })
        })
    }

    /// Read all the models in a file.
    pub fn read(file: &[u8]) -> Result<Vec<Self>> {
        ensure!(file.starts_with(b"VOX "), "not a .vox file");
        let (mut size, mut models, mut palette) = (None, Vec::new(), None);
        // After the version comes MAIN, which holds the others.
        let mut rest = file.get(20..).context("the file is cut short")?;
        while !rest.is_empty() {
            let head = rest.get(..12).context("a chunk is cut short")?;
            let length = number(&head[4..])? as usize;
            let end = length.checked_add(12).context("a chunk is too long")?;
            let body = rest.get(12..end).context("a chunk is cut short")?;
            match &head[..4] {
                b"SIZE" => size = Some([number(body)?, number(&body[4..])?, number(&body[8..])?]),
                b"XYZI" => {
                    // Its size came just before.
                    let size = size.take().context("a model has no size")?;
                    models.push((size, body.get(4..).context("a chunk is cut short")?));
                }
                b"RGBA" => palette = Some(body),
                _ => {}
            }
            rest = &rest[end..];
        }
        let palette = palette.context("the colours are missing")?;
        ensure!(!models.is_empty(), "there is no model in the file");
        let models = models.into_iter();
        models
            .map(|(size, voxels)| Self::of(size, voxels, palette))
            .collect()
    }

    fn of([wide, long, high]: [u32; 3], voxels: &[u8], palette: &[u8]) -> Result<Self> {
        ensure!(
            [wide, long, high].iter().all(|n| (1..=256).contains(n)),
            "a model of {wide} x {long} x {high} voxels"
        );
        // There z is up and the front is +y. Turned over, not swapped, or it is mirrored.
        let mut model = Self::empty([wide, high, long].map(|n| n as i32));
        for voxel in voxels.chunks_exact(4) {
            let [x, y, z, color] = [0, 1, 2, 3].map(|i| voxel[i]);
            let cell = [i32::from(x), i32::from(z), long as i32 - 1 - i32::from(y)];
            let index = model.index(cell).context("a voxel lies outside")?;
            // Colours count from 1.
            let color = usize::from(color).wrapping_sub(1);
            let mut colors = palette.chunks_exact(4);
            let shade = colors.nth(color).context("a voxel has no colour")?;
            model.voxels[index] = Some([shade[0], shade[1], shade[2]]);
        }
        Ok(model)
    }

    /// Several in one of this size, each with its first voxel at a place in it. Later ones
    /// replace earlier ones where they meet.
    pub fn together<'a>(size: Cell, models: impl IntoIterator<Item = (&'a Self, Cell)>) -> Self {
        let mut all = Self::empty(size);
        for (model, low) in models {
            let [wide, high, _] = model.size;
            for (i, shade) in (0..).zip(&model.voxels) {
                let cell = [i % wide, i / wide % high, i / wide / high];
                let index = all.index(std::array::from_fn(|i| low[i] + cell[i]));
                if let (Some(index), Some(shade)) = (index, shade) {
                    all.voxels[index] = Some(*shade);
                }
            }
        }
        all
    }

    /// Put a voxel somewhere. Nothing happens outside of it.
    pub fn paint(&mut self, cell: Cell, shade: Shade) {
        if let Some(index) = self.index(cell) {
            self.voxels[index] = Some(shade);
        }
    }

    /// Left and right changed over.
    pub fn mirrored(&self) -> Self {
        let mut model = self.clone();
        if let Ok(wide @ 1..) = usize::try_from(self.size[0]) {
            model.voxels.chunks_exact_mut(wide).for_each(<[_]>::reverse);
        }
        model
    }

    /// The same with every voxel somewhere else, by where its middle goes, and where its lowest
    /// corner is then. Only for quarter turns, or some would fall together.
    pub fn moved(&self, at: Cell, put: impl Fn([f32; 3]) -> [f32; 3]) -> (Self, Cell) {
        let [wide, high, long] = self.size;
        let cells = (0..long).flat_map(|z| (0..high).map(move |y| (y, z)));
        let cells = cells.flat_map(|(y, z)| (0..wide).map(move |x| [x, y, z]));
        let there: Vec<(Cell, Shade)> = cells
            .filter_map(|cell| {
                let middle = std::array::from_fn(|i| (at[i] + cell[i]) as f32 + 0.5);
                Some((put(middle).map(|n| n.floor() as i32), self.at(cell)?))
            })
            .collect();
        let end = |i: usize| there.iter().map(move |(cell, _)| cell[i]);
        let low: Cell = std::array::from_fn(|i| end(i).min().unwrap_or(0));
        let size = std::array::from_fn(|i| end(i).max().map_or(0, |high| high - low[i] + 1));
        let mut model = Self::empty(size);
        for (cell, shade) in there {
            if let Some(index) = model.index(std::array::from_fn(|i| cell[i] - low[i])) {
                model.voxels[index] = Some(shade);
            }
        }
        (model, low)
    }

    /// The same with nothing where this colour was.
    pub fn without(&self, shade: Shade) -> Self {
        let mut model = self.clone();
        for voxel in &mut model.voxels {
            *voxel = voxel.filter(|found| *found != shade);
        }
        model
    }

    /// The same with other colours in place of these.
    pub fn recoloured(&self, colours: &BTreeMap<Shade, Shade>) -> Self {
        let mut model = self.clone();
        for shade in model.voxels.iter_mut().flatten() {
            *shade = colours.get(shade).copied().unwrap_or(*shade);
        }
        model
    }

    /// The same with nothing where the other one has something. That one's first voxel is at `low`
    /// in this one.
    pub fn outside(&self, other: &Self, low: Cell) -> Self {
        let mut model = self.clone();
        let [wide, high, _] = self.size;
        for (i, voxel) in (0..).zip(&mut model.voxels) {
            let cell = [i % wide, i / wide % high, i / wide / high];
            let there = std::array::from_fn(|i| cell[i] - low[i]);
            *voxel = voxel.filter(|_| other.at(there).is_none());
        }
        model
    }

    /// Every colour in it.
    pub fn shades(&self) -> std::collections::BTreeSet<Shade> {
        self.voxels.iter().flatten().copied().collect()
    }

    /// The same in voxels `by` times as large, each of the commonest colour in it. `fit` is how it
    /// will be seen.
    pub fn coarser(&self, by: i32, fit: Fit) -> Self {
        let mut model = Self::empty(self.size.map(|n| (n + by - 1) / by));
        for index in 0..model.voxels.len() {
            let i = index as i32;
            let [wide, high, _] = model.size;
            let low = [i % wide, i / wide % high, i / wide / high].map(|n| n * by);
            let mut shades: BTreeMap<Shade, i32> = BTreeMap::new();
            let mut outline = vec![false; by.pow(2) as usize];
            for n in 0..by.pow(3) {
                let away = [n % by, n / by % by, n / by / by];
                if let Some(shade) = self.at(std::array::from_fn(|i| low[i] + away[i])) {
                    *shades.entry(shade).or_default() += 1;
                    outline[(n / by) as usize] = true;
                }
            }
            // Thin parts, such as sights, have to survive.
            // From the side it does not matter how deep they are.
            let covered = outline.into_iter().filter(|seen| *seen).count() as i32;
            let enough = shades.values().sum::<i32>() * 4 >= by.pow(3)
                || (matches!(fit, Fit::Sideways) && covered * 2 >= by.pow(2));
            let commonest = shades.into_iter().max_by_key(|&(_, count)| count);
            model.voxels[index] = commonest.filter(|_| enough).map(|(shade, _)| shade);
        }
        model
    }

    /// All of it, in as many meshes as it takes. `origin`, in voxels, ends up at the origin.
    pub fn whole(&self, voxel: f32, origin: [f32; 3]) -> Vec<MeshArrays> {
        let tiles = mesh([0; 3], self.size, |cell| self.at(cell));
        let parts = tiles.chunks(MOST_TILES);
        parts
            .map(|part| shaded(part.iter().cloned(), voxel, origin))
            .collect()
    }

    /// A mesh around the origin that stays within half a width and half a height, in
    /// metres, with at most `most` voxels along its length.
    pub fn arrays(&self, [wide, high]: [f32; 2], fit: Fit, most: i32) -> MeshArrays {
        let longest = self.size.into_iter().max().unwrap_or(1);
        let mut by = (longest + most - 1) / most;
        loop {
            let model = if by > 1 {
                self.coarser(by, fit)
            } else {
                self.clone()
            };
            let tiles = mesh([0; 3], model.size, |cell| model.at(cell));
            by += 1;
            if tiles.len() > MOST_TILES {
                continue;
            }
            let centre = model.size.map(|n| n as f32 / 2.0);
            let [right, up, back] = centre;
            let (across, up) = match fit {
                Fit::Turning { lean } => {
                    let around = right.hypot(back);
                    (around, up + lean * around)
                }
                Fit::Sideways => (back, up),
            };
            let voxel = (wide / across).min(high / up);
            return shaded(tiles, voxel, centre);
        }
    }
}

fn number(bytes: &[u8]) -> Result<u32> {
    let bytes = bytes.first_chunk().context("a number is cut short")?;
    Ok(u32::from_le_bytes(*bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(size: [u32; 3], voxels: &[[u8; 4]]) -> Vec<u8> {
        let chunk = |name: &[u8; 4], body: Vec<u8>| {
            let length = (body.len() as u32).to_le_bytes();
            [name.to_vec(), length.to_vec(), vec![0; 4], body].concat()
        };
        let count = (voxels.len() as u32).to_le_bytes().to_vec();
        let palette = (0..=255u8).flat_map(|i| [i, 0, 0, 255]).collect();
        [
            b"VOX \x96\0\0\0MAIN\0\0\0\0\0\0\0\0".to_vec(),
            chunk(
                b"SIZE",
                size.into_iter().flat_map(u32::to_le_bytes).collect(),
            ),
            chunk(b"XYZI", [count, voxels.as_flattened().to_vec()].concat()),
            chunk(b"RGBA", palette),
        ]
        .concat()
    }

    fn read(file: &[u8]) -> Model {
        Model::read(file).unwrap().remove(0)
    }

    /// Lopsided on purpose. In the editor the front is +y, up is +z, and so +x is right.
    #[test]
    fn nothing_is_mirrored() {
        let model = read(&file([3, 5, 4], &[[2, 4, 3, 1], [0, 0, 0, 8]]));
        assert_eq!(model.size, [3, 4, 5]);
        assert_eq!(model.at([2, 3, 0]), Some([0, 0, 0]), "right, top, front");
        assert_eq!(model.at([0, 0, 4]), Some([7, 0, 0]), "left, bottom, back");
        assert_eq!(model.voxels.iter().flatten().count(), 2);
    }

    #[test]
    fn a_mirror_changes_left_and_right_only() {
        let model = read(&file([3, 5, 4], &[[2, 4, 3, 1], [0, 0, 0, 8]])).mirrored();
        assert_eq!(model.at([0, 3, 0]), Some([0, 0, 0]));
        assert_eq!(model.at([2, 0, 4]), Some([7, 0, 0]));
        assert_eq!(model.voxels.iter().flatten().count(), 2);
    }

    #[test]
    fn broken_files_are_errors() {
        let good = file([1, 1, 1], &[[0, 0, 0, 1]]);
        assert!(Model::read(&good).is_ok());
        for length in 0..good.len() {
            assert!(
                Model::read(&good[..length]).is_err() || length > good.len() - 1020,
                "{length}"
            );
        }
        assert!(Model::read(&file([1, 1, 1], &[[1, 0, 0, 1]])).is_err());
    }

    #[test]
    fn coarser_keeps_the_commonest_colour() {
        let voxels = [[0, 0, 0, 5], [1, 0, 0, 9], [0, 1, 0, 9], [2, 0, 0, 5]];
        let model = read(&file([4, 2, 2], &voxels)).coarser(2, Fit::Turning { lean: 0.0 });
        assert_eq!(model.size, [2, 1, 1]);
        assert_eq!(model.at([0; 3]), Some([8, 0, 0]));
        assert_eq!(model.at([1, 0, 0]), None, "too little of it");
    }
}
