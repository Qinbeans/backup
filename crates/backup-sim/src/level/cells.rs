//! Something for every cell of a level, in cubes. A cube that is the same all over takes hardly
//! any room, so a level can be very long and wide, and copies of it share what is the same.

use std::sync::Arc;

use super::Cell;

/// The edge of a cube, in cells, as a power of two.
const EDGE: i32 = 4;
pub const CUBE: i32 = 1 << EDGE;
const IN_IT: usize = 1 << (EDGE * 3);

#[derive(Clone, Debug)]
enum Cube<T> {
    Same(T),
    Mixed(Arc<[T; IN_IT]>),
}

#[derive(Clone, Debug)]
pub struct Cells<T> {
    size: Cell,
    /// How many cubes there are along each axis.
    cubes: Cell,
    all: Vec<Cube<T>>,
}

fn place([x, y, z]: Cell) -> usize {
    let most = CUBE - 1;
    ((y & most) << (EDGE * 2) | (z & most) << EDGE | (x & most)) as usize
}

impl<T: Copy + PartialEq> Cells<T> {
    pub fn filled(size: Cell, with: T) -> Self {
        let cubes = size.map(|n| (n + CUBE - 1) >> EDGE);
        let count = cubes.iter().map(|&n| n as usize).product();
        Self {
            size,
            cubes,
            all: vec![Cube::Same(with); count],
        }
    }

    pub fn size(&self) -> Cell {
        self.size
    }

    pub fn is_inside(&self, [x, y, z]: Cell) -> bool {
        let [sx, sy, sz] = self.size;
        (0..sx).contains(&x) && (0..sy).contains(&y) && (0..sz).contains(&z)
    }

    fn cube(&self, [x, y, z]: Cell) -> usize {
        let [wide, _, long] = self.cubes;
        (((y >> EDGE) * long + (z >> EDGE)) * wide + (x >> EDGE)) as usize
    }

    pub fn get(&self, cell: Cell) -> Option<T> {
        self.is_inside(cell)
            .then(|| match &self.all[self.cube(cell)] {
                Cube::Same(one) => *one,
                Cube::Mixed(all) => all[place(cell)],
            })
    }

    /// Returns whether the cell is inside.
    pub fn set(&mut self, cell: Cell, to: T) -> bool {
        if !self.is_inside(cell) {
            return false;
        }
        let i = self.cube(cell);
        match &mut self.all[i] {
            Cube::Same(one) if *one == to => {}
            Cube::Same(one) => {
                let mut all = [*one; IN_IT];
                all[place(cell)] = to;
                self.all[i] = Cube::Mixed(Arc::new(all));
            }
            Cube::Mixed(all) => Arc::make_mut(all)[place(cell)] = to,
        }
        true
    }

    /// Fill the cells from `low` up to, but not including, `high`. They have to be inside.
    pub fn fill(&mut self, low: Cell, high: Cell, with: T) {
        if (0..3).any(|axis| low[axis] >= high[axis]) {
            return;
        }
        let cubes = |axis: usize| (low[axis] >> EDGE)..=((high[axis] - 1) >> EDGE);
        for (y, z) in cubes(1).flat_map(|y| cubes(2).map(move |z| (y, z))) {
            for x in cubes(0) {
                let corner = [x, y, z].map(|n| n << EDGE);
                let from: Cell = std::array::from_fn(|i| low[i].max(corner[i]));
                let to: Cell = std::array::from_fn(|i| high[i].min(corner[i] + CUBE));
                // What is over the edge of the level does not count.
                let whole = |i: usize| to[i] == (corner[i] + CUBE).min(self.size[i]);
                if from == corner && (0..3).all(whole) {
                    let i = self.cube(corner);
                    self.all[i] = Cube::Same(with);
                    continue;
                }
                for y in from[1]..to[1] {
                    for z in from[2]..to[2] {
                        for x in from[0]..to[0] {
                            self.set([x, y, z], with);
                        }
                    }
                }
            }
        }
    }

    /// What is in the cube around a cell, if that is the same all over. It is nothing outside.
    pub fn same(&self, cell: Cell) -> Option<T> {
        match self
            .all
            .get(self.cube(cell))
            .filter(|_| self.is_inside(cell))?
        {
            Cube::Same(one) => Some(*one),
            Cube::Mixed(_) => None,
        }
    }

    /// The lowest cell of every cube, the end of it, and what is in it if that is the same all
    /// over.
    pub fn cubes(&self) -> impl Iterator<Item = (Cell, Cell, Option<T>)> + '_ {
        let [wide, high, long] = self.cubes;
        let corners = (0..high)
            .flat_map(move |y| (0..long).flat_map(move |z| (0..wide).map(move |x| [x, y, z])));
        corners.zip(&self.all).map(|(corner, cube)| {
            let low = corner.map(|n| n << EDGE);
            let end = std::array::from_fn(|i| (low[i] + CUBE).min(self.size[i]));
            let same = match cube {
                Cube::Same(one) => Some(*one),
                Cube::Mixed(_) => None,
            };
            (low, end, same)
        })
    }
}

impl<T: Copy + PartialEq> PartialEq for Cells<T> {
    fn eq(&self, other: &Self) -> bool {
        let is_same = |(one, other): (&Cube<T>, &Cube<T>)| match (one, other) {
            (Cube::Same(one), Cube::Same(other)) => one == other,
            (Cube::Mixed(one), Cube::Mixed(other)) => one == other,
            (Cube::Same(one), Cube::Mixed(all)) | (Cube::Mixed(all), Cube::Same(one)) => {
                all.iter().all(|other| one == other)
            }
        };
        self.size == other.size && self.all.iter().zip(&other.all).all(is_same)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::rng::Rng;

    /// Against a plain list of all cells.
    #[test]
    fn it_is_the_same_as_a_box_of_cells() {
        let size = [37, 20, 50];
        let mut cells = Cells::filled(size, 0u8);
        let mut plain = vec![0u8; 37 * 20 * 50];
        let at = |[x, y, z]: Cell| ((y * 50 + z) * 37 + x) as usize;
        let mut rng = Rng::new(1);
        for with in 1..40 {
            let two = size.map(|n| [0, 1].map(|_| rng.below(n as u32 + 1) as i32));
            let (low, high) = (two.map(|[a, b]| a.min(b)), two.map(|[a, b]| a.max(b)));
            cells.fill(low, high, with);
            for y in low[1]..high[1] {
                for z in low[2]..high[2] {
                    (low[0]..high[0]).for_each(|x| plain[at([x, y, z])] = with);
                }
            }
        }
        for y in 0..size[1] {
            for (z, x) in (0..size[2]).flat_map(|z| (0..size[0]).map(move |x| (z, x))) {
                assert_eq!(cells.get([x, y, z]), Some(plain[at([x, y, z])]));
            }
        }
        assert_eq!(cells.get([37, 0, 0]), None);
        assert!(!cells.set([0, -1, 0], 1));
        let counted: i32 = (cells.cubes())
            .map(|(low, end, _)| (0..3).map(|i| end[i] - low[i]).product::<i32>())
            .sum();
        assert_eq!(counted, 37 * 20 * 50);
    }

    #[test]
    fn a_cube_is_the_same_however_it_was_filled() {
        let mut one = Cells::filled([16; 3], 0u8);
        let mut other = one.clone();
        one.fill([0; 3], [16; 3], 5);
        for i in 0..IN_IT as i32 {
            other.set([i & 15, i >> 8, i >> 4 & 15], 5);
        }
        assert_eq!(one, other);
        other.set([3, 3, 3], 4);
        assert_ne!(one, other);
    }
}
