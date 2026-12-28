//! What stands and lies on the beaches, on the rocks and in the valley, and the crates in the rooms.

use super::ground::{Ground, from_dam, from_rocks};
use super::{CREST, HALL, LAKE, LANES, ROAD, SIZE, TUNNEL, place};
use crate::level::{Block, Level, Tree, TreeKind};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// The corners at which one can begin, in the west and in the east.
pub const BEGINS: [[i32; 2]; 2] = [[27, 29], [229, 29]];
/// Nothing is put so near to those, in blocks.
const KEPT: i32 = 5;
/// No pine is smaller than this.
const LEAST: i32 = 9;
/// Tries for each thing to find a place.
const TRIES: usize = 40;

/// Where somebody stands at a corner of columns.
pub fn stand(ground: &Ground, [x, z]: [i32; 2]) -> Vec3 {
    let around = [[x - 1, z - 1], [x, z - 1], [x - 1, z], [x, z]];
    let high = around.map(|at| ground.high(at));
    place([x, high.into_iter().fold(0, i32::max), z])
}

pub fn build(level: &mut Level, ground: &Ground, rng: &mut Rng) {
    // Always the same first, and whatever is different fits in between.
    let mut same = Rng::new(0x0053_484f_5245);
    for x in [19, 233] {
        jetty(level, ground, x);
    }
    pines(level, ground, &mut same);
    let mut beaches = Beaches::new(level, ground);
    for side in 0..2 {
        for _ in 0..4 {
            beaches.rock(level, side, &mut same);
        }
        for kind in [TreeKind::Dead, TreeKind::Pine] {
            for _ in 0..3 {
                beaches.tree(level, side, kind, &mut same);
            }
        }
        for _ in 0..4 {
            beaches.driftwood(level, side, rng);
        }
        for _ in 0..2 {
            beaches.put_crate(level, side, rng);
        }
    }
    crates_below(level, rng);
}

/// Boards on posts, out to where the water is deep.
fn jetty(level: &mut Level, ground: &Ground, x: i32) {
    let dry = (0..LANES.0).find(|z| ground.high([x, *z]) > LAKE);
    let dry = dry.unwrap_or(0);
    let from = (dry - 14).max(1);
    for z in from..=dry {
        level.fill([x, LAKE, z], [x + 4, SIZE[1], z + 1], Block::Air);
        level.fill([x, LAKE, z], [x + 4, LAKE + 1, z + 1], Block::Planks);
        // Nobody steps off it into the deep.
        for x in [x - 1, x + 4] {
            if level.block([x, LAKE, z]) == Block::Brink && (z - from) % 4 == 0 {
                level.fill([x, LAKE, z], [x + 1, LAKE + 2, z + 1], Block::Planks);
            }
        }
    }
}

/// On the rocks, so that one sees no end of them, and in the valley.
fn pines(level: &mut Level, ground: &Ground, rng: &mut Rng) {
    for z in (2..SIZE[2] - 2).step_by(5) {
        for x in (2..SIZE[0] - 2).step_by(5) {
            let [x, z] = [x + rng.below(4) as i32 - 2, z + rng.below(4) as i32 - 2];
            let (size, chance) = (11 + rng.below(7) as i32, rng.below(100));
            let is_rock = |[dx, dz]: [i32; 2]| {
                let (x, z) = (x + dx, z + dz);
                (0..SIZE[0]).contains(&x) && (from_rocks([x, z]) < -1.0 || z > CREST.1 + 3)
            };
            // Away from the towers, the hall and the terrace.
            let is_built = ((56..200).contains(&x) && z < 76) || ((86..174).contains(&x) && z < 95);
            let is_wild = match from_dam(x) {
                Some(_) => [[-3, 0], [3, 0], [0, -3], [0, 3]].into_iter().all(is_rock),
                None => z > CREST.1 + 3 && ground.cover([x, z]) != Block::Lake,
            };
            let y = ground.high([x, z]);
            let size = size.min(SIZE[1] - y);
            if is_wild && !is_built && chance < 66 && size >= LEAST {
                level.plant(Tree {
                    kind: TreeKind::Pine,
                    foot: [x, y, z],
                    size,
                });
            }
        }
    }
}

/// The two beaches, and which of their columns are taken.
struct Beaches<'a> {
    ground: &'a Ground,
    taken: Vec<bool>,
}

impl<'a> Beaches<'a> {
    fn new(level: &Level, ground: &'a Ground) -> Self {
        let columns = (0..LANES.0).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
        let is_taken = |at: [i32; 2]| {
            let ([x, z], high) = (at, ground.high(at));
            let begins = |[bx, bz]: [i32; 2]| (bx - x).abs() < KEPT && (bz - z).abs() < KEPT;
            from_dam(x).is_none_or(|away| away < 2)
                || from_rocks(at) < 1.0
                || high <= LAKE
                || z >= LANES.0 - 4
                || level.block([x, high, z]) != Block::Air
                || BEGINS.into_iter().any(begins)
        };
        let taken = columns.map(is_taken).collect();
        Self { ground, taken }
    }

