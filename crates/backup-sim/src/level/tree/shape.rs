//! What trees look like, as few cones and prisms as will do. They are drawn from this, and it is
//! also what stops shots and sight, so that nothing is hit beside what one sees. Bodies go by
//! something simpler that is round as well.

use super::{Tree, TreeKind};
use crate::level::{BLOCK_SIZE, Block};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// Sides of a trunk, and tips around each tier of branches.
pub const SIDES: usize = 7;
pub const TIPS: usize = 8;
/// How far a trunk goes into the ground, in metres, as that may slope down beside it.
const ROOTS: f32 = 0.5;
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// The way around, from 0 to 1.
fn turn(part: f32) -> Vec3 {
    let (sin, cos) = Turn((part * 65536.0) as i64 as u16).sin_cos();
    Vec3::new(sin, 0.0, cos)
}

/// A corner for corner description of something flat, and roughly where its front points.
pub type Face<const CORNERS: usize> = ([Vec3; CORNERS], Vec3);

/// A trunk or a branch.
#[derive(Clone, Debug, PartialEq)]
pub struct Prism {
    from: Vec3,
    pub along: Vec3,
    /// At its two ends.
    pub thick: [f32; 2],
    pub has_ends: bool,
    around: [Vec3; SIDES],
}

impl Prism {
    fn new(from: Vec3, along: Vec3, thick: [f32; 2], has_ends: bool) -> Self {
        let ahead = along.normalized();
        let (a, b) = if ahead.y > 0.9 {
            (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
        } else {
            (Vec3::new(ahead.z, 0.0, -ahead.x).normalized(), UP)
        };
        let around = |i: usize| {
            let turn = turn(i as f32 / SIDES as f32);
            a * turn.x + b * turn.z
        };
        Self {
            from,
            along,
            thick,
            has_ends,
            around: std::array::from_fn(around),
        }
    }

    pub fn side(&self, i: usize) -> Face<4> {
        let (one, two) = (self.around[i], self.around[(i + 1) % SIDES]);
        let (from, to) = (self.from, self.from + self.along);
        let [near, far] = self.thick;
        let corners = [
            from + one * near,
            from + two * near,
            to + two * far,
            to + one * far,
        ];
        (corners, one + two)
    }

    /// A part of the first or the second end. Its first corner is the middle of that.
    pub fn end(&self, second: bool, i: usize) -> Face<3> {
        let ahead = self.along.normalized();
        let (end, thick, out) = match second {
            false => (self.from, self.thick[0], ahead * -1.0),
            true => (self.from + self.along, self.thick[1], ahead),
        };
        let rim = |i: usize| end + self.around[i % SIDES] * thick;
        ([end, rim(i), rim(i + 1)], out)
    }
}

/// One tier of branches: a cone whose rim goes out and down to its tips, and in between.
#[derive(Clone, Debug, PartialEq)]
pub struct Tier {
    foot: Vec3,
    /// Where it begins and ends above the foot of the tree, in metres.
    pub low: f32,
    pub top: f32,
    pub wide: f32,
    rim: [Vec3; TIPS * 2],
}

impl Tier {
    fn new(foot: Vec3, [low, top]: [f32; 2], wide: f32, turned: f32) -> Self {
        let rim = |i: usize| {
            let (out, up) = if i % 2 == 0 {
                (1.0, -0.12)
            } else {
                (0.72, 0.12)
            };
            let around = i as f32 / (TIPS * 2) as f32 + turned;
            foot + turn(around) * (wide * out) + UP * (low + up)
        };
        Self {
            foot,
            low,
            top,
            wide,
            rim: std::array::from_fn(rim),
        }
    }

    fn sides(&self, i: usize) -> [Vec3; 2] {
        [self.rim[i], self.rim[(i + 1) % (TIPS * 2)]]
    }

    /// A part of it as seen from above, from its peak to two places on the rim.
    pub fn above(&self, i: usize) -> Face<3> {
        let [one, two] = self.sides(i);
        let out = one + two - (self.foot + UP * self.low) * 2.0 + UP;
        ([self.foot + UP * self.top, one, two], out)
    }

    /// The same from below.
    pub fn below(&self, i: usize) -> Face<3> {
        let [one, two] = self.sides(i);
        ([self.foot + UP * (self.low + 0.3), one, two], UP * -1.0)
    }
}

/// All of a tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub prisms: Vec<Prism>,
    pub tiers: Vec<Tier>,
    /// Nothing of it is further from here than `wide`, along x and z.
    middle: Vec3,
    wide: f32,
}

