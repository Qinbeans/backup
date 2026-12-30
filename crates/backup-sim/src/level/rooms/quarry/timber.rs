//! What holds the galleries up and shows the way in them: frames of timber, rails, lamps, and the frames
//! around the mouths. The lamps that lead all the way up are green.

use super::ground::Ground;
use super::mines::{GALLERIES, Hollow, KNOTS, MOUTHS, has_rails};
use super::{Land, between};
use crate::level::Block;

/// So many metres from one frame to the next, and from one lamp to the next.
const FRAMES: f32 = 4.0;
const LAMPS: f32 = 12.0;
/// Of so many lamps one still burns, and one flickers.
const BURNS: i32 = 3;
/// Nobody was paid for timber in the first metres of a hall.
const CLEAR: f32 = 2.0;

pub fn build(land: &mut Land, dug: &[([i32; 2], Hollow)]) {
    for (i, (at, one)) in dug.iter().enumerate() {
        let Some((gallery, along)) = one.gallery else {
            continue;
        };
        let (from, to, _) = GALLERIES[gallery];
        let long = between(KNOTS[from].0, KNOTS[to].0);
        if along < CLEAR || along > long - CLEAR || is_wider(land, *at, one) || is_shared(dug, i) {
            continue;
        }
        let part = along % FRAMES;
        if part < 0.6 {
            frame(land, *at, one);
        } else if has_rails(gallery) && one.off < 0.36 {
            // Sleepers, and what lies on them.
            let is_sleeper = along % 1.0 < 0.5;
            let block = if is_sleeper {
                Block::Planks
            } else {
                Block::Rust
            };
            land.level.set([at[0], one.floor - 1, at[1]], block);
        }
        let number = (along / LAMPS) as i32;
        let is_lamp = (along % LAMPS - LAMPS / 2.0).abs() < 0.36 && one.off < 0.36;
        if is_lamp {
            let leads_up = (from, to) == (21, 22) || (from, to) == (19, 20);
            let lamp = match (number + gallery as i32) % BURNS {
                _ if from < MOUTHS => Block::SodiumLamp,
                _ if leads_up && number % 2 == 0 => Block::GreenLamp,
                _ if leads_up => Block::SodiumLamp,
                0 => Block::SodiumLamp,
                1 => Block::DeadLamp,
                _ => Block::DyingLamp,
            };
            hang(land, *at, one, lamp);
        }
    }
    let ground = &land.ground;
    let mouths: Vec<_> = dug
        .iter()
        .filter(|(at, one)| one.gallery.is_some() && is_mouth(ground, *at, one))
        .copied()
        .collect();
    for ([x, z], one) in mouths {
        land.level
            .fill([x, one.top - 1, z], [x + 1, one.top, z + 1], Block::Hazard);
        if one.to_wall < 0.5 {
            land.level
                .fill([x, one.floor, z], [x + 1, one.top, z + 1], Block::Concrete);
        }
    }
}

/// Whether another gallery or a hall is at the same place. All that is in one column is in a row.
fn is_shared(dug: &[([i32; 2], Hollow)], i: usize) -> bool {
    let (at, one) = dug[i];
    let is_same = |other: &&([i32; 2], Hollow)| other.0 == at;
    let before = dug[..i].iter().rev().take_while(is_same);
    let after = dug[i + 1..].iter().take_while(is_same);
    let mut others = before.chain(after);
    others.any(|(_, other)| (other.floor - one.floor).abs() < 6)
}

/// Whether more has been dug away there than this gallery, so that nothing would hold a frame.
fn is_wider(land: &Land, [x, z]: [i32; 2], one: &Hollow) -> bool {
    land.level.block([x, one.top, z]) == Block::Air
        || land.level.block([x, one.floor - 1, z]) == Block::Air
}

/// A post at each wall, and a beam below the ceiling.
fn frame(land: &mut Land, [x, z]: [i32; 2], one: &Hollow) {
    let is_post = one.to_wall < 0.5;
    let low = if is_post { one.floor } else { one.top - 1 };
    land.level
        .fill([x, low, z], [x + 1, one.top, z + 1], Block::Planks);
}

fn hang(land: &mut Land, [x, z]: [i32; 2], one: &Hollow, lamp: Block) {
    let at = [x, one.top - 1, z];
    if land.level.block(at) == Block::Air {
        land.level.set(at, lamp);
    }
}

/// Whether the sky is over the column beside it, which is as low.
fn is_mouth(ground: &Ground, [x, z]: [i32; 2], one: &Hollow) -> bool {
    let beside = [[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]];
    beside.iter().any(|at| ground.high(*at) <= one.floor + 1)
}
