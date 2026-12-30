use std::collections::BTreeSet;
use std::sync::OnceLock;

use super::ground::{FENCE, is_within};
use super::lay::*;
use super::mines::{GALLERIES, KNOTS, MOUTHS};
use super::pit::Part;
use super::*;
use crate::level::Paths;
use crate::level::collision::Body;
use crate::player::{BODY, EYE_HEIGHT};
use crate::utils::angle::Turn;

/// One of them, as each takes a while.
fn one() -> &'static Level {
    static ONE: OnceLock<Level> = OnceLock::new();
    ONE.get_or_init(|| quarry(1))
}

fn land() -> &'static Ground {
    static LAND: OnceLock<Ground> = OnceLock::new();
    LAND.get_or_init(Ground::new)
}

fn stand(spot: Spot) -> Vec3 {
    land().stand(cell(spot))
}

/// The floor of the mines at a knot.
fn knot(number: usize) -> Vec3 {
    let ([x, z], floor) = KNOTS[number];
    Vec3::new(x, floor as f32 * BLOCK_SIZE, z)
}

fn eye(at: Vec3) -> Vec3 {
    at + Vec3::new(0.0, EYE_HEIGHT, 0.0)
}

#[test]
fn it_is_the_same_for_a_seed_and_different_for_others() {
    // Never written out: they are too long for that.
    let (one, other) = (one(), quarry(2));
    assert!(*one == quarry(1));
    assert!(*one != other);
    assert_eq!(one.cars, other.cars, "the cars never move");
    assert_ne!(one.spawn, other.spawn, "one starts at another gate");
}

/// No more than 400 m, and as deep as it says.
#[test]
fn it_is_as_large_as_it_should_be() {
    let [wide, _, long] = SIZE.map(|n| n as f32 * BLOCK_SIZE);
    assert!((300.0..=400.0).contains(&wide) && (300.0..=400.0).contains(&long));
    let deep = stand(GATES[0]).y - stand(START).y;
    assert!((30.0..36.0).contains(&deep), "{deep}");
    let long = mines::long();
    assert!((600.0..1100.0).contains(&long), "{long}");
}

/// Everything on the ground inside the fence, and every place where something is.
#[test]
fn all_of_it_can_be_reached_and_nobody_gets_out() {
    for seed in [1, 2, 3] {
        let level = if seed == 1 { one() } else { &quarry(seed) };
        assert!(!BODY.is_stuck(level, level.spawn), "seed {seed}");
        assert!(BODY.is_held(level, level.spawn), "seed {seed}");
        let paths = Paths::new(level, BODY);
        let edge = FENCE as f32 * BLOCK_SIZE;
        let [wide, _, long] = SIZE.map(|n| n as f32 * BLOCK_SIZE);
        let places: Vec<Vec3> = paths.places().collect();
        for at in &places {
            let is_in = (edge..wide - edge).contains(&at.x) && (edge..long - edge).contains(&at.z);
            assert!(is_in, "seed {seed}: got out to {at:?}");
        }
        assert!(places.len() > 250_000, "seed {seed}: {}", places.len());
        for spot in GATES.into_iter().chain([START]) {
            assert!(
                paths.stands(stand(spot), 4.0).is_some(),
                "seed {seed}: {spot:?}"
            );
        }
        for number in 0..KNOTS.len() {
            let at = paths.stands(knot(number), 3.0);
            let is_there = at.is_some_and(|at| (at.y - knot(number).y).abs() < 1.6);
            assert!(is_there, "seed {seed}: knot {number}: {at:?}");
        }
        for at in &level.arrivals.places {
            assert!(!BODY.is_stuck(level, *at), "seed {seed}: {at:?}");
            assert!(paths.stands(*at, 0.8).is_some(), "seed {seed}: {at:?}");
        }
        assert!(level.arrivals.places.len() > 400, "seed {seed}");
        for one in &level.containers {
            let mut places = places.iter();
            let is_near = places.any(|at| one.away(*at).is_some_and(|away| away < 1.2));
            assert!(is_near, "seed {seed}: {} at {:?}", one.kind, one.at());
        }
    }
}

/// Somebody very large gets everywhere, too: through every gallery and up beside the conveyor.
#[test]
fn enemies_find_their_way_from_every_arrival() {
    let level = one();
    let large = Body {
        half_width: 0.49,
        height: 2.4,
    };
    let mut paths = Paths::new(level, large);
    let to = paths.stands(stand(START), 4.0).unwrap();
    for from in &level.arrivals.places {
        let at = paths.stands(*from, 2.0);
        let far = at.and_then(|at| paths.far(level, at, to));
        assert!(far.is_some_and(|far| far < 900.0), "{from:?}: {far:?}");
    }
    for (from, end, _) in GALLERIES {
        let ends = [from, end].map(|number| paths.stands(knot(number), 3.0).unwrap());
        let straight = (ends[0] - ends[1]).length();
        let far = paths.far(level, ends[0], ends[1]);
        let is_near = far.is_some_and(|far| far < straight * 1.5 + 8.0);
        assert!(is_near, "{from} to {end}: {far:?} for {straight}");
    }
}

