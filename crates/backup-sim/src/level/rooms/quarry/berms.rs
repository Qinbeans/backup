//! What keeps a lorry from going over an edge, and whoever is on the other side of the pit from seeing
//! far: heaps of rock along the drops, and boards of steel around the top. There are gaps in both.

use super::ground::{is_inside, is_within};
use super::lay::PIT;
use super::pit::{Part, ends};
use super::{Land, SIZE, between, middle};
use crate::level::Block;
use crate::level::rooms::terrain::noise;

/// Where the ground is so many blocks lower nearby, there is a drop.
const DROP: i32 = 4;
/// How high the boards are, in blocks, and how often there is a post.
const BOARDS: i32 = 6;
const POSTS: i32 = 6;

pub fn build(land: &mut Land) {
    let columns = (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
    let all: Vec<_> = columns
        .filter_map(|at| Some((at, berm(land, at)?)))
        .collect();
    for ([x, z], (block, high)) in all {
        let y = land.ground.high([x, z]);
        land.level.fill([x, y, z], [x + 1, y + high, z + 1], block);
        land.take([x, z], [1, 1]);
    }
}

/// Whether it is no more than a few metres from the edge.
fn is_beside_the_pit(at: [i32; 2]) -> bool {
    let spot = middle(at);
    between(spot, PIT) - ends(spot)[0] < 5.0
}

/// What stands on a column, and how high.
fn berm(land: &Land, at: [i32; 2]) -> Option<(Block, i32)> {
    let ground = &land.ground;
    let here = ground.high(at);
    let part = ground.part(at);
    let wide = match part {
        Part::Road => 2,
        Part::Ledge => 1,
        Part::Around if is_within(at) && is_beside_the_pit(at) => 4,
        _ => return None,
    };
    let near = |far: i32| {
        let around = (-far..=far).flat_map(|dz| (-far..=far).map(move |dx| [dx, dz]));
        let mut columns = around.map(|[dx, dz]| [at[0] + dx, at[1] + dz]);
        columns.any(|at| is_inside(at) && ground.high(at) <= here - DROP)
    };
    if !near(wide) {
        return None;
    }
    let spot = middle(at);
    // In patches as long as a lorry.
    let gap = noise(spot, 5.5, 46);
    if gap < if part == Part::Ledge { 0.34 } else { 0.18 } {
        return None;
    }
    if part == Part::Around {
        // One row of them, a step from the edge.
        let is_row = !near(wide - 1);
        let is_post = (at[0] + at[1]).rem_euclid(POSTS) == 0;
        let block = if is_post { Block::Pipe } else { Block::Rust };
        return is_row.then_some((block, BOARDS));
    }
    let ragged = noise(spot, 1.1, 47);
    let high = match part {
        Part::Road => 4 + i32::from(ragged > 0.75),
        _ => 3 + i32::from(ragged > 0.35),
    };
    Some((Block::Rock, high))
}
