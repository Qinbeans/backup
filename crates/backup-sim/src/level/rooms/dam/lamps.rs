//! What light there is. Few lamps on the road still shine, and some below are about to go out.

use super::checkpoints::ROOF;
use super::{CREST, DECK, GALLERY, HALL, HIGH, ROAD, TUNNEL, flip};
use crate::level::{Block, Cell, Level};
use crate::utils::rng::Rng;

/// Of a hundred lamps, how many are dead and how many are dying. Along the road more are dead.
const DEAD: u32 = 22;
const DEAD_ON_ROAD: u32 = 45;
const DYING: u32 = 14;
/// How high the lamps along the road are.
const MAST: i32 = ROAD + 9;

pub fn build(level: &mut Level, rng: &mut Rng) {
    use Block::{DyingLamp, GreenLamp, SodiumLamp};
    for x in [40, flip(41)] {
        floodlights(level, x);
    }
    // On the parapets, by turns.
    for (i, x) in (0..).zip((62..200).step_by(22)) {
        let lamp = state(SodiumLamp, DEAD_ON_ROAD, rng);
        mast(level, x, i % 2 == 0, lamp);
    }
    // One on the way down is always on.
    long(level, [128, ROAD + 7, 31], SodiumLamp);
    long(level, [130, GALLERY + HIGH, 24], GreenLamp);
    let (hut, up, low) = (ROAD + 6, GALLERY + HIGH, TUNNEL + HIGH);
    let (deck, under, room) = (DECK + HIGH, DECK - 1, HALL + 6);
    for (at, lamp) in [
        // The checkpoints and the towers.
        ([47, ROOF - 1, 43], SodiumLamp),
        ([47, ROOF - 1, 53], SodiumLamp),
        ([207, ROOF - 1, 43], SodiumLamp),
        ([207, ROOF - 1, 53], SodiumLamp),
        ([70, hut, 63], SodiumLamp),
        ([184, hut, 63], SodiumLamp),
        ([125, up, 32], SodiumLamp),
        // The galleries.
        ([66, up, 45], SodiumLamp),
        ([80, up, 45], GreenLamp),
        ([94, up, 45], SodiumLamp),
        ([109, up, 45], SodiumLamp),
        ([124, up, 45], GreenLamp),
        ([141, up, 45], SodiumLamp),
        ([152, up, 45], DyingLamp),
        ([164, up, 45], SodiumLamp),
        ([176, up, 45], GreenLamp),
        ([188, up, 45], SodiumLamp),
        ([72, up, 53], GreenLamp),
        ([90, up, 54], SodiumLamp),
        ([101, up, 53], GreenLamp),
        ([115, up, 53], GreenLamp),
        ([148, up, 53], SodiumLamp),
        ([133, up, 53], SodiumLamp),
        ([165, up, 54], SodiumLamp),
        ([175, up, 53], SodiumLamp),
        ([184, up, 53], GreenLamp),
        ([104, low, 56], GreenLamp),
        ([121, low, 52], GreenLamp),
        ([134, low, 52], GreenLamp),
        ([150, low, 56], GreenLamp),
        ([106, deck, 57], SodiumLamp),
        ([148, deck, 57], SodiumLamp),
        // The hall.
        ([110, deck, 72], SodiumLamp),
        ([120, deck, 76], SodiumLamp),
        ([131, deck, 66], SodiumLamp),
        ([140, deck, 74], SodiumLamp),
        ([146, under, 63], GreenLamp),
        ([112, under, 63], SodiumLamp),
        ([122, under, 80], GreenLamp),
        ([140, under, 80], SodiumLamp),
        // The rooms beside it, and the doors to the terrace.
        ([96, room, 66], SodiumLamp),
        ([97, room, 77], SodiumLamp),
        ([96, deck, 74], GreenLamp),
        ([157, room, 72], GreenLamp),
        ([163, room, 66], SodiumLamp),
        ([161, deck, 66], SodiumLamp),
        ([157, deck, 77], GreenLamp),
        ([119, HALL + HIGH, 84], SodiumLamp),
        ([142, HALL + HIGH, 84], SodiumLamp),
    ] {
        let lamp = state(lamp, DEAD, rng);
        long(level, at, lamp);
    }
}

/// The same lamp, or what has become of it.
fn state(lamp: Block, dead: u32, rng: &mut Rng) -> Block {
    match rng.below(100) {
        n if n < dead => Block::DeadLamp,
        n if n < dead + DYING => Block::DyingLamp,
        _ => lamp,
    }
}

/// A tube of 1 m.
fn long(level: &mut Level, [x, y, z]: Cell, lamp: Block) {
    level.fill([x, y, z], [x + 2, y + 1, z + 1], lamp);
}

/// A lamp that hangs over the road from a mast on one of the parapets.
fn mast(level: &mut Level, x: i32, is_north: bool, lamp: Block) {
    let (foot, arm, end) = match is_north {
        true => (CREST.0, CREST.0, CREST.0 + 2),
        false => (CREST.1 - 1, CREST.1 - 4, CREST.1 - 4),
    };
    let pipe = Block::Pipe;
    level.fill([x, ROAD + 2, foot], [x + 1, MAST, foot + 1], pipe);
    level.fill([x, MAST, arm], [x + 1, MAST + 1, arm + 4], pipe);
    level.fill([x, MAST - 1, end], [x + 1, MAST, end + 2], lamp);
}

/// Over both sides of a checkpoint. These still shine.
fn floodlights(level: &mut Level, x: i32) {
    for z in [38, 57] {
        let up = ROAD + 11;
        level.fill([x, ROAD, z], [x + 1, up, z + 1], Block::Pipe);
        let z = if z == 38 { 38 } else { 56 };
        level.fill([x - 1, up, z], [x + 2, up + 1, z + 2], Block::SodiumLamp);
    }
}