/// Down the road, through the mines and out at the top, and all the other ways up.
#[test]
fn one_gets_down_through_the_mines_and_out_again() {
    let level = one();
    let mut paths = Paths::new(level, BODY);
    let mut way = |from: Vec3, to: Vec3, most: f32| {
        let ends = [from, to].map(|at| paths.stands(at, 4.0).unwrap_or(at));
        let far = paths.far(level, ends[0], ends[1]);
        assert!(
            far.is_some_and(|far| far < most),
            "{from:?} to {to:?}: {far:?}"
        );
    };
    let (top, tower) = (KNOTS.len() - 1, plant::TO[0]);
    for gate in GATES {
        way(stand(gate), stand(START), 460.0);
    }
    for mouth in 0..MOUTHS {
        way(stand(START), knot(mouth), 130.0);
        way(knot(mouth), knot(top), 420.0);
    }
    way(knot(top), stand(GATES[0]), 200.0);
    way(knot(12), knot(20), 80.0);
    let belt = |z: i32| Vec3::new(161.0, plant::floor(z) as f32 * BLOCK_SIZE, z as f32 / 2.0);
    way(stand(START), belt(plant::FROM[0] + 2), 90.0);
    way(belt(plant::FROM[0] + 2), belt(tower - 2), 90.0);
    way(belt(tower - 2), stand([180.0, 262.0]), 70.0);
}

/// Every gallery leads on to another one, to the pit or to the top.
#[test]
fn there_is_no_dead_end() {
    for number in 0..KNOTS.len() {
        let ends = GALLERIES.iter().flat_map(|(from, to, _)| [*from, *to]);
        let count = ends.filter(|end| *end == number).count();
        let is_out = number < MOUTHS || [20, 22].contains(&number);
        assert!(count >= if is_out { 1 } else { 2 }, "{number}");
    }
}

/// The conveyor is over the heads of all who walk below it.
#[test]
fn one_walks_below_the_conveyor() {
    for z in plant::FROM[0]..plant::TO[0] {
        let over = plant::floor(z) - 1 - land().high([320, z]);
        assert!(over >= 5, "{z}: {over}");
    }
}

/// How far one is seen, from the land around and from the roads: the air is clear, so only the pit
/// itself keeps it from being a place for long guns. Out of each hundred pairs of places so many see each
/// other over more than a distance.
#[test]
fn sight_is_short() {
    let level = one();
    let paths = Paths::new(level, BODY);
    let part = |at: &Vec3| {
        let column = [at.x, at.z].map(|n| (n / BLOCK_SIZE) as i32);
        let is_top = (land().high(column) as f32 * BLOCK_SIZE - at.y).abs() < 1.1;
        is_top.then(|| land().part(column))
    };
    let of = |wanted: &[Part]| -> Vec<Vec3> {
        let places = paths.places();
        let these = places.filter(|at| part(at).is_some_and(|part| wanted.contains(&part)));
        these.collect()
    };
    let around: Vec<_> = of(&[Part::Around]);
    let edge = around.iter().copied().filter(|at| {
        let spot = [at.x, at.z];
        between(spot, PIT) < pit::ends(spot)[0] + 20.0
    });
    let edge: Vec<_> = edge.collect();
    let down = of(&[Part::Road, Part::Bottom]);
    let mut rng = Rng::new(7);
    for (name, from, to, most) in [
        ("from the edge into the pit", &edge, &down, [5, 4]),
        ("in the pit", &down, &down, [4, 2]),
        ("on the land around", &around, &around, [8, 6]),
    ] {
        const LOOKS: u32 = 20_000;
        let mut far = [0; 2];
        for _ in 0..LOOKS {
            let [a, b] = [from, to].map(|all| eye(all[rng.below(all.len() as u32) as usize]));
            let away = (a - b).length();
            if away > 60.0 && level.is_seen(a, b) {
                far[0] += 1;
                far[1] += u32::from(away > 90.0);
            }
        }
        let share = far.map(|far| far as f32 * 100.0 / LOOKS as f32);
        println!("{name}: {share:.1?} of 100 over 60 and 90 m");
        assert!(
            share[0] < most[0] as f32 && share[1] < most[1] as f32,
            "{name}: {share:?}"
        );
    }
}

