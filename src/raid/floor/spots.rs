//! Where there is room on the floor for something.

use std::cell::RefCell;
use std::collections::HashMap;

use backup_sim::level::collision::Body;
use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use crate::render::level::{lift_by, lifts, sheet};
use crate::utils::rotation::Rotation;

/// How far ahead of their feet somebody puts something down, in metres, and how far from there it
/// can lie at most.
const AHEAD: f32 = 0.9;
const AROUND: f32 = 1.6;
/// How far from the place where the other things are.
const SPREAD: f32 = 2.0;
/// From one spot that is tried to the next, and by how much chance puts one before another.
const NEXT: f32 = 0.12;
const CHANCE: f32 = 0.25;
/// Between two things, and between a thing and a wall.
const APART: f32 = 0.03;
/// Below each thing the ground is looked at in as many places that they are this near to each
/// other: no corner of a car can be further than [`APART`] between them.
const LOOKED_AT: f32 = 0.06;
/// How far the ground may be from flat below something, in metres, and how steep it may be.
const UNEVEN: f32 = 0.04;
/// How far the ground may fall away below something that lies on its highest place there.
const HOLLOW: f32 = 0.06;
const STEEP: f32 = 1.1;
/// How many blocks further down things may fall: from the roof of a lorry.
const FALLS: i32 = 8;
/// Rocks are drawn a bit off their blocks.
const ROCKS: f32 = 0.2;
/// The height of the eyes of whoever puts something down, for what they could reach over.
const EYES: f32 = 1.2;
/// Two things as far above each other cannot touch.
const ABOVE: f32 = 0.6;

/// As thin as nothing, and as high as what lies there: to ask whether a place is free.
const fn thin(height: f32) -> Body {
    Body {
        half_width: 0.001,
        height,
    }
}

/// Somebody who puts something down.
#[derive(Clone, Copy, Debug)]
pub struct Giver {
    pub feet: Vec3,
    pub facing: Turn,
}

/// Where something lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// The middle of its underside.
    pub at: Vec3,
    /// How it is turned, and tilted with the ground.
    pub turn: Rotation,
    /// Half as wide and as long as it is.
    pub half: [f32; 2],
}

impl Spot {
    /// Along its width and its length, seen from above.
    fn axes(&self) -> [Vec3; 2] {
        [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)].map(|axis| self.turn.turn(axis))
    }

    /// How far it reaches from its middle.
    pub fn reach(&self) -> f32 {
        self.half[0].hypot(self.half[1])
    }

    /// Whether the two are in each other, or nearer than `apart`.
    pub fn meets(&self, other: &Self, apart: f32) -> bool {
        let to = other.at - self.at;
        if to.y.abs() > ABOVE || to.length() > self.reach() + other.reach() + apart {
            return false;
        }
        let along = |spot: &Self, axis: Vec3| {
            let [right, ahead] = spot.axes();
            spot.half[0] * right.dot(axis).abs() + spot.half[1] * ahead.dot(axis).abs()
        };
        // Two rectangles are apart if they are along a side of one of them.
        let mut axes = self.axes().into_iter().chain(other.axes());
        axes.all(|axis| {
            let axis = Vec3::new(axis.x, 0.0, axis.z).normalized();
            to.dot(axis).abs() < along(self, axis) + along(other, axis) + apart
        })
    }
}

/// The ground around somebody who puts something down.
struct Ground<'a> {
    level: &'a Level,
    /// How high they stand.
    feet: f32,
    /// What was looked at before. Every thing is tried in hundreds of places.
    known: RefCell<HashMap<[i32; 2], Option<Top>>>,
}

/// The top of a block that something can lie on.
#[derive(Clone, Copy)]
struct Top {
    /// How high it is to the rules, in metres, and how much higher it is drawn.
    high: f32,
    lifts: [[f32; 3]; 3],
    /// Whether a cliff stands on its sides: to the left, right, front and back.
    cliffs: [bool; 4],
}

impl<'a> Ground<'a> {
    fn new(level: &'a Level, feet: f32) -> Self {
        Self {
            level,
            feet,
            known: RefCell::default(),
        }
    }

    /// The nearest top below their feet, or a block above them, if something can lie there.
    fn top(&self, x: i32, z: i32) -> Option<Top> {
        if let Some(top) = self.known.borrow().get(&[x, z]) {
            return *top;
        }
        let top = self.find_top(x, z);
        self.known.borrow_mut().insert([x, z], top);
        top
    }

