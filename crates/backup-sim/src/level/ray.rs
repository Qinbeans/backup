//! What is straight ahead.

use super::clouds::HIDES_FROM_ENEMIES;
use super::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// No level is this many blocks across.
const MOST: usize = 4096;

/// Where something that flies straight ends up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub at: Vec3,
    /// Straight out of the side that was hit.
    pub normal: Vec3,
    pub block: Block,
}

impl Level {
    /// Whether light gets from one place in the open to another. Trees are as wide as their
    /// blocks to it, which is enough for shadows, and it takes no notice of cars.
    pub fn is_open(&self, from: Vec3, to: Vec3) -> bool {
        self.is_open_but(from, to, |_| false)
    }

    /// How many metres of the clouds are between two places, where there are any.
    pub fn clouds_between(&self, from: Vec3, to: Vec3) -> f32 {
        self.clouds.map_or(0.0, |all| all.now().between(from, to))
    }

    /// Whether an enemy whose eyes are at `from` sees what is at `to`. In the clouds they see no
    /// further than people do.
    pub fn is_seen_by_enemies(&self, from: Vec3, to: Vec3) -> bool {
        self.clouds_between(from, to) < HIDES_FROM_ENEMIES && self.is_seen(from, to)
    }

    /// Whether no ground and nothing that was built is between two places in the open. Trees and
    /// cars do not matter.
    pub fn is_open_land(&self, from: Vec3, to: Vec3) -> bool {
        self.is_open_but(from, to, Block::is_tree)
    }

    /// Whether one can see from one place in the open to another.
    pub fn is_seen(&self, from: Vec3, to: Vec3) -> bool {
        let away = to - from;
        let (direction, most) = (away.normalized(), away.length());
        self.is_open_but(from, to, Block::is_tree)
            && self.first_tree(from, direction, most).is_none()
            && (self.hulls.iter()).all(|car| car.first_hit(from, direction, most).is_none())
    }

    /// The first tree within so many metres: how far away it is hit, and where and what that is.
    fn first_tree(&self, from: Vec3, direction: Vec3, most: f32) -> Option<(f32, Vec3, Block)> {
        let mut most = most;
        let mut nearest = None;
        for (away, trees) in self.scattered.along(from, direction) {
            if away > most {
                break;
            }
            for tree in trees {
                let met = self.shapes[usize::from(*tree)].first_hit(from, direction, most);
                if let Some(met) = met {
                    most = met.0;
                    nearest = Some(met);
                }
            }
        }
        nearest
    }

    fn is_open_but(&self, from: Vec3, to: Vec3, but: impl Fn(Block) -> bool) -> bool {
        let away = to - from;
        let most = away.length();
        let mut ray = Ray::new(from, away.normalized());
        for _ in 0..MOST {
            if ray.go_on() >= most {
                return true;
            }
            let block = self.block(ray.cell);
            if block.stops_sight() && !but(block) {
                return false;
            }
        }
        true
    }

    /// What stops a shot from `from`, which has to be in the open, along `direction`: the first
    /// block, or a tree or a car as it is drawn. A level is walled in by [`Level::block`], so there always
    /// is one, but for the sky and for land that goes on: what is hit there is air.
    pub fn first_hit(&self, from: Vec3, direction: Vec3) -> Hit {
        self.first_hit_within(from, direction, f32::INFINITY)
    }

    /// The same for what flies no further than so many metres: there it ends in the air.
    pub fn first_hit_within(&self, from: Vec3, direction: Vec3, within: f32) -> Hit {
        let mut ray = Ray::new(from, direction);
        let mut distance = 0.0;
        for _ in 0..MOST {
            distance = ray.go_on();
            if distance > within {
                let (at, normal, block) = (from + direction * within, Vec3::ZERO, Block::Air);
                return self.first_beside(from, direction, within).unwrap_or(Hit {
                    at,
                    normal,
                    block,
                });
            }
            let is_gone = (direction.y >= 0.0 && self.is_sky(ray.cell)) || self.is_beyond(ray.cell);
            let block = self.block(ray.cell);
            if is_gone || (block.stops_shots() && !block.is_tree()) {
                break;
            }
        }
        if let Some(hit) = self.first_beside(from, direction, distance) {
            return hit;
        }
        let mut normal = Vec3::ZERO;
        normal[ray.axis] = if direction[ray.axis] > 0.0 { -1.0 } else { 1.0 };
        let mut at = from;
        if distance.is_finite() {
            at += direction * distance;
        }
        Hit {
            at,
            normal,
            block: self.block(ray.cell),
        }
    }

    /// The first tree or car within so many metres.
    fn first_beside(&self, from: Vec3, direction: Vec3, most: f32) -> Option<Hit> {
        let mut met = None;
        let mut most = most;
        if let Some((away, normal, block)) = self.first_tree(from, direction, most) {
            most = away;
            let at = from + direction * away;
            met = Some(Hit { at, normal, block });
        }
        for car in &self.hulls {
            if let Some((away, normal)) = car.first_hit(from, direction, most) {
                most = away;
                let (at, block) = (from + direction * away, Block::Rust);
                met = Some(Hit { at, normal, block });
            }
        }
        met
    }
}

