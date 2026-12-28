//! The ground, rocks and roofs. A step of one block is drawn as a slope, and what is higher as
//! a cliff.

use backup_sim::level::{BLOCK_SIZE, Block, Cell, Level};
use backup_sim::utils::vec3::Vec3;

use super::super::Material;
use super::faces::{Faces, Lit};

/// How far the edges of rocks are worn down, and how far their sides bend, in metres.
const WORN: f32 = 0.14;
const BENDS: f32 = 0.09;
/// How high the water of a stream stands above its bed.
const DEEP: f32 = 0.1;

/// The way to each side, as they are numbered here.
const SIDES: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];
/// How far the ground goes on below what rises from it, in metres.
const BELOW: f32 = 0.3;

pub(super) fn material(block: Block) -> Material {
    match block {
        Block::Grass => Material::Grass,
        Block::Sand => Material::Sand,
        Block::Lake => Material::Water,
        // Below the water.
        Block::Gravel | Block::Water => Material::Gravel,
        Block::Rock => Material::Rock,
        Block::Roof => Material::Roof,
        _ => Material::Earth,
    }
}

/// Whether one could stand on this block, or something does.
pub(super) fn is_top(level: &Level, [x, y, z]: Cell) -> bool {
    level.block([x, y, z]).is_sloped() && !level.block([x, y + 1, z]).is_sloped()
}

/// The top of the column beside this one that there is a slope to.
fn beside(level: &Level, [x, y, z]: Cell, dx: i32, dz: i32) -> Option<Cell> {
    let is_roof = |cell| level.block(cell) == Block::Roof;
    let near = [y, y + 1, y - 1].map(|y| [x + dx, y, z + dz]);
    let mut near = near.into_iter();
    near.find(|cell| is_top(level, *cell) && is_roof(*cell) == is_roof([x, y, z]))
}

/// How high the ground is drawn at a corner of a column, or in the middle of a side if one of
/// `sx` and `sz` is 0.
pub(super) fn height(level: &Level, cell: Cell, sx: i32, sz: i32) -> f32 {
    // Those around that corner, in turns, and the tops that are joined to this one.
    let around = [[0, 0], [sx, 0], [sx, sz], [0, sz]];
    let mut tops = [Some(cell), None, None, None];
    for _ in 0..3 {
        for i in 0..4 {
            for next in [(i + 1) % 4, (i + 3) % 4] {
                if let (Some(top), None) = (tops[i], tops[next]) {
                    let [dx, dz] = [0, 1].map(|n| around[next][n] - around[i][n]);
                    tops[next] = match (dx, dz) {
                        (0, 0) => Some(top),
                        _ => beside(level, top, dx, dz),
                    };
                }
            }
        }
    }
    let joined = || tops.iter().flatten();
    // Whatever stands on it or beside it has no side where the block is, so there it is full.
    let is_held = |[_, y, _]: &&Cell| {
        around.iter().any(|[dx, dz]| {
            let beside = |y| level.block([cell[0] + dx, y, cell[2] + dz]);
            [*y, y + 1]
                .into_iter()
                .any(|y| Material::of(beside(y)).is_some())
        })
    };
    // A shore ends where the water begins, as deep water has no bed that it could go on as.
    let deep = joined().find(|top| level.block(**top) == Block::Lake);
    let is_shore = joined().any(|top| !matches!(level.block(*top), Block::Lake | Block::Water));
    if let (Some([_, y, _]), true) = (deep, is_shore) {
        return sheet(level, (y + 1) as f32 * BLOCK_SIZE);
    }
    let is_roof = level.block(cell) == Block::Roof;
    if let Some([_, y, _]) = joined()
        .filter(|top| !is_roof && is_held(top))
        .max_by_key(|top| top[1])
    {
        return (y + 1) as f32 * BLOCK_SIZE;
    }
    let sum: i32 = joined().map(|top| top[1] + 1).sum();
    let high = sum as f32 / joined().count() as f32 * BLOCK_SIZE;
    let low = joined().map(|top| top[1]).min().unwrap_or(cell[1]);
    let is_rock = joined().any(|top| level.block(*top) == Block::Rock);
    let ends = tops.iter().zip(around).any(|(top, [dx, dz])| {
        top.is_none() && !level.block([cell[0] + dx, low, cell[2] + dz]).is_solid()
    });
    high - if is_rock && ends { WORN } else { 0.0 }
}