    fn find_top(&self, x: i32, z: i32) -> Option<Top> {
        let from = ((self.feet + 0.05) / BLOCK_SIZE).floor() as i32 + 1;
        let block = |y: i32| self.level.block([x, y, z]);
        if block(from).is_solid() {
            return None;
        }
        let mut below = (from - FALLS - 1..from).rev();
        let y = below.find(|y| block(*y).is_solid())?;
        let is_firm = !matches!(
            block(y),
            Block::Rail | Block::Fence | Block::Brink | Block::Lake | Block::Needles | Block::Bark
        );
        // One block of rock is a slope, and two are a cliff.
        let is_cliff = |[dx, dz]: [i32; 2]| {
            let mut above = (1..=2).map(|up| self.level.block([x + dx, y + up, z + dz]));
            self.level.has_sky && above.all(|block| block == Block::Rock)
        };
        is_firm.then(|| Top {
            high: (y + 1) as f32 * BLOCK_SIZE,
            lifts: lifts(self.level, [x, y, z]),
            cliffs: [[-1, 0], [1, 0], [0, -1], [0, 1]].map(is_cliff),
        })
    }

    /// How high the ground is drawn at a place, and how high it is to the rules. None if nothing
    /// can lie there.
    fn at(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let cell = [x, z].map(|n| (n / BLOCK_SIZE).floor());
        let top = self.top(cell[0] as i32, cell[1] as i32)?;
        let [right, back] = [x - cell[0] * BLOCK_SIZE, z - cell[1] * BLOCK_SIZE];
        let to_sides = [right, BLOCK_SIZE - right, back, BLOCK_SIZE - back];
        let mut sides = top.cliffs.iter().zip(to_sides);
        if sides.any(|(is_cliff, away)| *is_cliff && away < ROCKS) {
            return None;
        }
        let off = |sx: i32, sz: i32| top.lifts[(sx + 1) as usize][(sz + 1) as usize];
        Some((top.high + lift_by(Vec3::new(x, top.high, z), off), top.high))
    }
}

/// Something of this size at a place, turned by so many degrees, if there is room for it on firm
/// and even ground, less than `most` above or below whoever puts it down, and beside the `others`.
fn lies(
    ground: &Ground,
    [x, z]: [f32; 2],
    [wide, high, long]: [f32; 3],
    degrees: f32,
    most: f32,
    others: &[Spot],
) -> Option<Spot> {
    let level = ground.level;
    let half = [wide / 2.0, long / 2.0];
    let turn = Rotation::about(1, degrees);
    let [right, back] =
        [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)].map(|axis| turn.turn(axis));
    let at = |u: f32, v: f32| {
        let at = right * u + back * v;
        ground.at(x + at.x, z + at.z).map(|(drawn, _)| drawn)
    };
    // The plane through its corners.
    let corner = |u: f32, v: f32| at(u * half[0], v * half[1]);
    let corners = [
        corner(-1.0, -1.0)?,
        corner(1.0, -1.0)?,
        corner(1.0, 1.0)?,
        corner(-1.0, 1.0)?,
    ];
    let [a, b, c, d] = corners;
    let (up_right, up_back) = ((b + c - a - d) / 2.0 / wide, (c + d - a - b) / 2.0 / long);
    let middle = corners.iter().sum::<f32>() / 4.0;
    if up_right.hypot(up_back) > STEEP || (middle - ground.feet).abs() - UNEVEN > most {
        return None;
    }
    let tilt = Vec3::new(up_right, 0.0, up_back);
    let normal = Vec3::new(0.0, 1.0, 0.0) - right * tilt.x - back * tilt.z;
    let normal = normal.normalized();
    let axis = Vec3::new(0.0, 1.0, 0.0).cross(normal);
    let steep = axis.length().atan2(normal.y).to_degrees();
    let mut spot = Spot {
        at: Vec3::new(x, middle, z),
        turn: turn.then(Rotation::of_one(axis.normalized() * steep)),
        half,
    };
    // Before the slow part, and again where it lies in the end.
    let is_free = |spot: &Spot| !others.iter().any(|other| spot.meets(other, APART));
    if !is_free(&spot) {
        return None;
    }
    let (mut highest, mut lowest) = (0.0f32, 0.0f32);
    let steps = half.map(|half| ((half + APART) * 2.0 / LOOKED_AT).ceil().max(1.0) as i32);
    for i in 0..=steps[0] {
        for j in 0..=steps[1] {
            let along = |n: i32, axis: usize| {
                (n as f32 / steps[axis] as f32 * 2.0 - 1.0) * (half[axis] + APART)
            };
            let (u, v) = (along(i, 0), along(j, 1));
            let place = Vec3::new(x, 0.0, z) + right * u + back * v;
            let (drawn, top) = ground.at(place.x, place.z)?;
            let over = drawn - (middle + up_right * u + up_back * v);
            let is_below = u.abs() <= half[0] && v.abs() <= half[1];
            if over > UNEVEN || (is_below && over < -UNEVEN) {
                return None;
            }
            if is_below {
                highest = highest.max(over);
                lowest = lowest.min(over);
                if highest - lowest > HOLLOW {
                    return None;
                }
            }
            let place = Vec3::new(place.x, top, place.z);
            if thin(high.max(0.3)).is_stuck(level, place) {
                return None;
            }
        }
    }
    spot.at.y += highest;
    // A stream is only as deep as a hand, but one cannot see through it.
    let under = spot.at - Vec3::new(0.0, highest + BLOCK_SIZE / 2.0, 0.0);
    if level.block_at(under) == Block::Water {
        spot.at.y = spot.at.y.max(sheet(level, middle) - high / 2.0);
    }
    is_free(&spot).then_some(spot)
}

