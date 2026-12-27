//! Finds the visible faces of voxels, and gives each a tile of its own.
//!
//! Faces are deliberately not merged. Every corner is on the grid, and so is a corner of
//! all the tiles that meet there: snapped to pixels, they all move together. A merged
//! face would have neighbours whose corners lie in the middle of its edge, and cracks
//! would open there. Small tiles also keep textures from swimming too far.

use backup_sim::level::Cell;

/// One visible face of one voxel.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile<M> {
    pub cell: Cell,
    pub material: M,
    /// On the voxel grid, anticlockwise seen from outside.
    pub corners: [Cell; 4],
    pub normal: Cell,
    /// How open each corner is, from 0, deep in a corner, to 3.
    pub openness: [u8; 4],
}

/// The tiles of the voxels from `low` up to, but not including, `high`. `at` gives a
/// voxel's material, or none for air, and is also asked about the cells around those.
pub fn mesh<M>(low: Cell, high: Cell, at: impl Fn(Cell) -> Option<M>) -> Vec<Tile<M>> {
    let mut tiles = Vec::new();
    for y in low[1]..high[1] {
        for z in low[2]..high[2] {
            for x in low[0]..high[0] {
                let cell = [x, y, z];
                for (axis, sign) in [(0, 1), (0, -1), (1, 1), (1, -1), (2, 1), (2, -1)] {
                    let mut outside = cell;
                    outside[axis] += sign;
                    if at(outside).is_some() {
                        continue;
                    }
                    let Some(material) = at(cell) else { break };
                    tiles.push(tile(cell, material, axis, sign, |c| at(c).is_some()));
                }
            }
        }
    }
    tiles
}

fn tile<M>(
    cell: Cell,
    material: M,
    axis: usize,
    sign: i32,
    solid: impl Fn(Cell) -> bool,
) -> Tile<M> {
    // In this order the two axes along the face turn anticlockwise around `axis`.
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut around = [(0, 0), (1, 0), (1, 1), (0, 1)];
    if sign < 0 {
        around.reverse();
    }
    let mut normal = [0; 3];
    normal[axis] = sign;
    let corners = around.map(|(du, dv)| {
        let mut corner = cell;
        corner[axis] += i32::from(sign > 0);
        corner[u] += du;
        corner[v] += dv;
        corner
    });
    let openness = around.map(|(du, dv)| {
        let beside = |along_u: i32, along_v: i32| {
            let mut c = cell;
            c[axis] += sign;
            c[u] += along_u * (du * 2 - 1);
            c[v] += along_v * (dv * 2 - 1);
            solid(c)
        };
        match (beside(1, 0), beside(0, 1)) {
            (true, true) => 0,
            (a, b) => 3 - u8::from(a) - u8::from(b) - u8::from(beside(1, 1)),
        }
    });
    Tile {
        cell,
        material,
        corners,
        normal,
        openness,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use backup_sim::level::rooms::test_room;

    use super::*;

    #[test]
    fn a_voxel_has_six_sides_facing_out() {
        let tiles = mesh([0; 3], [1; 3], |c| (c == [0; 3]).then_some(()));
        assert_eq!(tiles.len(), 6);
        for tile in tiles {
            let [a, b, c, _] = tile.corners;
            let edge = |from: Cell, to: Cell| -> Cell { std::array::from_fn(|i| to[i] - from[i]) };
            let (p, q) = (edge(a, b), edge(b, c));
            let cross = [
                p[1] * q[2] - p[2] * q[1],
                p[2] * q[0] - p[0] * q[2],
                p[0] * q[1] - p[1] * q[0],
            ];
            assert_eq!(cross, tile.normal);
            assert_eq!(tile.openness, [3; 4]);
        }
    }

    #[test]
    fn left_stays_left() {
        // Lopsided: a second voxel to the right (+x), and nothing mirrors it.
        let tiles = mesh([0; 3], [2, 1, 1], |c| (c == [1, 0, 0]).then_some(()));
        assert!(tiles.iter().flat_map(|t| t.corners).all(|c| c[0] >= 1));
    }

    /// Why no crack can open: walking around the room along the edges of its tiles,
    /// every edge is met by tiles that have the whole of it, an even number of times.
    #[test]
    fn tiles_share_whole_edges() {
        let level = test_room(1);
        let tiles = mesh([0; 3], level.size(), |c| {
            let block = level.block(c);
            block.is_solid().then_some(block)
        });
        let mut edges: HashMap<[Cell; 2], u32> = HashMap::new();
        for tile in &tiles {
            for i in 0..4 {
                let mut edge = [tile.corners[i], tile.corners[(i + 1) % 4]];
                edge.sort();
                *edges.entry(edge).or_default() += 1;
            }
        }
        assert!(tiles.len() > 1000);
        assert!(edges.values().all(|count| count % 2 == 0));
    }

    #[test]
    fn corners_are_less_open() {
        // A floor with a wall along one side.
        let tiles = mesh([0; 3], [1; 3], |c| (c[1] <= 0 || c[0] > 0).then_some(()));
        let floor = tiles.iter().find(|t| t.normal == [0, 1, 0]).unwrap();
        for (corner, open) in floor.corners.iter().zip(floor.openness) {
            assert_eq!(open, if corner[0] == 1 { 1 } else { 3 });
        }
    }
}