/// Where a place is drawn that is so many half blocks along x and z. Between two rows of blocks
/// it is on a straight line from one to the other, as sides are, so that no cracks open there.
pub(super) fn place(level: &Level, half: [i32; 2], y: f32) -> Vec3 {
    let row = (y / BLOCK_SIZE).floor();
    let part = y / BLOCK_SIZE - row;
    let mut at = bent(level, half, row as i32);
    if part > 0.0 {
        at = at.lerp(bent(level, half, row as i32 + 1), part);
    }
    Vec3::new(at.x, y, at.z)
}

/// The same between a row of blocks and the one below it. Only rocks are bent.
fn bent(level: &Level, [x, z]: [i32; 2], row: i32) -> Vec3 {
    let half = BLOCK_SIZE / 2.0;
    let y = row as f32 * BLOCK_SIZE;
    let at = Vec3::new(x as f32 * half, y, z as f32 * half);
    let mut is_rock = false;
    for x in (x - 1).div_euclid(2)..=x.div_euclid(2) {
        for z in (z - 1).div_euclid(2)..=z.div_euclid(2) {
            for y in [row - 1, row] {
                match level.block([x, y, z]) {
                    Block::Rock => is_rock = true,
                    block if Material::of(block).is_some() => return at,
                    _ => {}
                }
            }
        }
    }
    if !is_rock {
        return at;
    }
    let bend = |a: f32, b: f32| ((a * 2.9 + y * 2.3).sin() + (b * 4.7 - y * 3.9).sin()) * BENDS;
    at + Vec3::new(bend(at.z, at.x), 0.0, bend(at.x + 7.0, at.z))
}

/// Whether the middle one of three places is just between the others.
pub(super) fn is_straight([from, middle, to]: [Vec3; 3]) -> bool {
    (from.lerp(to, 0.5) - middle).length() < 1e-4
}

/// Add all of one column. Most of it is below the ground, where nothing is drawn.
pub(super) fn column(faces: &mut Faces, level: &Level, [x, z]: [i32; 2]) {
    let is_sloped = |x, y, z| level.block([x, y, z]).is_sloped();
    let top = (0..level.size()[1])
        .rev()
        .find(|y| is_sloped(x, *y, z))
        .map_or(0, |y| y + 1);
    for y in 0..top {
        let is_below = SIDES
            .into_iter()
            .all(|[dx, dz]| is_sloped(x + dx, y, z + dz) && is_sloped(x + dx, y + 1, z + dz));
        let is_roof = level.block([x, y, z]) == Block::Roof;
        if !is_below || is_roof || !is_sloped(x, y + 1, z) {
            add(faces, level, [x, y, z]);
        }
    }
}