/// From cell to cell along a straight line.
struct Ray {
    from: Vec3,
    direction: Vec3,
    cell: Cell,
    /// Along which it came into this cell.
    axis: usize,
}

impl Ray {
    fn new(from: Vec3, direction: Vec3) -> Self {
        let cell = [0, 1, 2].map(|axis| (from[axis] / BLOCK_SIZE).floor() as i32);
        Self {
            from,
            direction,
            cell,
            axis: 1,
        }
    }

    /// Into the next cell. Returns how far from the start that begins.
    fn go_on(&mut self) -> f32 {
        // The side of this cell that is reached first.
        let mut distance = f32::INFINITY;
        for along in 0..3 {
            let speed = self.direction[along];
            if speed == 0.0 {
                continue;
            }
            let side = (self.cell[along] + i32::from(speed > 0.0)) as f32 * BLOCK_SIZE;
            let away = ((side - self.from[along]) / speed).max(0.0);
            if away < distance {
                (self.axis, distance) = (along, away);
            }
        }
        self.cell[self.axis] += if self.direction[self.axis] > 0.0 {
            1
        } else {
            -1
        };
        distance
    }
}

wire!(struct Hit { at, normal, block });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::rng::Rng;

    /// 4 m each way, with a crate at x 2.0 to 2.5, y 1.0 to 1.5, z 2.0 to 2.5.
    fn room() -> Level {
        let mut level = Level::filled([8, 8, 8], Block::Air);
        level.set([4, 2, 4], Block::Crate);
        level
    }

    #[test]
    fn hits_every_side_of_a_block() {
        let middle = Vec3::new(2.25, 1.25, 2.25);
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let mut out = Vec3::ZERO;
                out[axis] = side;
                let hit = room().first_hit(middle + out, out * -1.0);
                assert_eq!((hit.block, hit.normal), (Block::Crate, out));
                assert!((hit.at - (middle + out * 0.25)).length() < 1e-5, "{hit:?}");
            }
        }
    }

    #[test]
    fn nothing_is_shot_through() {
        let mut rng = Rng::new(3);
        let from = Vec3::new(1.0, 1.2, 1.1);
        for _ in 0..2000 {
            let mut part = || rng.below(2001) as f32 / 1000.0 - 1.0;
            let direction = Vec3::new(part(), part(), part()).normalized();
            if direction == Vec3::ZERO {
                continue;
            }
            let hit = room().first_hit(from, direction);
            let away = (hit.at - from).length();
            let open = |far: f32| {
                let at = from + direction * far;
                let cell = [at.x, at.y, at.z].map(|n| (n / BLOCK_SIZE).floor() as i32);
                !room().block(cell).is_solid()
            };
            assert!((0..100).all(|i| open((away - 0.002) * i as f32 / 100.0)));
            assert!(!open(away + 0.002) || hit.block == Block::Crate, "{hit:?}");
        }
    }

    #[test]
    fn a_shot_into_the_sky_hits_nothing() {
        let mut level = room();
        level.has_sky = true;
        let from = Vec3::new(1.0, 3.0, 1.0);
        let up = level.first_hit(from, Vec3::new(0.6, 0.8, 0.0));
        assert_eq!((up.block, up.at.y), (Block::Air, 4.0));
        let wall = level.first_hit(from, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(wall.block, Block::Concrete);
    }

    #[test]
    fn standing_still_ends_too() {
        room().first_hit(Vec3::new(1.0, 1.0, 1.0), Vec3::ZERO);
    }

    /// A trunk is thinner than the block that keeps bodies out of it.
    #[test]
    fn shots_and_eyes_pass_beside_a_trunk() {
        use crate::level::{Tree, TreeKind};
        let mut level = Level::filled([20, 8, 20], Block::Air);
        for z in 0..20 {
            for y in 0..8 {
                level.set([19, y, z], Block::Concrete);
            }
        }
        level.plant(Tree {
            kind: TreeKind::Post,
            foot: [10, 0, 10],
            size: 8,
        });
        let ahead = Vec3::new(1.0, 0.0, 0.0);
        for (aside, block) in [
            (0.0, Block::Bark),
            (0.19, Block::Bark),
            (-0.28, Block::Concrete),
        ] {
            let from = Vec3::new(1.0, 1.5, 5.25 + aside);
            assert_eq!(level.first_hit(from, ahead).block, block, "{aside}");
            let is_seen = level.is_seen(from, from + ahead * 8.0);
            assert_eq!(is_seen, block == Block::Concrete, "{aside}");
        }
        // The nearest counts, whichever it is.
        level.set([5, 3, 10], Block::Crate);
        let hit = level.first_hit(Vec3::new(1.0, 1.75, 5.25), ahead);
        assert_eq!(hit.block, Block::Crate);
    }
}
