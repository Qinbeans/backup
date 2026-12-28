//! What stands and lies around. Between any two of these things there is room for somebody to
//! pass, so that nothing is ever closed off.

use super::ground::{Ground, from_edge, middle};
use super::{CAMP, MEADOW, ROAD, SIZE, STONES, Spot, WATER, between, cell, from_road, from_stream};
use crate::level::rooms::terrain::noise;
use crate::level::{Block, Level, Tree, TreeKind};
use crate::utils::rng::Rng;

/// Blocks between two things.
const GAP: i32 = 2;
const ROCKS: usize = 46;
const LOGS: usize = 26;
const CRATES: usize = 9;
/// Tries for each of them to find a place.
const TRIES: usize = 20;
/// How far apart pines and spruces are tried, in blocks.
const PINES: i32 = 5;
const SPRUCES: i32 = 5;

pub struct Planter {
    pub ground: Ground,
    /// Where something stands, column by column.
    taken: Vec<bool>,
    /// Where nothing may grow, although it is free.
    kept: Vec<(Spot, f32)>,
}

impl Planter {
    pub fn new(ground: Ground) -> Self {
        let columns = (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
        let taken = columns.map(|at| from_edge(at) < 0.0).collect();
        Self {
            ground,
            taken,
            kept: Vec::new(),
        }
    }

    /// Let nothing grow around a spot.
    pub fn keep(&mut self, spot: Spot, around: f32) {
        self.kept.push((spot, around));
    }

    pub fn take(&mut self, [x, z]: [i32; 2], [wide, deep]: [i32; 2]) {
        for z in z..z + deep {
            for x in x..x + wide {
                self.taken[(z * SIZE[0] + x) as usize] = true;
            }
        }
    }

    /// Whether nothing is there or within `gap` blocks of it.
    pub fn is_free(&self, [x, z]: [i32; 2], [wide, deep]: [i32; 2], gap: i32) -> bool {
        (z - gap..z + deep + gap).all(|z| {
            (x - gap..x + wide + gap)
                .all(|x| Ground::is_inside([x, z]) && !self.taken[(z * SIZE[0] + x) as usize])
        })
    }

    /// The same, neither on the road nor in the stream, and nothing is to stay free there.
    fn is_wild(&self, at: [i32; 2], size: [i32; 2]) -> bool {
        let spot = middle([at[0] + size[0] / 2, at[1] + size[1] / 2]);
        let half = size[0].max(size[1]) as f32 * 0.25;
        self.is_free(at, size, GAP)
            && from_road(spot) > ROAD + 0.4 + half
            && from_stream(spot) > WATER + 0.6 + half
            && self
                .kept
                .iter()
                .all(|(kept, around)| between(*kept, spot) > around + half)
    }

    /// How high the ground is if it is even there.
    fn even(&self, [x, z]: [i32; 2], [wide, deep]: [i32; 2]) -> Option<i32> {
        let high = self.ground.high([x, z]);
        let mut all = (z..z + deep).flat_map(|z| (x..x + wide).map(move |x| [x, z]));
        all.all(|at| self.ground.high(at) == high).then_some(high)
    }

    /// Plant something that takes up so much ground from `at` on.
    fn plant(&mut self, level: &mut Level, tree: Tree, at: [i32; 2], size: [i32; 2]) {
        level.plant(tree);
        self.take(at, size);
    }

    /// Trees on the rocks around it all, so that one sees no end of the forest.
    pub fn border(&self, level: &mut Level, rng: &mut Rng) {
        for z in (2..SIZE[2] - 2).step_by(5) {
            for x in (2..SIZE[0] - 2).step_by(5) {
                let at = [x + rng.below(4) as i32 - 2, z + rng.below(4) as i32 - 2];
                let size = 11 + rng.below(7) as i32;
                let far = [-1, 1].into_iter().all(|n| {
                    from_edge([at[0] + n * 2, at[1]]) < -1.0
                        && from_edge([at[0], at[1] + n * 2]) < -1.0
                });
                if !far || rng.below(100) >= 72 {
                    continue;
                }
                let y = self.ground.high(at);
                level.plant(Tree {
                    kind: TreeKind::Pine,
                    foot: [at[0], y, at[1]],
                    size: size.min(SIZE[1] - y),
                });
            }
        }
    }

    /// `dense` is which part of the places for them that are still free they get, at most.
    pub fn pines(&mut self, level: &mut Level, rng: &mut Rng, dense: f32) {
        for z in (0..SIZE[2]).step_by(PINES as usize) {
            for x in (0..SIZE[0]).step_by(PINES as usize) {
                let at = [x + rng.below(3) as i32, z + rng.below(3) as i32];
                let (chance, size) = (rng.below(1000) as f32 / 1000.0, 12 + rng.below(8) as i32);
                let is_dead = rng.below(14) == 0;
                let spot = middle(at);
                let thick = 0.35 + 0.95 * noise(spot, 13.0, 20);
                let meadow = between(MEADOW, spot) < 10.5 + noise(spot, 4.0, 21) * 3.0;
                if meadow || chance > dense * thick || !self.is_wild(at, [1, 1]) {
                    continue;
                }
                let foot = [at[0], self.ground.high(at), at[1]];
                // Branches are not to hang down onto a slope beside it.
                let slope =
                    (-4..=4).flat_map(|dz| (-4..=4).map(move |dx| [at[0] + dx, at[1] + dz]));
                let mut slope = slope.filter(|at| Ground::is_inside(*at) && from_edge(*at) >= 0.0);
                let is_steep = slope.any(|at| self.ground.high(at) > foot[1] + 3);
                let (kind, size) = match is_dead || is_steep {
                    true => (TreeKind::Dead, size - 6),
                    false => (TreeKind::Pine, size),
                };
                self.plant(level, Tree { kind, foot, size }, at, [1, 1]);
            }
        }
    }

    pub fn spruces(&mut self, level: &mut Level, rng: &mut Rng) {
        for z in (0..SIZE[2]).step_by(SPRUCES as usize) {
            for x in (0..SIZE[0]).step_by(SPRUCES as usize) {
                let at = [x + rng.below(3) as i32, z + rng.below(3) as i32];
                let (chance, size) = (rng.below(1000) as f32 / 1000.0, 3 + rng.below(4) as i32);
                let is_stump = rng.below(9) == 0;
                let thick = 0.3 + 0.7 * noise(middle(at), 9.0, 22);
                if chance > thick || !self.is_wild(at, [3, 3]) {
                    continue;
                }
                let foot = [
                    at[0] + 1,
                    self.ground.high([at[0] + 1, at[1] + 1]),
                    at[1] + 1,
                ];
                if is_stump {
                    let tree = Tree {
                        kind: TreeKind::Dead,
                        foot,
                        size: 1 + size % 2,
                    };
                    self.plant(level, tree, [foot[0], foot[2]], [1, 1]);
                    continue;
                }
                let kind = TreeKind::Spruce;
                self.plant(level, Tree { kind, foot, size }, at, [3, 3]);
            }
        }
    }

    pub fn logs(&mut self, level: &mut Level, rng: &mut Rng) {
        for _ in 0..LOGS {
            for _ in 0..TRIES {
                let along_x = rng.below(2) == 0;
                let thick = 1 + i32::from(rng.below(5) < 2);
                let long = 5 + rng.below(6) as i32;
                let at = self.somewhere(rng);
                let size = if along_x {
                    [long, thick]
                } else {
                    [thick, long]
                };
                if !self.is_wild(at, size) {
                    continue;
                }
                if let Some(y) = self.even(at, size) {
                    self.log(level, [at[0], y, at[1]], long, along_x, thick);
                    break;
                }
            }
        }
    }

    fn log(&mut self, level: &mut Level, foot: [i32; 3], size: i32, along_x: bool, thick: i32) {
        let kind = TreeKind::Log { along_x, thick };
        let ground = if along_x {
            [size, thick]
        } else {
            [thick, size]
        };
        self.plant(level, Tree { kind, foot, size }, [foot[0], foot[2]], ground);
    }

    pub fn crates(&mut self, level: &mut Level, rng: &mut Rng) {
        for _ in 0..CRATES {
            for _ in 0..TRIES {
                let at = self.somewhere(rng).map(|n| n / 2 * 2);
                let near = from_road(middle(at)) < 9.0;
                if let Some(y) = self
                    .even(at, [2, 2])
                    .filter(|_| near && self.is_wild(at, [2, 2]))
                {
                    let [x, z] = at;
                    level.fill([x, y, z], [x + 2, y + 2, z + 2], Block::Crate);
                    self.take(at, [2, 2]);
                    break;
                }
            }
        }
    }

    /// Seats around where a fire has been.
    pub fn camp(&mut self, level: &mut Level, rng: &mut Rng) {
        let [x, z] = cell(CAMP);
        let y = self.ground.high([x, z]);
        self.log(level, [x - 3, y, z - 5], 6, true, 1);
        self.log(level, [x - 6, y, z - 2], 5, false, 1);
        self.log(level, [x + 5, y, z - 3], 7, false, 2);
        self.rock(level, [x - 1, z], [2, 2], 1, rng);
        self.keep(CAMP, 3.5);
    }

    pub fn rocks(&mut self, level: &mut Level, rng: &mut Rng) {
        // A place of its own, where they stand close together.
        let [x, z] = cell(STONES);
        for (dx, dz, wide, deep, high) in [
            (-9, -6, 5, 4, 6),
            (-1, -9, 4, 4, 7),
            (6, -6, 5, 3, 5),
            (-10, 2, 3, 5, 7),
            (8, 0, 4, 5, 6),
            (-3, 6, 6, 3, 4),
            (-1, -1, 3, 3, 3),
        ] {
            let (at, size) = ([x + dx, z + dz], [wide, deep]);
            if self.is_free(at, size, GAP) {
                self.rock(level, at, size, high, rng);
            }
        }
        for i in 0..ROCKS {
            for _ in 0..TRIES {
                let size = [2 + rng.below(4) as i32, 2 + rng.below(4) as i32];
                let mut at = self.somewhere(rng);
                if i < ROCKS / 5 {
                    // Some of them for cover in the open.
                    let [mx, mz] = cell(MEADOW);
                    at = [
                        mx - 20 + rng.below(40) as i32,
                        mz - 16 + rng.below(32) as i32,
                    ];
                }
                if self.is_wild(at, size) {
                    let high = 2 + rng.below(4) as i32;
                    self.rock(level, at, size, high, rng);
                    break;
                }
            }
        }
    }

    /// A rock that is `high` blocks high in its middle.
    fn rock(
        &mut self,
        level: &mut Level,
        [x, z]: [i32; 2],
        [wide, deep]: [i32; 2],
        high: i32,
        rng: &mut Rng,
    ) {
        for dz in 0..deep {
            for dx in 0..wide {
                let ends =
                    i32::from(dx == 0 || dx == wide - 1) + i32::from(dz == 0 || dz == deep - 1);
                let less = match (high, ends) {
                    (1 | 2, _) | (_, 0) => 0,
                    (_, 2) if wide > 3 && deep > 2 && rng.below(2) == 0 => high,
                    _ => rng.below(ends as u32 + 1) as i32,
                };
                let (x, z) = (x + dx, z + dz);
                let y = self.ground.high([x, z]);
                for up in 0..high - less {
                    level.set([x, y + up, z], Block::Rock);
                }
            }
        }
        self.take([x, z], [wide, deep]);
    }

    fn somewhere(&self, rng: &mut Rng) -> [i32; 2] {
        [0, 2].map(|axis: usize| rng.below(SIZE[axis] as u32 - 12) as i32)
    }
}