pub fn add(faces: &mut Faces, level: &Level, cell: Cell) {
    let block = level.block(cell);
    if !block.is_sloped() {
        return;
    }
    if block == Block::Lake {
        return deep(faces, level, cell);
    }
    let [x, y, z] = cell;
    let is_top = is_top(level, cell);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let bottom = y as f32 * BLOCK_SIZE;
    // Around it, from one corner over the middle of a side to the next.
    const AROUND: [[i32; 2]; 8] = [
        [-1, -1],
        [0, -1],
        [1, -1],
        [1, 0],
        [1, 1],
        [0, 1],
        [-1, 1],
        [-1, 0],
    ];
    let middle = [x * 2 + 1, z * 2 + 1];
    let full = bottom + BLOCK_SIZE;
    let high = AROUND.map(|[sx, sz]| match is_top {
        true => height(level, cell, sx, sz),
        false => full,
    });
    let edge = |i: usize, y: f32| {
        let [sx, sz] = AROUND[i % 8];
        place(level, [middle[0] + sx, middle[1] + sz], y)
    };
    // Where a side is straight, the one in its middle is left out here and beside it. If only
    // one of two neighbours had it, cracks would open there.
    let sides = [0, 2, 4, 6].map(|i| {
        let ends = [
            edge(i, high[i]),
            edge(i + 1, high[i + 1]),
            edge(i + 2, high[(i + 2) % 8]),
        ];
        (ends, is_straight(ends))
    });
    if is_top {
        let material = material(block);
        if high.iter().all(|high| *high == full) && sides.iter().all(|(_, straight)| *straight) {
            let corners = sides.map(|(ends, _)| ends[0]);
            faces.quad(material, corners, None, up, Lit::Shadowed);
        } else {
            let centre = place(level, middle, full);
            for ([one, half, two], is_straight) in sides {
                let parts = if is_straight {
                    [[one, two], [two, two]]
                } else {
                    [[one, half], [half, two]]
                };
                for [one, two] in parts {
                    faces.triangle(material, [centre, one, two], None, up, Lit::Shadowed);
                }
            }
        }
        if block == Block::Water {
            let corners = [0, 2, 4, 6].map(|i| edge(i, sheet(level, full)));
            faces.quad(Material::Water, corners, None, up, Lit::Shadowed);
        }
    }
    // Sides are bent and the ground is not, so it goes on for a bit below whatever rises from
    // it. Otherwise there would be cracks along its foot.
    if is_top && block != Block::Roof {
        for (side, [dx, dz]) in SIDES.into_iter().enumerate() {
            let rises = level.block([x + dx, y + 1, z + dz]);
            let rises = rises.is_sloped() && beside(level, cell, dx, dz).is_none();
            if rises || Material::of(level.block([x + dx, y, z + dz])).is_some() {
                let further = Vec3::new(dx as f32, 0.0, dz as f32) * BELOW;
                let [one, half, two] =
                    [0, 1, 2].map(|i| edge(side * 2 + i, high[(side * 2 + i) % 8]));
                for [one, two] in [[one, half], [half, two]] {
                    let corners = [one, two, two + further, one + further];
                    faces.quad(material(block), corners, None, up, Lit::Shadowed);
                }
            }
        }
    }
    // Whoever is below a roof looks up at its boards.
    let below = level.block([x, y - 1, z]);
    if block == Block::Roof && !below.is_sloped() && Material::of(below).is_none() {
        let corners = [0, 2, 4, 6].map(|i| edge(i, bottom));
        faces.quad(Material::Planks, corners, None, up * -1.0, Lit::Shadowed);
    }
    for (side, [dx, dz]) in SIDES.into_iter().enumerate() {
        let next = [x + dx, y, z + dz];
        let other = level.block(next);
        let is_open = if other.is_sloped() {
            // Above, there is a cliff, whose foot is a bit lower than that block.
            let is_joined = (y..=y + 1).any(|y| self::is_top(level, [x, y, z]));
            !is_joined && self::is_top(level, next)
        } else {
            Material::of(other).is_none() && !(is_top && beside(level, cell, dx, dz).is_some())
        };
        if !is_open || !level.is_inside(next) {
            continue;
        }
        // The outermost is stone below grass, and boards below shingles.
        let material = match block {
            Block::Rock | Block::Roof => material(block),
            _ if level.block([x, y - 1, z]) == Block::Rock => Material::Rock,
            _ => Material::Earth,
        };
        let out = Vec3::new(dx as f32, 0.0, dz as f32);
        for i in [side * 2, side * 2 + 1] {
            let (one, two) = (high[i], high[(i + 1) % 8]);
            // A slope may start above its block, and all sides are bent where blocks meet.
            let (low_one, low_two) = (one.min(full), two.min(full));
            if one > full || two > full {
                let (a, b) = (edge(i, one), edge(i + 1, two));
                let corners = [a, b, edge(i + 1, low_two), edge(i, low_one)];
                faces.quad(material, corners, None, out, Lit::Shadowed);
            }
            let corners = [
                edge(i, low_one),
                edge(i + 1, low_two),
                edge(i + 1, bottom),
                edge(i, bottom),
            ];
            faces.quad(material, corners, None, out, Lit::Shadowed);
        }
    }
}

