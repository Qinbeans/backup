//! The level: a long tunnel of the bunker that the menus show, with a place to shoot from at its
//! near end and a bank of sand at the far one.

use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::utils::vec3::Vec3;

use crate::content::pack::{Board, RANGE_LONG, RANGE_WIDE};

/// Where one stands, from the end behind and from the side, and how high the ground is, in metres.
pub const LINE: f32 = 7.0;
pub const MIDDLE: f32 = 7.5;
pub const GROUND: f32 = 1.0;
/// How thick the walls are, and how high the tunnel is inside, in blocks. Slow rounds rise far on
/// their way to the last board, see the tests.
const WALL: i32 = 2;
const HIGH: i32 = 10;
/// How deep the bank of sand is, and the wall that it lies against.
const BANK: i32 = 8;
/// From one lamp, and from one rib of the walls, to the next, in blocks.
const LAMPS: i32 = 12;
const RIBS: i32 = 24;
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

/// How far from the middle of a board a place on its front is, to the right and up, in metres.
pub fn on_board(board: &Board, at: Vec3) -> Option<[f32; 2]> {
    let [x, y, z] = corner(board).map(|n| n as f32 * BLOCK_SIZE);
    let half = BOARD as f32 * BLOCK_SIZE / 2.0;
    let off = [at.z - z - half, at.y - y - half];
    let is_front = (at.x - x).abs() < 0.05;
    let is_on = off.iter().all(|off| off.abs() <= half + 0.01);
    (is_front && is_on).then_some(off)
}

/// Where the sign of a board is: by the wall to one side, `wide` metres of it, and how high.
pub fn by_wall(board: &Board, is_right: bool, [wide, high]: [f32; 2]) -> Vec3 {
    let mut at = place(board.away, 0.0);
    let room = MIDDLE - (WALL + 1) as f32 * BLOCK_SIZE;
    at.z += if is_right { room - wide } else { -room };
    at.y = GROUND + HIGH as f32 * BLOCK_SIZE - 0.15 - high;
    at
}

/// With a board at each of these places, and rails for what goes from side to side so far away.
pub fn level(boards: &[Board], rails: &[f32]) -> Level {
    let ground = blocks(GROUND);
    let wide = blocks(2.0 * MIDDLE);
    let end = blocks(LINE + RANGE_LONG);
    let (long, top) = (end + BANK + WALL, ground + HIGH);
    debug_assert!(MIDDLE - RANGE_WIDE >= (WALL + 1) as f32 * BLOCK_SIZE);
    let mut level = Level::filled([long, top + WALL, wide], Block::Concrete);
    let sides = [WALL, wide - WALL];
    let inside = [end + BANK, top, sides[1]];
    level.fill([WALL, ground, sides[0]], inside, Block::Air);
    level.fill(
        [WALL, ground - 1, sides[0]],
        [end, ground, sides[1]],
        Block::Floor,
    );
    walls(&mut level, ground, end, sides);
    // What is shot at lies before sand, a step for each block.
    for i in 0..BANK {
        let up = (i + 1).min(HIGH);
        level.fill(
            [end + i, ground - 1, sides[0]],
            [end + i + 1, ground + up, sides[1]],
            Block::Sand,
        );
    }
    for away in rails {
        let x = blocks(LINE + away);
        for (step, block) in [(-1, Block::Hazard), (0, Block::Rust), (1, Block::Hazard)] {
            let from = [x + step, ground - 1, sides[0] + 1];
            level.fill(from, [x + step + 1, ground, sides[1] - 1], block);
        }
    }
    for board in boards {
        let [x, y, z] = corner(board);
        for leg in [z, z + BOARD - 1] {
            level.fill([x, ground, leg], [x + 1, y, leg + 1], Block::Planks);
        }
        level.fill([x, y, z], [x + 1, y + BOARD, z + BOARD], Block::Planks);
        let half = BOARD / 2;
        level.set([x, y + half, z + half], Block::Plaster);
    }
    stand(&mut level, ground);
    level.spawn = place(0.0, 0.0);
    level
}

/// Steel along the bottom, pipes, ribs and lamps, as in the rooms at the near end.
fn walls(level: &mut Level, ground: i32, end: i32, [left, right]: [i32; 2]) {
    let top = ground + HIGH;
    for z in [left - 1, right] {
        level.fill([WALL, ground, z], [end, ground + 1, z + 1], Block::Rust);
    }
    level.fill(
        [WALL, top - 3, left],
        [end + BANK, top - 2, left + 1],
        Block::Pipe,
    );
    level.fill(
        [WALL, top - 2, right - 1],
        [end + BANK, top - 1, right],
        Block::Pipe,
    );
    let first = blocks(LINE) + RIBS / 2;
    for x in (first..end).step_by(RIBS as usize) {
        for z in [left, right - 1] {
            level.fill([x, ground, z], [x + 2, top, z + 1], Block::Concrete);
        }
    }
    let middle = (left + right) / 2;
    let start = blocks(LINE) - LAMPS / 2;
    for x in (start..end).step_by(LAMPS as usize) {
        for z in [middle - 7, middle + 5] {
            level.fill([x, top, z], [x + 1, top + 1, z + 2], Block::SodiumLamp);
        }
    }
    // The last of them make the end stand out.
    for x in [end - 3, end + 1] {
        level.fill(
            [x, top, left + 2],
            [x + 1, top + 1, right - 2],
            Block::GreenLamp,
        );
    }
}

/// Where one stands: a bench of boards and crates between two places without one, and a steel
/// door to the rooms behind.
fn stand(level: &mut Level, ground: i32) {
    let (front, middle) = (blocks(LINE) + 2, blocks(MIDDLE));
    level.fill(
        [front, ground + 1, middle - 4],
        [front + 1, ground + 2, middle + 4],
        Block::Planks,
    );
    for z in [middle - 4, middle + 3] {
        level.set([front, ground, z], Block::Crate);
    }
    for z in [middle - 5, middle + 4] {
        level.fill(
            [front, ground, z],
            [front + 1, ground + 4, z + 1],
            Block::Planks,
        );
    }
    // To lie down on.
    for z in [middle - 9, middle + 6] {
        level.fill(
            [front - 4, ground - 1, z],
            [front, ground, z + 3],
            Block::Planks,
        );
    }
    let back = WALL - 1;
    level.fill(
        [back, ground, middle - 2],
        [WALL, ground + 5, middle + 2],
        Block::Rust,
    );
    level.fill(
        [back, ground + 5, middle - 2],
        [WALL, ground + 6, middle + 2],
        Block::Hazard,
    );
    level.fill([WALL, ground, 3], [WALL + 2, ground + 2, 5], Block::Crate);
    level.fill(
        [WALL, ground, 25],
        [WALL + 1, ground + 4, 28],
        Block::Machine,
    );
}

#[cfg(test)]
mod tests {
    use backup_sim::player::BODY;

    use super::*;
    use crate::content::pack::Range;

    #[test]
    fn one_sees_every_target_from_where_one_stands() {
        let range = Range::load().unwrap();
        let level = level(&range.boards, &range.rails());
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
