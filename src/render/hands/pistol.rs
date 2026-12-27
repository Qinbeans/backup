//! A stand-in for the pistol, out of boxes, until the voxel editor makes a real one.

use backup_sim::level::Cell;

use crate::render::voxel::{MeshArrays, mesh};

pub const TEXTURE: &str = "gunmetal";

/// The edge of a voxel, in metres: the scale of all guns.
const VOXEL: f32 = 0.005;
const TEXELS: f32 = 32.0;

type Shade = [u8; 3];
const SLIDE: Shade = [120, 122, 128];
const FRAME: Shade = [74, 76, 80];
const GRIP: Shade = [66, 58, 50];
const HOLE: Shade = [20, 20, 22];
const TAPE: Shade = [150, 134, 96];

/// From and up to, in voxels: x to the right, y up, and z towards the player. Later boxes
/// replace earlier ones.
const BOXES: &[(Cell, Cell, Shade)] = &[
    ([-3, 0, -34], [3, 6, 4], SLIDE),
    // Grooves to pull the slide by.
    ([-3, 1, -1], [-2, 5, 0], HOLE),
    ([2, 1, -1], [3, 5, 0], HOLE),
    ([-3, 1, 1], [-2, 5, 2], HOLE),
    ([2, 1, 1], [3, 5, 2], HOLE),
    // The ejection port, on the right side only.
    ([1, 3, -18], [3, 6, -10], HOLE),
    ([-1, 2, -34], [1, 4, -32], HOLE),
    // Sights.
    ([-1, 6, -33], [1, 7, -31], TAPE),
    ([-3, 6, 1], [-1, 8, 3], FRAME),
    ([1, 6, 1], [3, 8, 3], FRAME),
    ([-2, -3, -28], [2, 0, 3], FRAME),
    // The trigger and its guard.
    ([-1, -8, -15], [1, -7, -4], FRAME),
    ([-1, -8, -15], [1, -3, -14], FRAME),
    ([-1, -6, -9], [1, -3, -8], HOLE),
    ([-3, -22, -4], [3, -3, 5], GRIP),
    ([-3, -12, -4], [3, -9, 5], TAPE),
];

fn at([x, y, z]: Cell) -> Option<Shade> {
    let inside = |(low, high, _): &&(Cell, Cell, Shade)| {
        (low[0]..high[0]).contains(&x)
            && (low[1]..high[1]).contains(&y)
            && (low[2]..high[2]).contains(&z)
    };
    BOXES.iter().rev().find(inside).map(|&(_, _, shade)| shade)
}

pub fn arrays() -> MeshArrays {
    let low = std::array::from_fn(|i| BOXES.iter().map(|b| b.0[i]).min().unwrap_or(0));
    let high = std::array::from_fn(|i| BOXES.iter().map(|b| b.1[i]).max().unwrap_or(0));
    let mut arrays = MeshArrays::default();
    for tile in mesh(low, high, at) {
        // It has no lamps of its own, so its sides are told apart by a fixed shade.
        let side = match tile.normal {
            [_, 1, _] => 1.25,
            [_, _, 1] => 0.95,
            [-1, _, _] => 0.8,
            [_, -1, _] => 0.45,
            _ => 0.65,
        };
        let colors = tile.openness.map(|open| {
            let light = side * (0.7 + 0.1 * f32::from(open));
            tile.material
                .map(|c| (f32::from(c) * light).min(255.0) as u8)
        });
        let flat = tile.normal.map(|n| n == 0);
        let uv = tile.corners.map(|corner| {
            let mut along = (0..3)
                .filter(|&i| flat[i])
                .map(|i| corner[i] as f32 / TEXELS);
            [(); 2].map(|()| along.next().unwrap_or(0.0))
        });
        let corners = tile.corners.map(|corner| corner.map(|n| n as f32 * VOXEL));
        arrays.push(&tile, corners, uv, colors);
    }
    arrays
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ejection_port_is_on_the_right() {
        assert_eq!(at([2, 4, -14]), Some(HOLE));
        assert_eq!(at([-3, 4, -14]), Some(SLIDE));
        assert!(!arrays().indices.is_empty());
    }
}