/// How high the water is drawn over a bed that is so high. The lake is as high everywhere, up to
/// where nobody can wade any more.
pub fn sheet(level: &Level, bed: f32) -> f32 {
    let lake = level.lake.filter(|lake| (0.0..1.0).contains(&(lake - bed)));
    lake.unwrap_or(bed + DEEP)
}

/// Deep water, of which there is only the surface: in squares of a metre where there is room.
fn deep(faces: &mut Faces, level: &Level, [x, y, z]: Cell) {
    if !is_top(level, [x, y, z]) {
        return;
    }
    let is_deep = |x, z| is_top(level, [x, y, z]) && level.block([x, y, z]) == Block::Lake;
    let (from_x, from_z) = (x & !1, z & !1);
    let mut square = (0..4).map(|i| is_deep(from_x + (i & 1), from_z + (i >> 1)));
    let (from, wide) = match square.all(|deep| deep) {
        true if (x, z) != (from_x, from_z) => return,
        true => ([from_x, from_z], 2),
        false => ([x, z], 1),
    };
    let high = sheet(level, (y + 1) as f32 * BLOCK_SIZE);
    let corners = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[dx, dz]| {
        let [x, z] = [from[0] + dx * wide, from[1] + dz * wide].map(|n| n as f32 * BLOCK_SIZE);
        Vec3::new(x, high, z)
    });
    let up = Vec3::new(0.0, 1.0, 0.0);
    faces.quad(Material::Water, corners, None, up, Lit::Shadowed);
}

/// How much higher than the blocks the ground is drawn at a place on top of them, in metres.
pub fn lift(level: &Level, at: Vec3) -> f32 {
    let cell = [at.x, at.y - BLOCK_SIZE / 2.0, at.z].map(|n| (n / BLOCK_SIZE).floor() as i32);
    if !level.has_sky || !is_top(level, cell) {
        return 0.0;
    }
    let full = (cell[1] + 1) as f32 * BLOCK_SIZE;
    lift_by(at, |sx, sz| height(level, cell, sx, sz) - full)
}

/// The same for all of one block: how much higher its corners and the middles of its sides are
/// drawn, by which side they are on. For [`lift_by`], if many places on it are asked for.
pub fn lifts(level: &Level, cell: Cell) -> [[f32; 3]; 3] {
    if !level.has_sky || !is_top(level, cell) {
        return [[0.0; 3]; 3];
    }
    let full = (cell[1] + 1) as f32 * BLOCK_SIZE;
    [-1, 0, 1].map(|sx| {
        [-1, 0, 1].map(|sz| match (sx, sz) {
            (0, 0) => 0.0,
            _ => height(level, cell, sx, sz) - full,
        })
    })
}

/// How much higher a place on a block is drawn whose corners and sides are drawn so much higher.
pub fn lift_by(at: Vec3, off: impl Fn(i32, i32) -> f32) -> f32 {
    // From the middle towards the nearest corner.
    let [x, z] = [at.x, at.z].map(|n| (n / BLOCK_SIZE - (n / BLOCK_SIZE).floor()) * 2.0 - 1.0);
    let (sx, sz) = (if x < 0.0 { -1 } else { 1 }, if z < 0.0 { -1 } else { 1 });
    // On the triangle that is drawn there, from the middle to that corner and the nearer side.
    let (x, z) = (x.abs(), z.abs());
    let side = if x > z { off(sx, 0) } else { off(0, sz) };
    side * (x - z).abs() + off(sx, sz) * x.min(z)
}
