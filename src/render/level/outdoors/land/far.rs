//! The ground as it is seen from afar: in squares of a metre where it is smooth, and as it is
//! where it is not.

use backup_sim::level::{Block, Cell, Level};
use backup_sim::utils::vec3::Vec3;

use super::super::super::Lights;
use super::super::super::meshes::Meshes;
use super::super::faces::{Faces, Lit};
use super::super::ground;
use super::SQUARE;

/// How wide the squares are, in blocks.
const WIDE: i32 = 2;
/// As many of them in a row, with one more on each side.
const ROW: i32 = SQUARE / WIDE + 2;

/// The top of a column, if it is ground up to there.
pub fn top(level: &Level, [x, z]: [i32; 2]) -> Option<i32> {
    let high = level.size()[1];
    // Whatever stands on it is not what is looked for, but below a roof there is ground too.
    let mut down = (0..high).rev();
    down.find(|y| ground::is_top(level, [x, *y, z]))
}

/// Add the ground of one square of the land, `x` and `z` being its lowest.
pub fn add(meshes: &mut Meshes, level: &Level, lights: &Lights, [from_x, from_z]: [i32; 2]) {
    let mut faces = Faces { lights, meshes };
    let [wide, _, long] = level.size();
    let (to_x, to_z) = ((from_x + SQUARE).min(wide), (from_z + SQUARE).min(long));
    let place = |i: i32| [from_x + (i % ROW - 1) * WIDE, from_z + (i / ROW - 1) * WIDE];
    let tops: Vec<Option<i32>> = (0..ROW * ROW).map(|i| smooth(level, place(i))).collect();
    let is_smooth = |[x, z]: [i32; 2]| {
        let [x, z] = [(x - from_x) / WIDE + 1, (z - from_z) / WIDE + 1];
        tops[(z * ROW + x) as usize].is_some()
    };
    for z in (from_z..to_z).step_by(WIDE as usize) {
        for x in (from_x..to_x).step_by(WIDE as usize) {
            let i = ((z - from_z) / WIDE + 1) * ROW + (x - from_x) / WIDE + 1;
            let Some(top) = tops[i as usize] else {
                for (x, z) in (z..z + WIDE).flat_map(|z| (x..x + WIDE).map(move |x| (x, z))) {
                    ground::column(&mut faces, level, [x, z]);
                }
                continue;
            };
            // Beside whatever is drawn as it is, the edge has a corner more in its middle.
            let sides = [
                ([0, -WIDE], z == from_z),
                ([WIDE, 0], x + WIDE >= to_x),
                ([0, WIDE], z + WIDE >= to_z),
                ([-WIDE, 0], x == from_x),
            ];
            let parted = sides.map(|([dx, dz], is_edge)| is_edge || !is_smooth([x + dx, z + dz]));
            square(&mut faces, level, [x, top, z], parted);
        }
    }
}

/// How high the first column of a square is, if there is only a slope there and all around it: no
/// step that is higher than one block, and nothing that stands on it.
fn smooth(level: &Level, [x, z]: [i32; 2]) -> Option<i32> {
    if !level.is_inside([x, 0, z]) || !level.is_inside([x + WIDE, 0, z + WIDE]) {
        return None;
    }
    const ROW: usize = WIDE as usize + 2;
    let mut tops = [0; ROW * ROW];
    let first = top(level, [x, z])?;
    // From there to the corner before it, and then row by row.
    let near = |[x, z]: [i32; 2], from: i32| {
        let mut near = [from, from + 1, from - 1].into_iter();
        near.find(|y| ground::is_top(level, [x, *y, z]))
    };
    tops[0] = near([x - 1, z - 1], near([x, z - 1], first)?)?;
    for i in 0..tops.len() {
        let (row, column) = (i / ROW, i % ROW);
        let at = [x + column as i32 - 1, z + row as i32 - 1];
        let before = if column > 0 {
            i - 1
        } else {
            i.saturating_sub(ROW)
        };
        let here = near(at, tops[before])?;
        let is_step = row > 0 && (here - tops[i - ROW]).abs() > 1;
        let above = level.block([at[0], here + 1, at[1]]);
        let is_water = level.block([at[0], here, at[1]]) == Block::Water;
        if is_step || above != Block::Air || is_water {
            return None;
        }
        tops[i] = here;
        if has_mine_below(level, [at[0], here, at[1]]) {
            return None;
        }
    }
    Some(first)
}

/// Whether there is ground to stand on below that of a column, with rock above it.
fn has_mine_below(level: &Level, [x, top, z]: Cell) -> bool {
    let is_floor =
        |y: i32| level.block([x, y, z]).is_sloped() && level.block([x, y + 1, z]) == Block::Air;
    (0..top - 1).any(is_floor)
}

/// One square around the middle of four columns, of which the first is this one.
fn square(faces: &mut Faces, level: &Level, [x, y, z]: Cell, parted: [bool; 4]) {
    let column = |dx: i32, dz: i32| {
        let near = [y, y + 1, y - 1, y + 2, y - 2].map(|y| [x + dx, y, z + dz]);
        near.into_iter().find(|cell| ground::is_top(level, *cell))
    };
    // A corner of a column, or the middle between two.
    let corner = |dx: i32, dz: i32, sx: i32, sz: i32| {
        let cell = column(dx, dz).unwrap_or([x + dx, y, z + dz]);
        let high = ground::height(level, cell, sx, sz);
        ground::place(level, [cell[0] * 2 + 1 + sx, cell[2] * 2 + 1 + sz], high)
    };
    let far = WIDE - 1;
    let corners = [
        corner(0, 0, -1, -1),
        corner(far, 0, 1, -1),
        corner(far, far, 1, 1),
        corner(0, far, -1, 1),
    ];
    let material = ground::material(level.block(column(0, 0).unwrap_or([x, y, z])));
    let up = Vec3::new(0.0, 1.0, 0.0);
    if !parted.contains(&true) {
        return faces.slope(material, corners, up);
    }
    // All the corners there are along the edge as it is drawn from nearby.
    let halves = [
        [(0, 0, 0, -1), (0, 0, 1, -1), (1, 0, 0, -1)],
        [(1, 0, 1, 0), (1, 0, 1, 1), (1, 1, 1, 0)],
        [(1, 1, 0, 1), (1, 1, -1, 1), (0, 1, 0, 1)],
        [(0, 1, -1, 0), (0, 1, -1, -1), (0, 0, -1, 0)],
    ];
    let mut around = Vec::with_capacity(16);
    for (i, is_parted) in parted.into_iter().enumerate() {
        around.push(corners[i]);
        if is_parted {
            let [one, between, two] = halves[i].map(|(dx, dz, sx, sz)| corner(dx, dz, sx, sz));
            // Where a side of a column is straight, there is none in its middle.
            let is_bent = |a: Vec3, b: Vec3, c: Vec3| !ground::is_straight([a, b, c]);
            around.extend(Some(one).filter(|one| is_bent(corners[i], *one, between)));
            around.push(between);
            let next = corners[(i + 1) % 4];
            around.extend(Some(two).filter(|two| is_bent(between, *two, next)));
        }
    }
    let middle = corner(0, 0, 1, 1);
    for i in 0..around.len() {
        let two = [around[i], around[(i + 1) % around.len()]];
        faces.triangle(material, [middle, two[0], two[1]], None, up, Lit::Shadowed);
    }
}