impl Shape {
    pub fn of(tree: &Tree) -> Self {
        let mut prisms = Vec::new();
        let mut tiers = Vec::new();
        let [x, y, z] = tree.foot.map(|n| n as f32);
        if let TreeKind::Log { along_x, thick } = tree.kind {
            let half = thick as f32 / 2.0;
            let long = tree.size as f32;
            let (from, along) = match along_x {
                true => (Vec3::new(x, y + half, z + half), Vec3::new(long, 0.0, 0.0)),
                false => (Vec3::new(x + half, y + half, z), Vec3::new(0.0, 0.0, long)),
            };
            let (from, along) = (from * BLOCK_SIZE, along * BLOCK_SIZE);
            prisms.push(Prism::new(from, along, [half * BLOCK_SIZE; 2], true));
            return Self {
                prisms,
                tiers,
                middle: from + along * 0.5,
                wide: (long / 2.0 + half) * BLOCK_SIZE,
            };
        }
        let foot = Vec3::new(x + 0.5, y, z + 0.5) * BLOCK_SIZE;
        let high = tree.size as f32 * BLOCK_SIZE;
        // What is by chance about this tree, and is always the same.
        let [x, y, z] = tree.foot.map(|n| n as u64);
        let mut rng = Rng::new(x << 40 | y << 20 | z);
        let mut any = move || rng.below(1000) as f32 / 1000.0;
        let root = foot - UP * ROOTS;
        let mut widest = 0.27;
        if tree.kind == TreeKind::Post {
            let up = UP * (high + ROOTS);
            prisms.push(Prism::new(root, up, [0.25, 0.22], true));
        } else if tree.kind == TreeKind::Bush {
            // The upper one bulges out of the lower one, so that it looks round.
            for (low, wide) in [(0.15, 0.9), (high * 0.5, 0.68)] {
                tiers.push(Tier::new(foot, [low, high * 0.8 + low * 0.3], wide, any()));
            }
            widest = 0.9;
        } else if let Some((crown, _)) = tree.crown() {
            let from = crown as f32 * BLOCK_SIZE;
            if from > 0.0 {
                let up = UP * (from + ROOTS + 0.6);
                prisms.push(Prism::new(root, up, [0.27, 0.17], false));
            }
            let count = ((high - from) / 0.95).round().max(2.0) as usize;
            let each = (high - from) / count as f32;
            for i in 0..count {
                let low = from + each * i as f32;
                // Each reaches into the one above it.
                let top = (low + each * 1.75).min(high + 0.1);
                let wide = (tree.reach(low / BLOCK_SIZE) + 0.35) * BLOCK_SIZE;
                tiers.push(Tier::new(foot, [low, top], wide, any()));
                widest = wide.max(widest);
            }
        } else {
            // Broken off, with some stumps of branches.
            let thin = if high > 1.5 { 0.13 } else { 0.25 };
            let up = UP * (high + ROOTS);
            prisms.push(Prism::new(root, up, [0.27, thin], true));
            for i in 0..tree.size / 3 {
                let from = foot + UP * (1.7 + i as f32 * 0.62);
                if from.y < foot.y + high - 0.2 {
                    let out = turn(any()) * (0.35 + 0.3 * any()) + UP * 0.12;
                    prisms.push(Prism::new(from, out, [0.05, 0.02], false));
                    widest = 0.7;
                }
            }
        }
        Self {
            prisms,
            tiers,
            middle: foot,
            wide: widest,
        }
    }

    /// Its middle, and nothing of it is further from there than so much, along x and z.
    pub(in crate::level) fn around(&self) -> (Vec3, f32) {
        (self.middle, self.wide)
    }

    /// Whether a line from here so many metres in this direction comes near it at all.
    fn is_near(&self, from: Vec3, direction: Vec3, most: f32) -> bool {
        let (x, z) = (self.middle.x - from.x, self.middle.z - from.z);
        let along = direction.x * direction.x + direction.z * direction.z;
        let nearest = match along > 0.0 {
            true => ((x * direction.x + z * direction.z) / along).clamp(0.0, most),
            false => 0.0,
        };
        let (x, z) = (x - direction.x * nearest, z - direction.z * nearest);
        x * x + z * z <= self.wide * self.wide
    }

    /// Where something that flies along `direction`, which is one long, comes into it before it
    /// has gone `most` metres: how far that is, straight out of the side there, and what it is.
    pub fn first_hit(&self, from: Vec3, direction: Vec3, most: f32) -> Option<(f32, Vec3, Block)> {
        if !self.is_near(from, direction, most) {
            return None;
        }
        let mut nearest = None;
        let mut most = most;
        let mut try_face = |corners, out, block| {
            if let Some((away, normal)) = meets(corners, out, from, direction)
                && away < most
            {
                most = away;
                nearest = Some((away, normal, block));
            }
        };
        for prism in &self.prisms {
            for i in 0..SIDES {
                let ([a, b, c, d], out) = prism.side(i);
                try_face([a, b, c], out, Block::Bark);
                try_face([a, c, d], out, Block::Bark);
                for second in [false, true].into_iter().filter(|_| prism.has_ends) {
                    let (corners, out) = prism.end(second, i);
                    try_face(corners, out, Block::Bark);
                }
            }
        }
        for tier in &self.tiers {
            let middle = tier.foot + UP * ((tier.low + tier.top) / 2.0);
            let half = (tier.top - tier.low) / 2.0 + 0.12;
            let to = middle - from;
            let off = to - direction * to.dot(direction);
            if off.dot(off) > tier.wide * tier.wide + half * half {
                continue;
            }
            for i in 0..TIPS * 2 {
                for (corners, out) in [tier.above(i), tier.below(i)] {
                    try_face(corners, out, Block::Needles);
                }
            }
        }
        nearest
    }
}

