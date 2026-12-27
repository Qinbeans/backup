use backup_sim::level::{Block, Level};

/// A booth 5 m wide, 4 m deep and 2.5 m high, with a window over a hall.
pub fn room() -> Level {
    let mut level = Level::filled([20, 14, 26], Block::Concrete);
    // The hall, with its pillars and lamps.
    level.fill([1, 1, 1], [19, 13, 15], Block::Air);
    level.fill([1, 0, 1], [19, 1, 15], Block::Floor);
    for x in [4, 14] {
        level.fill([x, 1, 4], [x + 2, 13, 6], Block::Concrete);
        level.fill([x, 1, 4], [x + 2, 3, 6], Block::Rust);
    }
    level.fill([1, 7, 7], [19, 8, 9], Block::Rust); // a catwalk
    for (x, z, lamp) in [
        (3, 11, Block::GreenLamp),
        (9, 3, Block::GreenLamp),
        (15, 11, Block::SodiumLamp),
    ] {
        level.fill([x, 13, z], [x + 2, 14, z + 1], lamp);
    }

    level.fill([5, 6, 16], [15, 11, 24], Block::Air);
    level.fill([5, 5, 16], [15, 6, 24], Block::Floor);
    // Steel along the bottom of the walls.
    for (low, high) in [
        ([4, 6, 16], [5, 7, 24]),
        ([15, 6, 16], [16, 7, 24]),
        ([5, 6, 24], [15, 7, 25]),
    ] {
        level.fill(low, high, Block::Rust);
    }
    level.fill([6, 8, 15], [14, 10, 16], Block::Air); // the window
    level.fill([9, 11, 20], [11, 12, 21], Block::SodiumLamp);
    level
}
