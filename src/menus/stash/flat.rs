//! Parts that are nearly flat from the side, or folded, which their tiles would show as a thin line or
//! as almost nothing.

use crate::render::voxel::Model;

/// So many empty rows may be between two pieces of a part.
const APART: i32 = 2;
/// Seen from above instead, if so many times as much is seen then.
const MORE: f32 = 1.5;
/// So high it is at least for its length, and never made more than so many times as high for that.
const HIGH: f32 = 0.3;
const STRETCHED: f32 = 2.5;
/// Less of a square than this is hardly seen, and is made thicker by a row of pixels on both sides.
const FULL: f32 = 0.2;
/// A tile has about so many rows of pixels.
const TILE_ROWS: i32 = 9;

/// The same part, so that more of it is seen on its tiles.
pub fn seen(model: Model) -> Model {
    let model = closer(&model);
    // What is on top turned to the side.
    let (turned, _) = model.moved([0; 3], |[x, y, z]| [-y, x, z]);
    let model = match covered(&turned) as f32 >= covered(&model) as f32 * MORE {
        true => turned,
        false => model,
    };
    let [wide, high, long] = model.size();
    let wanted = (long as f32 * HIGH).min(high as f32 * STRETCHED).round() as i32;
    let model = match wanted > high && high > 0 {
        true => taken(&model, [wide, wanted, long], |[x, y, z]| {
            [x, y * high / wanted, z]
        }),
        false => model,
    };
    // A stem is one line then, with nothing beside it.
    match (covered(&model) as f32) < (long * long) as f32 * FULL {
        true => thicker(&model, (long / TILE_ROWS).max(1)),
        false => model,
    }
}

/// The same with every voxel once more, so many rows further up and down.
fn thicker(model: &Model, by: i32) -> Model {
    let [wide, high, long] = model.size();
    let size = [wide, high + 2 * by, long];
    let mut made = Model::empty(size);
    for z in 0..long {
        for (x, y) in (0..size[1]).flat_map(|y| (0..wide).map(move |x| (x, y))) {
            // The nearest one, which is itself if there is something.
            let near = (0..=by).flat_map(|away| [y - by - away, y - by + away]);
            let mut near = near.filter_map(|y| model.at([x, y, z]));
            if let Some(shade) = near.next() {
                made.paint([x, y, z], shade);
            }
        }
    }
    made
}

/// The same with every thin line at least so many voxels thick, as far as there is room, such as the
/// rods of a stock. A line that is thinner than a pixel is on none or only now and then on one, and
/// what is behind it hangs in the air.
pub fn sturdy(model: Model, least: i32) -> Model {
    if least < 2 {
        return model;
    }
    // Those that lie along it, and then those that stand up.
    let model = lines_thicker(&model, least, |line, at| [line, at]);
    lines_thicker(&model, least, |line, at| [at, line])
}

/// `cell` tells how high and how far back something is that is at a place along a line, and beside it.
fn lines_thicker(model: &Model, least: i32, cell: fn(i32, i32) -> [i32; 2]) -> Model {
    let [wide, high, long] = model.size();
    let is_inside = |[y, z]: [i32; 2]| (0..high).contains(&y) && (0..long).contains(&z);
    // `beside` goes across the lines, `along` with them.
    let beside = if cell(1, 0) == [1, 0] { high } else { long };
    let along = high + long - beside;
    let is_seen = |at: [i32; 2]| (0..wide).any(|x| model.at([x, at[0], at[1]]).is_some());
    let mut made = model.clone();
    // The places where something thin begins and ends, for each place along the lines.
    let thin: Vec<Vec<(i32, i32)>> = (0..along)
        .map(|at| {
            let mut runs = Vec::new();
            let mut from = None;
            for line in 0..=beside {
                let is_there = line < beside && is_seen(cell(line, at));
                match (from, is_there) {
                    (None, true) => from = Some(line),
                    (Some(low), false) => {
                        runs.push((low, line));
                        from = None;
                    }
                    _ => {}
                }
            }
            runs.retain(|(low, end)| end - low < least);
            runs
        })
        .collect();
    let goes_on = |at: i32, (low, end): (i32, i32)| {
        let there = usize::try_from(at).ok().and_then(|at| thin.get(at));
        there.and_then(|runs| runs.iter().copied().find(|run| run.0 < end && low < run.1))
    };
    for at in 0..along {
        for &run in &thin[at as usize] {
            // What only sticks out a little, such as the teeth of a rail, is no line.
            let mut length = 1;
            for step in [-1, 1] {
                let (mut to, mut last) = (at + step, run);
                while let Some(next) = goes_on(to, last).filter(|_| length < least) {
                    (to, last, length) = (to + step, next, length + 1);
                }
            }
            if length < least {
                continue;
            }
            let (mut low, mut end) = run;
            let is_free = |line: i32| is_inside(cell(line, at)) && !is_seen(cell(line, at));
            while end - low < least {
                let (below, above) = (is_free(low - 1), is_free(end));
                let (to, like) = match (above, below, (end - low) % 2 == 0) {
                    (true, false, _) | (true, true, true) => (end, end - 1),
                    (false, true, _) | (true, true, false) => (low - 1, low),
                    (false, false, _) => break,
                };
                let ([y, z], [near, back]) = (cell(to, at), cell(like, at));
                for x in 0..wide {
                    if let Some(shade) = made.at([x, near, back]) {
                        made.paint([x, y, z], shade);
                    }
                }
                (low, end) = (low.min(to), end.max(to + 1));
            }
        }
    }
    made
}

