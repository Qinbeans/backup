use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// 16 m by 4 m by 12 m, walls included.
const SIZE: Cell = [32, 8, 24];
const CRATES: usize = 5;
/// The edge of a crate, in blocks.
const CRATE: i32 = 2;

/// The first room: pillars, a low passage behind a wall, lamps, and crates whose places
/// come from the seed.
pub fn test_room(seed: u64) -> Level {
    let [sx, sy, sz] = SIZE;
    let top = sy - 1;
    let mut level = Level::filled(SIZE, Block::Concrete);
    // Steel up to 1 m on the walls, then the room itself.
    level.fill([0, 1, 0], [sx, 3, sz], Block::Rust);
    level.fill([0, 0, 0], [sx, 1, sz], Block::Floor);
    level.fill([1, 1, 1], [sx - 1, top, sz - 1], Block::Air);

    for x in [8, 16] {
        for z in [7, 15] {
            level.fill([x, 1, z], [x + 2, top, z + 2], Block::Concrete);
            level.fill([x, 1, z], [x + 2, 2, z + 2], Block::Rust);
        }
    }

    // The passage, with a doorway 2 m high at each end.
    level.fill([24, 1, 1], [25, top, sz - 1], Block::Concrete);
    for z in [3, 18] {
        level.fill([24, 1, z], [25, 5, z + 3], Block::Air);
    }

    for (x, z, lamp) in [
        (5, 11, Block::SodiumLamp),
        (13, 4, Block::GreenLamp),
        (13, 19, Block::SodiumLamp),
        (21, 11, Block::GreenLamp),
        (27, 11, Block::SodiumLamp),
    ] {
        level.fill([x, top, z], [x + 2, top + 1, z + 1], lamp);
    }

    level.spawn = Vec3::new(2.0, BLOCK_SIZE, 6.0);
    place_crates(&mut level, &mut Rng::new(seed));
    level
}

/// Put crates where there is room for them, and for somebody to walk around them.
fn place_crates(level: &mut Level, rng: &mut Rng) {
    let mut left = CRATES;
    while left > 0 {
        // On whole metres, where the boards of the texture meet the edges of the crate.
        let x = CRATE * (4 + rng.below(7) as i32);
        let z = CRATE * (1 + rng.below(10) as i32);
        let free = (x - CRATE..x + CRATE * 2)
            .all(|x| (z - CRATE..z + CRATE * 2).all(|z| free_or_wall(level, [x, 1, z])));
        if free {
            level.fill([x, 1, z], [x + CRATE, 1 + CRATE, z + CRATE], Block::Crate);
            left -= 1;
        }
    }
}

/// A crate may stand against or near the outer wall, but nothing else.
fn free_or_wall(level: &Level, cell: Cell) -> bool {
    let inner = (1..SIZE[0] - 1).contains(&cell[0]) && (1..SIZE[2] - 1).contains(&cell[2]);
    !inner || !level.block(cell).is_solid()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::BODY;

    #[test]
    fn always_finds_room_for_crates_and_the_player() {
        for seed in 0..500 {
            let level = test_room(seed);
            let crates = level.blocks().filter(|(_, b)| *b == Block::Crate).count();
            assert_eq!(crates, CRATES * 8, "seed {seed}");
            assert!(!BODY.is_stuck(&level, level.spawn), "seed {seed}");
        }
    }

    #[test]
    fn the_seed_moves_the_crates() {
        assert_eq!(test_room(1), test_room(1));
        assert_ne!(test_room(1), test_room(2));
    }
}
