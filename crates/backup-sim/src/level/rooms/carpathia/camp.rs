//! The camp on the slope behind the mountain, at [`CAMP`]: level ground 28 m across with a broken wall
//! around it, for Rick and the people of Solenya who guard him. It is at 42 m, so that the clouds
//! come and go there. Ways lead in from the west, the east and the north. Its middle is free, so that
//! somebody very large has room, and no way out opens near it, see [`Level::guarded`].

use super::lay::CAMP;
use super::{Land, cell};
use crate::level::Block;
use crate::level::rooms::site::Site;

/// From the middle to the wall, in blocks, and half as wide as the gaps for the ways are.
const WALL: i32 = 19;
const GATE: i32 = 4;
/// So far around it, in metres, no way out opens, and nobody else arrives.
const GUARDED: f32 = 45.0;

pub fn build(land: &mut Land) {
    let [x, z] = cell(CAMP);
    let y = land.ground.high([x, z]);
    land.level.guarded = Some((land.ground.stand([x, z]), GUARDED));
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    wall(&mut site);
    // A house of boards in the north-east, open to the middle, with what is worth guarding.
    site.walls([6, 0, -17], [12, 6, 9], Block::Planks);
    site.fill([5, 6, -18], [14, 1, 11], Block::Rust);
    site.fill([9, 0, -9], [4, 4, 1], Block::Air);
    site.door([17, 0, -14], [1, 3]);
    site.window([6, 0, -14], [1, 3]);
    site.window([14, 0, -9], [2, 1]);
    site.search("gun_case", [13, 0, -16], [3, 1, 1], Block::Rust);
    site.search("chest", [7, 0, -16], [2, 1, 1], Block::Machine);
    site.fill([11, 5, -13], [2, 1, 1], Block::SodiumLamp);
    // A box of steel in the south-west that one can go through, and a stand to shoot from beside it.
    site.fill([-17, 0, 6], [6, 5, 12], Block::Rust);
    site.fill([-16, 0, 6], [4, 4, 12], Block::Air);
    site.fill([8, 0, 11], [7, 4, 6], Block::Planks);
    site.fill([8, 4, 16], [7, 2, 1], Block::Planks);
    site.fill([14, 4, 11], [1, 2, 6], Block::Planks);
    for i in 0..4 {
        site.fill([4 + i, 0, 12], [1, i + 1, 3], Block::Planks);
    }
    // Something to be behind, around a middle that is free.
    for (from, size) in [
        ([-13, 0, -13], [4, 3, 3]),
        ([-9, 0, -9], [2, 2, 5]),
        ([10, 0, -3], [2, 2, 3]),
        ([-10, 0, 8], [5, 2, 2]),
        ([0, 0, 11], [3, 3, 2]),
        ([-1, 0, -14], [4, 2, 2]),
    ] {
        site.fill(from, size, Block::Crate);
    }
    // One sees from a few metres away where one can get in.
    for (from, lamp) in [
        ([-WALL, 0, -GATE - 1], [-WALL - 1, 5, -GATE - 1]),
        ([WALL, 0, GATE], [WALL + 1, 5, GATE]),
        ([GATE, 0, -WALL], [GATE, 5, -WALL - 1]),
    ] {
        site.fill(from, [1, 6, 1], Block::Planks);
        site.fill(lamp, [1, 1, 1], Block::SodiumLamp);
    }
    let wide = WALL * 2 + 3;
    land.take([x - WALL - 1, z - WALL - 1], [wide, wide]);
    land.keep(CAMP, 17.0);
}

/// Stones without mortar, a metre high, with boards on them here and there.
fn wall(site: &mut Site) {
    for along in -WALL..=WALL {
        let is_gap = (-GATE..GATE).contains(&along);
        for (i, at) in [[along, -WALL], [-WALL, along], [WALL, along], [along, WALL]]
            .into_iter()
            .enumerate()
        {
            // To the south there is the slope, and no way in.
            if is_gap && i != 3 {
                continue;
            }
            let part = (along + WALL + i as i32 * 5) % 12;
            let high = match part {
                0..=3 => 4,
                9 => 1,
                _ => 2,
            };
            let [x, z] = at;
            site.fill([x, 0, z], [1, high.min(2), 1], Block::Rock);
            if high > 2 {
                site.fill([x, 2, z], [1, high - 2, 1], Block::Planks);
            }
        }
    }
}