/// How much of it is seen from the side.
pub fn covered(model: &Model) -> usize {
    let [wide, high, long] = model.size();
    let cells = (0..long).flat_map(|z| (0..high).map(move |y| (y, z)));
    let is_seen = |(y, z): &(i32, i32)| (0..wide).any(|x| model.at([x, *y, *z]).is_some());
    cells.filter(is_seen).count()
}

/// Without most of the empty rows along its length.
fn closer(model: &Model) -> Model {
    let [wide, high, long] = model.size();
    let mut empty = 0;
    let mut kept = Vec::new();
    for z in 0..long {
        let is_empty = !(0..high).any(|y| (0..wide).any(|x| model.at([x, y, z]).is_some()));
        empty = if is_empty { empty + 1 } else { 0 };
        if empty <= APART {
            kept.push(z);
        }
    }
    let size = [wide, high, kept.len() as i32];
    taken(model, size, |[x, y, z]| [x, y, kept[z as usize]])
}

/// Another one of this size, each voxel from where it is said to be in the first.
fn taken(model: &Model, size: [i32; 3], from: impl Fn([i32; 3]) -> [i32; 3]) -> Model {
    let mut made = Model::empty(size);
    let [wide, high, long] = size;
    for z in 0..long {
        for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
            if let Some(shade) = model.at(from([x, y, z])) {
                made.paint([x, y, z], shade);
            }
        }
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHADE: [u8; 3] = [200; 3];

    #[test]
    fn two_pieces_far_apart_come_closer_and_a_flat_one_is_higher() {
        let mut irons = Model::empty([2, 4, 60]);
        for (y, z) in (0..4).flat_map(|y| [0, 1, 58, 59].map(|z| (y, z))) {
            irons.paint([0, y, z], SHADE);
        }
        assert_eq!(seen(irons).size(), [2, 4, 6]);
        let mut torch = Model::empty([4, 4, 40]);
        (0..40).for_each(|z| (0..4).for_each(|y| torch.paint([0, y, z], SHADE)));
        assert_eq!(seen(torch).size(), [4, 10, 40]);
        // The stem of a handle.
        let mut stem = Model::empty([2, 4, 40]);
        (0..40).for_each(|z| stem.paint([0, 1, z], SHADE));
        assert!(covered(&seen(stem)) >= 40 * 9);
    }

    #[test]
    fn a_thin_line_is_as_thick_as_a_pixel_and_what_only_sticks_out_stays() {
        // Two blocks with a rod of one voxel between them, and with teeth on the first.
        let mut gun = Model::empty([2, 14, 40]);
        for (y, z) in (0..12).flat_map(|y| (0..10).chain(30..40).map(move |z| (y, z))) {
            gun.paint([0, y, z], SHADE);
        }
        (10..30).for_each(|z| gun.paint([1, 6, z], SHADE));
        [1, 4, 7].iter().for_each(|z| gun.paint([0, 12, *z], SHADE));
        let thick = sturdy(gun.clone(), 4);
        assert_eq!(thick.size(), gun.size());
        assert_eq!(covered(&thick), covered(&gun) + 3 * 20);
        assert_eq!(sturdy(gun.clone(), 1), gun);
        // The same standing up.
        let (upright, _) = gun.moved([0; 3], |[x, y, z]| [x, z, y]);
        assert_eq!(covered(&sturdy(upright, 4)), covered(&gun) + 3 * 20);
        // At the edge it only grows to where there is room.
        let mut edge = Model::empty([1, 6, 20]);
        (0..20).for_each(|z| edge.paint([0, 5, z], SHADE));
        let edge = sturdy(edge, 4);
        assert!((0..20).all(|z| (0..6).all(|y| edge.at([0, y, z]).is_some() == (y > 1))));
    }

    #[test]
    fn what_lies_flat_is_seen_from_above() {
        let mut handle = Model::empty([10, 1, 20]);
        (0..20).for_each(|z| (0..10).for_each(|x| handle.paint([x, 0, z], SHADE)));
        assert_eq!(seen(handle).size(), [1, 10, 20]);
    }
}
