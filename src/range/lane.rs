//! The level: a lane of grass between banks of earth, that is long enough for a rifle.

use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::utils::vec3::Vec3;

use crate::content::pack::{Board, RANGE_LONG, RANGE_WIDE};

/// Where one stands, from the end behind and from the side, and how high the ground is, in metres.
pub const LINE: f32 = 12.0;
pub const MIDDLE: f32 = 15.0;
pub const GROUND: f32 = 1.0;
/// The banks at the sides, and the one at the end, in blocks.
const BANK: i32 = 8;
const END: i32 = 14;
/// A board: how wide and high it is, and how far off the ground, in blocks.
const BOARD: i32 = 3;
const LEGS: i32 = 2;

fn blocks(metres: f32) -> i32 {
    (metres / BLOCK_SIZE).round() as i32
}

/// A place on the ground, by how far away it is and how far across.
pub fn place(away: f32, across: f32) -> Vec3 {
    Vec3::new(LINE + away, GROUND, MIDDLE + across)
}

/// The lowest corner of a board, in blocks.
fn corner(board: &Board) -> [i32; 3] {
    let at = place(board.away, board.across);
    [
        blocks(at.x),
        blocks(GROUND) + LEGS,
        blocks(at.z) - BOARD / 2,
    ]
}

/// The middle of the top of a board.
pub fn over(board: &Board) -> Vec3 {
    let mut at = place(board.away, board.across);
    at.y += (LEGS + BOARD) as f32 * BLOCK_SIZE;
    at
}

/// How far from the middle of a board a place on its front is, to the right and up, in metres.
pub fn on_board(board: &Board, at: Vec3) -> Option<[f32; 2]> {
    let [x, y, z] = corner(board).map(|n| n as f32 * BLOCK_SIZE);
    let half = BOARD as f32 * BLOCK_SIZE / 2.0;
    let off = [at.z - z - half, at.y - y - half];
    let is_front = (at.x - x).abs() < 0.05;
    let is_on = off.iter().all(|off| off.abs() <= half + 0.01);
    (is_front && is_on).then_some(off)
}

/// With a board at each of these places.
pub fn level(boards: &[Board]) -> Level {
    let ground = blocks(GROUND);
    let wide = blocks(2.0 * MIDDLE);
    let long = blocks(LINE + RANGE_LONG) + 2 * END;
    debug_assert!(MIDDLE - RANGE_WIDE >= BANK as f32 * BLOCK_SIZE);
    let mut level = Level::filled([long, 24, wide], Block::Air);
    level.has_sky = true;
    level.goes_on = true;
    level.fill([0, 0, 0], [long, ground - 1, wide], Block::Earth);
    level.fill([0, ground - 1, 0], [long, ground, wide], Block::Grass);
    // Banks all around, a step for each block.
    let mut bank = |low: [i32; 2], high: [i32; 2], up: i32| {
        let top = ground + up;
        level.fill(
            [low[0], ground, low[1]],
            [high[0], top, high[1]],
            Block::Earth,
        );
        let turf = [low[0], top - 1, low[1]];
        level.fill(turf, [high[0], top, high[1]], Block::Grass);
    };
    for i in 0..BANK {
        let up = BANK - i;
        bank([0, i], [long, i + 1], up);
        bank([0, wide - i - 1], [long, wide - i], up);
        bank([i, 0], [i + 1, wide], up);
    }
    for i in 0..END {
        bank([long - i - 1, 0], [long - i, wide], END - i);
    }
    stand(&mut level, ground);
    for board in boards {
        let [x, y, z] = corner(board);
        // Gravel across the lane, to see from afar how far that is.
        level.fill(
            [x, ground - 1, BANK],
            [x + 1, ground, wide - BANK],
            Block::Gravel,
        );
        for leg in [z, z + BOARD - 1] {
            level.fill([x, ground, leg], [x + 1, y, leg + 1], Block::Planks);
        }
        level.fill([x, y, z], [x + 1, y + BOARD, z + BOARD], Block::Planks);
        let half = BOARD / 2;
        level.set([x, y + half, z + half], Block::Plaster);
    }
    level.spawn = place(0.0, 0.0);
    level
}

/// Where one stands: boards on the ground, and a roof behind.
fn stand(level: &mut Level, ground: i32) {
    let (front, back) = (blocks(LINE) + 1, blocks(LINE) - 12);
    let (left, right) = (blocks(MIDDLE) - 9, blocks(MIDDLE) + 9);
    level.fill(
        [back, ground - 1, left],
        [front, ground, right],
        Block::Planks,
    );
    let (roof, eaves) = (ground + 6, front - 5);
    for x in [back, eaves - 1] {
        for z in [left, right - 1] {
            level.fill([x, ground, z], [x + 1, roof, z + 1], Block::Planks);
        }
    }
    level.fill([back, ground, left], [back + 1, roof, right], Block::Planks);
    level.fill([back, roof, left], [eaves, roof + 1, right], Block::Roof);
}

#[cfg(test)]
mod tests {
    use backup_sim::player::BODY;

    use super::*;
    use crate::content::pack::Range;

    #[test]
    fn one_sees_every_target_from_where_one_stands() {
        let range = Range::load().unwrap();
        let level = level(&range.boards);
        assert!(!BODY.is_stuck(&level, level.spawn) && BODY.is_held(&level, level.spawn));
        let eye = level.spawn + Vec3::new(0.0, 1.62, 0.0);
        for one in &range.targets {
            let ends = [Some(one.across), one.moves.map(|moves| moves.to)];
            for across in ends.into_iter().flatten() {
                let at = place(one.away, across);
                assert!(
                    !BODY.is_stuck(&level, at) && BODY.is_held(&level, at),
                    "{one:?}"
                );
                let chest = at + Vec3::new(0.0, 1.3, 0.0);
                let is_far = one.moves.is_none();
                assert!(!is_far || level.is_seen(eye, chest), "{one:?}");
            }
        }
        for board in &range.boards {
            let half = BOARD as f32 * BLOCK_SIZE / 2.0;
            let [x, y, z] = corner(board).map(|n| n as f32 * BLOCK_SIZE);
            let middle = Vec3::new(x, y + half, z + half);
            assert!(
                level.is_seen(eye, middle - Vec3::new(0.01, 0.0, 0.0)),
                "{board:?}"
            );
            assert_eq!(on_board(board, middle), Some([0.0, 0.0]));
            assert_eq!(on_board(board, middle + Vec3::new(0.0, 1.0, 0.0)), None);
        }
    }
}