    /// A free place of this size on one of them, which is taken from now on. Around it there is
    /// room to pass.
    fn find(&mut self, side: i32, [wide, deep]: [i32; 2], rng: &mut Rng) -> Option<[i32; 2]> {
        const GAP: i32 = 2;
        let from = if side == 0 { 4 } else { 206 };
        let index = |x: i32, z: i32| (z * SIZE[0] + x) as usize;
        for _ in 0..TRIES {
            let x = from + rng.below(44) as i32;
            let z = 8 + rng.below(LANES.0 as u32 - 16) as i32;
            let mut around = (z - GAP..z + deep + GAP)
                .flat_map(|z| (x - GAP..x + wide + GAP).map(move |x| (x, z)));
            if around.all(|(x, z)| z < LANES.0 && x < SIZE[0] && !self.taken[index(x, z)]) {
                for z in z..z + deep {
                    self.taken[index(x, z)..index(x + wide, z)].fill(true);
                }
                return Some([x, z]);
            }
        }
        None
    }

    /// How high the ground is if it is even there.
    fn even(&self, [x, z]: [i32; 2], [wide, deep]: [i32; 2]) -> Option<i32> {
        let high = self.ground.high([x, z]);
        let mut all = (z..z + deep).flat_map(|z| (x..x + wide).map(move |x| [x, z]));
        all.all(|at| self.ground.high(at) == high).then_some(high)
    }

    fn rock(&mut self, level: &mut Level, side: i32, rng: &mut Rng) {
        let size = [2 + rng.below(3) as i32, 2 + rng.below(3) as i32];
        let high = 2 + rng.below(3) as i32;
        let Some([x, z]) = self.find(side, size, rng) else {
            return;
        };
        let [wide, deep] = size;
        for (dx, dz) in (0..deep).flat_map(|dz| (0..wide).map(move |dx| (dx, dz))) {
            let is_end = dx == 0 || dz == 0 || dx == wide - 1 || dz == deep - 1;
            let less = if is_end { rng.below(2) as i32 } else { 0 };
            let (x, z) = (x + dx, z + dz);
            let y = self.ground.high([x, z]);
            level.fill([x, y, z], [x + 1, y + high - less, z + 1], Block::Rock);
        }
    }

    fn tree(&mut self, level: &mut Level, side: i32, kind: TreeKind, rng: &mut Rng) {
        let size = 9 + rng.below(6) as i32;
        let Some(at) = self.find(side, [1, 1], rng) else {
            return;
        };
        // Those with branches stand further from the water.
        let y = self.ground.high(at);
        let kind = if y >= ROAD - 2 { kind } else { TreeKind::Dead };
        let foot = [at[0], y, at[1]];
        level.plant(Tree { kind, foot, size });
    }

    /// Trunks that the lake has left.
    fn driftwood(&mut self, level: &mut Level, side: i32, rng: &mut Rng) {
        let (long, along_x) = (4 + rng.below(5) as i32, rng.below(4) != 0);
        let size = if along_x { [long, 1] } else { [1, long] };
        let at = self.find(side, size, rng);
        if let Some((at, y)) = at.and_then(|at| Some((at, self.even(at, size)?))) {
            level.plant(Tree {
                kind: TreeKind::Log { along_x, thick: 1 },
                foot: [at[0], y, at[1]],
                size: long,
            });
        }
    }

    fn put_crate(&mut self, level: &mut Level, side: i32, rng: &mut Rng) {
        let at = self.find(side, [2, 2], rng);
        if let Some(([x, z], y)) = at.and_then(|at| Some((at, self.even(at, [2, 2])?))) {
            level.fill([x, y, z], [x + 2, y + 2, z + 2], Block::Crate);
        }
    }
}

/// In the rooms below, each of which is there or not.
fn crates_below(level: &mut Level, rng: &mut Rng) {
    for [x, y, z] in [
        [118, HALL, 63],
        [134, HALL, 79],
        [146, HALL, 78],
        [105, HALL, 63],
        [138, HALL, 62],
        [119, HALL, 72],
        [160, HALL, 79],
        [94, HALL, 63],
        [110, HALL, 87],
        [132, HALL, 86],
        [150, TUNNEL, 57],
        [104, TUNNEL, 57],
    ] {
        let high = 2 + 2 * i32::from(rng.below(4) == 0);
        if rng.below(100) < 60 {
            level.fill([x, y, z], [x + 2, y + high, z + 2], Block::Crate);
        }
    }
}