/// Pushing on wherever one happens to look, and jumping, over every edge there is: nobody gets
/// stuck, falls through the ground or over the fence, or into something that they cannot leave.
#[test]
fn whoever_falls_gets_away_again() {
    let level = one();
    let paths = Paths::new(level, BODY);
    let known: BTreeSet<[i32; 3]> = (paths.places())
        .map(|at| [at.x, at.y, at.z].map(|n| (n * 2.0).round() as i32))
        .collect();
    let is_known = |at: Vec3| {
        let [x, y, z] = [at.x, at.y, at.z].map(|n| (n * 2.0).round() as i32);
        let mut near = (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| [x + dx, z + dz]));
        near.any(|[x, z]| (-1..=1).any(|dy| known.contains(&[x, y + dy, z])))
    };
    let mut rng = Rng::new(5);
    let mut fell = 0;
    for start in level.arrivals.places.iter().copied() {
        let mut at = start;
        for _ in 0..16 {
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            let jumps = rng.below(3) == 0;
            let before = at.y;
            for step in 0..60 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    (at, _) = BODY.stride(level, at, axis, way * 0.09);
                }
                if jumps && step % 20 < 8 {
                    (at, _) = BODY.slide(level, at, 1, 0.1);
                } else if !BODY.is_held(level, at) {
                    (at, _) = BODY.slide(level, at, 1, -0.16);
                }
                assert!(!BODY.is_stuck(level, at), "stuck at {at:?}");
                let column = [at.x, at.z].map(|n| (n / BLOCK_SIZE) as i32);
                assert!(is_within(column), "got out to {at:?}");
            }
            fell += i32::from(at.y < before - 4.0);
        }
        // Down to where one can walk, however often one falls.
        let mut tries = 0;
        while !(BODY.is_held(level, at) && is_known(at)) {
            tries += 1;
            assert!(tries < 400, "no way on from {at:?}");
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            for _ in 0..40 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    (at, _) = BODY.stride(level, at, axis, way * 0.09);
                }
                if !BODY.is_held(level, at) {
                    (at, _) = BODY.slide(level, at, 1, -0.16);
                }
            }
        }
    }
    assert!(fell > 20, "there are hardly any edges: {fell}");
}

#[test]
fn the_cars_stand_on_the_ground() {
    let level = one();
    for car in &level.cars {
        for part in car.uprights() {
            for (x, z) in [(0.0, 0.0), (0.4, 0.4), (-0.4, -0.4)] {
                let at = Vec3::new(part.foot.x + x, car.at.y + 0.1, part.foot.z + z);
                assert_eq!(level.block_at(at), Block::Air, "{:?} at {at:?}", car.kind);
                let under = level.block_at(at - Vec3::new(0.0, 0.2, 0.0));
                assert!(under.is_solid(), "{:?} over nothing at {at:?}", car.kind);
            }
        }
    }
}

/// Each on level ground, with room for its arm.
#[test]
fn the_diggers_stand_on_the_ground() {
    let mut all = String::new();
    for (spot, to_east) in diggers::DIGGERS {
        let high = |at: [i32; 2]| land().high(at);
        let under: Vec<i32> = diggers::under(spot).map(high).collect();
        let (low, top) = (under.iter().min().unwrap(), under.iter().max().unwrap());
        let [x, z] = cell(spot);
        let way = if to_east { 1 } else { -1 };
        let arm = (5..=12).flat_map(|i| [z - 2, z - 1].map(|z| [x + i * way, z]));
        let arm = arm.map(high).max().unwrap();
        if top - low > 2 || arm > top + 1 {
            all += &format!("{spot:?}: from {low} to {top}, below its arm {arm}\n");
        }
    }
    assert!(all.is_empty(), "{all}");
}

/// Whatever is solid is held by the ground, or by something that is. What hangs from a ceiling is, too.
#[test]
fn nothing_floats() {
    let level = one();
    let [wide, high, long] = SIZE;
    let index = |[x, y, z]: Cell| ((y * long + z) * wide + x) as usize;
    let mut held = vec![false; (wide * high * long) as usize];
    let mut next: Vec<Cell> = Vec::new();
    for (x, z) in (0..wide).flat_map(|x| (0..long).map(move |z| (x, z))) {
        if level.block([x, 0, z]) != Block::Air {
            held[index([x, 0, z])] = true;
            next.push([x, 0, z]);
        }
    }
    while let Some([x, y, z]) = next.pop() {
        let sides = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ];
        for [dx, dy, dz] in sides {
            let at = [x + dx, y + dy, z + dz];
            let is_inside = (0..3).all(|i| (0..SIZE[i]).contains(&at[i]));
            if is_inside && !held[index(at)] && level.block(at) != Block::Air {
                held[index(at)] = true;
                next.push(at);
            }
        }
    }
    let all =
        (0..high).flat_map(|y| (0..long).flat_map(move |z| (0..wide).map(move |x| [x, y, z])));
    let floats: Vec<_> = all
        .filter(|at| level.block(*at) != Block::Air && !held[index(*at)])
        .map(|at| (at, level.block(at)))
        .collect();
    let some: Vec<_> = floats.iter().step_by((floats.len() / 20).max(1)).collect();
    assert!(floats.is_empty(), "{} blocks: {some:?}", floats.len());
}

#[test]
fn rails_lie_on_the_floor_of_the_mines() {
    let level = one();
    assert!(
        level.tracks.len() > 300,
        "only {} pieces",
        level.tracks.len()
    );
    for [from, to] in &level.tracks {
        assert!((*to - *from).length() < 1.0, "{from:?} to {to:?}");
        for at in [from, to] {
            let down = Vec3::new(0.0, 0.1, 0.0);
            assert_eq!(level.block_at(*at + down), Block::Air, "{at:?}");
            assert!(level.block_at(*at - down).is_sloped(), "{at:?}");
        }
    }
}
