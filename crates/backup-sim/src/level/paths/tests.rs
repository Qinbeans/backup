use super::*;
use crate::level::Block;
use crate::level::rooms::test_room;

const BODY: Body = Body {
    half_width: 0.3,
    height: 1.8,
};

/// Walk as [`Paths::next`] says, until it says no more. Returns the length of the way and
/// where it ends.
fn walk(level: &Level, paths: &mut Paths, from: Vec3, to: Vec3) -> (f32, Vec3) {
    let (mut at, mut walked) = (from, 0.0);
    while let Some(next) = paths.next(level, at, to) {
        let mut way = next - at;
        way.y = 0.0;
        if way.length() < 0.05 {
            break;
        }
        let step = way.normalized() * way.length().min(0.04);
        for axis in [0, 2] {
            (at, _) = BODY.stride(level, at, axis, step[axis]);
        }
        at = BODY.ground(level, at).expect("it never falls");
        walked += step.length();
        assert!(!BODY.is_stuck(level, at), "stuck at {at:?}");
        assert!(walked < 90.0, "lost at {at:?} on the way to {to:?}");
    }
    (walked, at)
}

#[test]
fn everything_in_the_room_can_be_reached() {
    for seed in 0..12 {
        let level = test_room(seed);
        let mut paths = Paths::new(&level, BODY);
        let mut rng = Rng::new(seed);
        for _ in 0..4 {
            let to = paths.anywhere(&mut rng).unwrap();
            let (_, end) = walk(&level, &mut paths, level.spawn, to);
            assert!((end - to).length() < 0.06, "{to:?}: {end:?}");
        }
    }
}

#[test]
fn it_goes_around_a_wall_and_no_further_than_it_has_to() {
    let mut level = Level::filled([20, 5, 20], Block::Air);
    level.fill([0, 0, 10], [14, 5, 11], Block::Concrete);
    let mut paths = Paths::new(&level, BODY);
    let (from, to) = (Vec3::new(5.0, 0.0, 3.0), Vec3::new(5.0, 0.0, 7.0));
    assert!(!paths.is_clear(&level, from, to));
    let (long, _) = walk(&level, &mut paths, from, to);
    assert!((6.0..7.5).contains(&long), "{long} m");
    assert!(paths.far(&level, from, to).unwrap() < 8.5);
    level.fill([14, 0, 10], [20, 5, 11], Block::Concrete);
    let mut paths = Paths::new(&level, BODY);
    let (_, end) = walk(&level, &mut paths, from, to);
    let near = Vec3::new(5.0, 0.0, 4.5);
    assert!((end - near).length() < 0.06, "walled in: {end:?}");
}

/// Two floors: the upper one is over all of the lower one but its stairs.
fn two_floors() -> Level {
    let mut level = Level::filled([30, 14, 20], Block::Air);
    level.fill([0, 6, 0], [30, 7, 16], Block::Concrete);
    for step in 0..7 {
        let x = 4 + step * 2;
        level.fill([x, 0, 16], [30, step + 1, 20], Block::Concrete);
    }
    level
}

#[test]
fn it_finds_the_stairs_to_another_floor_and_back() {
    let level = two_floors();
    let mut paths = Paths::new(&level, BODY);
    let (below, above) = (Vec3::new(10.0, 0.0, 3.0), Vec3::new(10.0, 3.5, 3.0));
    let (up, end) = walk(&level, &mut paths, below, above);
    assert!((end - above).length() < 0.06, "{end:?}");
    let (down, end) = walk(&level, &mut paths, above, below);
    assert!((end - below).length() < 0.06, "{end:?}");
    assert!(
        (17.0..25.0).contains(&up) && (up - down).abs() < 3.0,
        "{up}, {down}"
    );
    assert!(!paths.is_clear(&level, below, above));
}

/// Somebody on top of something that nobody can walk onto is waited for below.
#[test]
fn it_gets_as_near_as_it_can() {
    let mut level = Level::filled([20, 8, 20], Block::Air);
    level.fill([8, 0, 8], [12, 2, 12], Block::Crate);
    let mut paths = Paths::new(&level, BODY);
    assert!(paths.places().all(|at| at.y == 0.0));
    let (_, end) = walk(
        &level,
        &mut paths,
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(5.0, 1.0, 5.0),
    );
    assert!(
        (1.0..2.0).contains(&(end - Vec3::new(5.0, 0.0, 5.0)).length()),
        "{end:?}"
    );
}

#[test]
fn ways_are_remembered_for_everybody_who_goes_there() {
    let level = two_floors();
    let mut paths = Paths::new(&level, BODY);
    let to = Vec3::new(10.0, 3.5, 3.0);
    for x in 1..9 {
        paths.next(&level, Vec3::new(x as f32, 0.0, 1.0), to);
    }
    assert_eq!(paths.fields.len(), 1);
    let mut rng = Rng::new(1);
    for _ in 0..40 {
        let to = paths.anywhere(&mut rng).unwrap();
        paths.far(&level, level.spawn, to);
    }
    assert!(paths.fields.len() <= FIELDS);
}

/// Beside something round, up on a bank, and in between.
#[test]
fn nobody_is_sent_through_a_tree() {
    use crate::level::{Tree, TreeKind};
    let mut level = Level::filled([30, 12, 30], Block::Air);
    level.fill([0, 0, 0], [30, 1, 12], Block::Earth);
    let mut rng = Rng::new(5);
    for (x, z) in [
        (6, 10),
        (9, 14),
        (15, 11),
        (16, 16),
        (22, 9),
        (24, 14),
        (12, 20),
    ] {
        let kind = match rng.below(2) {
            0 => TreeKind::Spruce,
            _ => TreeKind::Pine,
        };
        let (y, size) = (
            i32::from(z < 11),
            if kind == TreeKind::Pine { 11 } else { 5 },
        );
        level.plant(Tree {
            kind,
            foot: [x, y, z],
            size,
        });
    }
    level.spawn = Vec3::new(1.0, 0.5, 1.0);
    let mut paths = Paths::new(&level, BODY);
    let all: Vec<Vec3> = paths.places().collect();
    for at in all.iter().filter(|at| at.y < 1.0) {
        assert!(!BODY.is_stuck(&level, *at), "a tree is at {at:?}");
    }
    let mut from = level.spawn;
    for _ in 0..40 {
        let to = paths.anywhere(&mut rng).unwrap();
        let (_, end) = walk(&level, &mut paths, from, to);
        assert!((end - to).length() < 0.06, "{from:?} to {to:?}: {end:?}");
        from = end;
    }
}

/// A wall with a gap below it, as high as a block.
#[test]
fn who_is_low_goes_under_what_others_cannot() {
    let mut level = Level::filled([20, 8, 10], Block::Air);
    level.fill([10, 1, 0], [11, 8, 10], Block::Concrete);
    let (from, to) = (Vec3::new(2.0, 0.0, 2.5), Vec3::new(8.0, 0.0, 2.5));
    let low = Body {
        half_width: 0.36,
        height: 0.48,
    };
    for (body, gets_there) in [(BODY, false), (low, true)] {
        let mut paths = Paths::new(&level, body);
        let next = paths.next(&level, from, to);
        let on = next.is_some_and(|next| next.x > 5.0 && next.y == 0.0);
        assert_eq!(on, gets_there, "{next:?}");
    }
}