/// How far away the front of a triangle is met, and straight out of it.
fn meets([a, b, c]: [Vec3; 3], out: Vec3, from: Vec3, direction: Vec3) -> Option<(f32, Vec3)> {
    let (one, two) = (b - a, c - a);
    let normal = one.cross(two);
    let (normal, one, two) = match normal.dot(out) < 0.0 {
        true => (normal * -1.0, two, one),
        false => (normal, one, two),
    };
    let against = -normal.dot(direction);
    if against <= 0.0 {
        return None;
    }
    let to = from - a;
    let away = to.dot(normal) / against;
    let across = to.cross(direction);
    let u = two.dot(across) / against;
    let v = -one.dot(across) / against;
    // A little more than the triangle, so that nothing slips through between two of them.
    let is_inside = u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001;
    (away >= 0.0 && is_inside).then(|| (away, normal.normalized()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(kind: TreeKind, size: i32) -> (Shape, Vec3) {
        let foot = [10, 2, 10];
        let shape = Shape::of(&Tree { kind, foot, size });
        (shape, Vec3::new(5.25, 1.0, 5.25))
    }

    /// From every side, at these heights and so far beside the middle.
    fn shots(shape: &Shape, foot: Vec3, high: f32, aside: f32) -> Vec<Option<(f32, Vec3, Block)>> {
        let from_side = |i: i32| {
            let out = turn(i as f32 / 97.0);
            let right = Vec3::new(out.z, 0.0, -out.x);
            let from = foot + out * 6.0 + right * aside + UP * high;
            shape.first_hit(from, out * -1.0, 100.0)
        };
        (0..97).map(from_side).collect()
    }

    #[test]
    fn shots_hit_the_round_trunk_and_not_the_corners_of_its_block() {
        for (kind, thick) in [
            (TreeKind::Pine, [0.25, 0.18]),
            (TreeKind::Post, [0.24, 0.21]),
        ] {
            let (shape, foot) = tree(kind, 14);
            for (high, thick) in [(0.3, thick[0]), (2.9, thick[1])] {
                for hit in shots(&shape, foot, high, 0.0) {
                    let (away, normal, block) = hit.unwrap();
                    assert!((away - (6.0 - thick)).abs() < 0.03, "{kind:?}: {away}");
                    assert_eq!(block, Block::Bark);
                    assert!(normal.y.abs() < 0.1 && (normal.length() - 1.0).abs() < 1e-3);
                }
                // The corners of a block are 35 cm from its middle.
                for aside in [thick + 0.04, -thick - 0.04, 0.34] {
                    let hits = shots(&shape, foot, high, aside);
                    assert!(hits.iter().all(Option::is_none), "{kind:?} at {aside}");
                }
                let hits = shots(&shape, foot, high, thick * 0.8);
                assert!(hits.iter().all(Option::is_some), "{kind:?}");
            }
        }
    }

    #[test]
    fn every_place_on_a_tree_can_be_hit_right_there() {
        for (kind, size) in [
            (TreeKind::Pine, 18),
            (TreeKind::Spruce, 5),
            (TreeKind::Bush, 3),
            (TreeKind::Dead, 9),
            (
                TreeKind::Log {
                    along_x: true,
                    thick: 2,
                },
                7,
            ),
            (
                TreeKind::Log {
                    along_x: false,
                    thick: 1,
                },
                5,
            ),
        ] {
            let (shape, _) = tree(kind, size);
            let mut faces = Vec::new();
            for prism in &shape.prisms {
                for i in 0..SIDES {
                    let ([a, b, c, _], out) = prism.side(i);
                    faces.push(([a, b, c], out));
                    if prism.has_ends {
                        faces.extend([prism.end(false, i), prism.end(true, i)]);
                    }
                }
            }
            for tier in &shape.tiers {
                faces.extend((0..TIPS * 2).flat_map(|i| [tier.above(i), tier.below(i)]));
            }
            for (corners, out) in faces {
                let [a, b, c] = corners;
                let middle = (a + b + c) * (1.0 / 3.0);
                let normal = (b - a).cross(c - a).normalized();
                let normal = if normal.dot(out) < 0.0 {
                    normal * -1.0
                } else {
                    normal
                };
                let hit = shape.first_hit(middle + normal * 0.01, normal * -1.0, 1.0);
                let (away, found, _) = hit.unwrap_or_else(|| panic!("{kind:?} at {middle:?}"));
                assert!((away - 0.01).abs() < 1e-3, "{kind:?}: {away}");
                assert!((found - normal).length() < 1e-2);
                // Not from behind, or somebody among the twigs could not shoot out.
                let out = meets(corners, out, middle - normal * 0.01, normal);
                assert_eq!(out, None);
            }
        }
    }
}