/// A spot for something of this size (as wide, high and long as it is, in metres) in front of
/// `giver`, near `place`, and beside all the `others`. `seed` says which one of several it is.
/// None if there is none.
pub fn find(
    level: &Level,
    giver: Giver,
    place: Vec3,
    size: [f32; 3],
    others: &[Spot],
    seed: u64,
) -> Option<Spot> {
    let mut rng = Rng::new(seed);
    let mut part = || rng.below(1 << 16) as f32 / 65536.0;
    let degrees = part() * 360.0;
    let (sin, cos) = giver.facing.sin_cos();
    let ahead = giver.feet + Vec3::new(sin, 0.0, -cos) * AHEAD;
    let mut out = ahead - place;
    out.y = 0.0;
    let near = place + out.normalized() * out.length().min(SPREAD);
    let steps = (AROUND / NEXT) as i32;
    let around = (-steps..=steps).flat_map(|i| (-steps..=steps).map(move |j| (i, j)));
    let mut tried: Vec<(f32, [f32; 2])> = around
        .map(|(i, j)| [i, j].map(|n| n as f32 * NEXT))
        .map(|[x, z]| (x.hypot(z) + part() * CHANCE, [near.x + x, near.z + z]))
        .filter(|(far, _)| *far < AROUND)
        .collect();
    tried.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    let eyes = giver.feet + Vec3::new(0.0, EYES, 0.0);
    // Along the walls where there is little room, as on stairs.
    let turns = [degrees, degrees + 90.0, 0.0, 90.0];
    let ground = Ground::new(level, giver.feet.y);
    let mut best: Option<(f32, Spot)> = None;
    for (far, at) in tried {
        // Nothing that comes now can be better.
        if best.as_ref().is_some_and(|(cost, _)| *cost <= far) {
            break;
        }
        let most = best.as_ref().map_or(f32::MAX, |(cost, _)| cost - far);
        let spots = turns.iter();
        let spots = spots.filter_map(|degrees| lies(&ground, at, size, *degrees, most, others));
        let above = Vec3::new(0.0, 0.1, 0.0);
        let mut spots = spots.filter(|spot| level.is_seen(eyes, spot.at + above));
        let Some(spot) = spots.next() else { continue };
        let is_wet = level.block_at(spot.at - Vec3::new(0.0, 0.2, 0.0)) == Block::Water;
        let cost = far + (spot.at.y - giver.feet.y).abs() + if is_wet { 1.0 } else { 0.0 };
        if best.as_ref().is_none_or(|(least, _)| cost < *least) {
            best = Some((cost, spot));
        }
    }
    best.map(|(_, spot)| spot)
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Paths;
    use backup_sim::level::rooms::test_room;
    use backup_sim::player::BODY;

    use super::*;
    use crate::content::maps;
    use crate::render::level::lift;

    /// About as large as a rifle, a backpack, a helmet, a plate, a magazine, a bandage and a few
    /// rounds.
    const SIZES: [[f32; 3]; 7] = [
        [0.28, 0.06, 0.88],
        [0.28, 0.11, 0.48],
        [0.24, 0.28, 0.26],
        [0.3, 0.07, 0.25],
        [0.19, 0.04, 0.09],
        [0.07, 0.03, 0.07],
        [0.07, 0.01, 0.12],
    ];
    const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

    fn levels() -> Vec<(&'static str, Level)> {
        let open = maps::open().unwrap().iter().filter(|map| map.is_open());
        let maps = open.map(|map| (map.id, map.build(3).unwrap()));
        let mut all: Vec<_> = maps.collect();
        assert!(all.len() >= 3, "{}", all.len());
        all.push(("test_room", test_room(1)));
        all
    }

    fn put(level: &Level, giver: Giver, many: usize, seed: u64) -> Vec<Option<Spot>> {
        let mut spots: Vec<Option<Spot>> = Vec::new();
        for i in 0..many {
            let others: Vec<Spot> = spots.iter().flatten().copied().collect();
            let size = SIZES[i % SIZES.len()];
            let seed = seed + i as u64;
            spots.push(find(level, giver, giver.feet, size, &others, seed));
        }
        spots
    }

    /// Some of the places on a level where one can stand, and somebody who looks anywhere there.
    fn givers(level: &Level, many: usize) -> Vec<Giver> {
        let mut rng = Rng::new(9);
        let places: Vec<Vec3> = Paths::new(level, BODY).places().collect();
        let givers = (0..many).map(|_| Giver {
            feet: places[rng.below(places.len() as u32) as usize],
            facing: Turn(rng.below(1 << 16) as u16),
        });
        givers.collect()
    }

    /// Whether a place on the ground is in a car, by the car alone.
    fn is_in_car(level: &Level, at: Vec3) -> bool {
        level.cars.iter().any(|car| {
            let [ahead, right] = car.axes();
            let [wide, long] = car.kind.size();
            let to = at - car.at;
            to.y.abs() < 1.0 && to.dot(right).abs() < wide / 2.0 && to.dot(ahead).abs() < long / 2.0
        })
    }

    #[test]
    fn nothing_lies_in_anything_or_over_an_edge_on_any_map() {
        for (name, level) in levels() {
            let (mut missing, mut all) = (0, 0);
            for (n, giver) in givers(&level, 60).into_iter().enumerate() {
                let spots = put(&level, giver, SIZES.len(), n as u64 * 100);
                all += spots.len();
                missing += spots.iter().filter(|spot| spot.is_none()).count();
                let spots: Vec<Spot> = spots.into_iter().flatten().collect();
                for (i, spot) in spots.iter().enumerate() {
                    let near = |other: &Spot| spot.meets(other, 0.0);
                    assert!(!spots[..i].iter().any(near), "{name}: {giver:?} {spots:?}");
                    let mut far = spot.at - giver.feet;
                    far.y = 0.0;
                    assert!(far.length() < AHEAD + AROUND, "{name}: {giver:?} {spot:?}");
                    check(name, &level, spot);
                }
            }
            // Only where one can hardly stand oneself.
            assert!(
                missing * 50 < all,
                "{name}: {missing} of {all} have no place"
            );
        }
    }

    /// Every other centimetre of it is on the ground, and nothing else is there.
    fn check(name: &str, level: &Level, spot: &Spot) {
        // Trunks, and spruces down to the ground.
        let near = level.trees.iter().filter(|tree| {
            let [x, _, z] = tree.foot.map(|n| (n as f32 + 0.5) * BLOCK_SIZE);
            (x - spot.at.x).abs() + (z - spot.at.z).abs() < 4.0
        });
        let trees: Vec<_> = near.flat_map(|tree| tree.uprights()).collect();
        let is_in_tree = |at: Vec3| {
            trees.iter().any(|part| {
                let is_beside = part.foot.y < at.y + 0.1 && at.y < part.top;
                is_beside && part.out_to(at).length() < part.thick
            })
        };
        let steps = spot.half.map(|half| (half * 100.0).ceil() as i32);
        for i in -steps[0]..=steps[0] {
            for j in -steps[1]..=steps[1] {
                let [u, v] = [(i, 0), (j, 1)]
                    .map(|(n, axis): (i32, usize)| n as f32 / steps[axis] as f32 * spot.half[axis]);
                let at = spot.at + spot.turn.turn(Vec3::new(u, 0.0, v));
                // The top of the block below, which can be drawn as a slope up to the next one.
                let mut top = ((at.y - 0.02) / BLOCK_SIZE).ceil() * BLOCK_SIZE + BLOCK_SIZE;
                // Twigs over it are not the ground. Whether it is in them is looked at below.
                let is_ground = |block: Block| block.is_solid() && block != Block::Needles;
                while !is_ground(level.block_at(Vec3::new(at.x, top - 0.1, at.z))) {
                    top -= BLOCK_SIZE;
                }
                let ground = Vec3::new(at.x, top, at.z);
                let under = level.block_at(ground - UP * 0.1);
                let drawn = top + lift(level, ground);
                // Half of it is under water, and the lake can be half a metre deep there.
                let most = match under {
                    Block::Water => sheet(level, drawn),
                    _ => drawn,
                };
                assert!(
                    (drawn - 0.11..most + 0.11).contains(&at.y),
                    "{name}: {spot:?} is at {at:?}, and {under:?} at {drawn}"
                );
                let is_free = !level.block_at(ground + UP * 0.1).is_solid();
                assert!(is_free && !is_in_tree(ground), "{name}: {spot:?} at {at:?}");
                assert!(!is_in_car(level, ground), "{name}: {spot:?} is in a car");
            }
        }
    }

    #[test]
    fn it_is_the_same_every_time_and_not_the_same_for_every_raid() {
        let level = test_room(1);
        let giver = givers(&level, 1)[0];
        assert_eq!(put(&level, giver, 20, 5), put(&level, giver, 20, 5));
        assert_ne!(put(&level, giver, 20, 5), put(&level, giver, 20, 6));
    }

    /// As much as one can carry, and more.
    #[test]
    fn there_is_room_for_many_things_in_one_place() {
        let mut level = Level::filled([24, 6, 24], Block::Air);
        level.fill([0, 0, 0], [24, 1, 24], Block::Floor);
        let giver = Giver {
            feet: Vec3::new(6.0, 0.5, 6.0),
            facing: Turn::from_degrees(30.0),
        };
        let spots = put(&level, giver, 40, 1);
        assert_eq!(spots.iter().flatten().count(), 40);
        // The first is where one looks when one puts it down.
        let first = spots[0].unwrap();
        let (sin, cos) = giver.facing.sin_cos();
        let to = first.at - giver.feet;
        assert!(to.dot(Vec3::new(sin, 0.0, -cos)) > 0.5, "{first:?}");
    }

    #[test]
    fn it_lies_on_a_step_and_falls_off_a_crate_that_is_too_small() {
        let mut level = Level::filled([24, 12, 24], Block::Air);
        level.fill([0, 0, 0], [24, 1, 24], Block::Floor);
        // Stairs up along x, and a crate.
        for i in 0..6 {
            level.fill([10 + i, 1, 4], [16, 2 + i, 8], Block::Concrete);
        }
        level.set([4, 1, 16], Block::Crate);
        let rifle = SIZES[0];
        let give = |x, y, z, degrees| {
            let feet = Vec3::new(x, y, z);
            let facing = Turn::from_degrees(degrees);
            find(&level, Giver { feet, facing }, feet, rifle, &[], 7).unwrap()
        };
        let on_stairs = give(6.25, 2.0, 3.0, 90.0);
        assert!(
            on_stairs.at.x > 5.0 && on_stairs.at.y >= 1.0,
            "{on_stairs:?}"
        );
        check("stairs", &level, &on_stairs);
        let beside = give(2.25, 1.0, 8.25, 0.0);
        assert_eq!(beside.at.y, 0.5, "{beside:?}");
        check("crate", &level, &beside);
    }

    #[test]
    fn it_does_not_lie_behind_a_wall() {
        let mut level = Level::filled([24, 6, 24], Block::Air);
        level.fill([0, 0, 0], [24, 1, 24], Block::Floor);
        level.fill([12, 1, 0], [13, 6, 24], Block::Concrete);
        let giver = Giver {
            feet: Vec3::new(5.6, 0.5, 6.0),
            facing: Turn::from_degrees(90.0),
        };
        for spot in put(&level, giver, 20, 3).into_iter().flatten() {
            assert!(spot.at.x < 6.0, "{spot:?}");
        }
    }

    /// Not each on its own floor, but all of it on the slope.
    #[test]
    fn it_is_tilted_with_the_ground() {
        let mut level = Level::filled([24, 12, 24], Block::Air);
        level.has_sky = true;
        for x in 0..24 {
            level.fill(
                [x, 0, 0],
                [x + 1, 1 + (x - 8).clamp(0, 4), 24],
                Block::Grass,
            );
        }
        let feet = Vec3::new(4.75, 1.5, 6.0);
        let giver = Giver {
            feet,
            facing: Turn::from_degrees(90.0),
        };
        let spots = put(&level, giver, 7, 1);
        let up = |spot: &Spot| spot.turn.turn(UP);
        let tilted = spots.iter().flatten().filter(|spot| up(spot).x < -0.3);
        assert!(tilted.count() > 0, "{spots:?}");
        for spot in spots.iter().flatten() {
            check("slope", &level, spot);
        }
    }
}
