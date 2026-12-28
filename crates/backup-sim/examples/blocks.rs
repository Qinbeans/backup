//! Every block of the factory as text, for `tools/levels/plan.py`: its size, where one starts
//! and where enemies come from, and then a line for each block that is not air.
//!
//!     cargo run -p backup-sim --example blocks -- SEED

use backup_sim::level::rooms::factory;
use backup_sim::level::{Block, Level};

fn main() {
    let seed = std::env::args().nth(1).and_then(|seed| seed.parse().ok());
    print(&factory(seed.unwrap_or(1)));
}

fn print(level: &Level) {
    let [x, y, z] = level.size();
    println!("size {x} {y} {z}");
    println!(
        "start {} {} {}",
        level.spawn.x, level.spawn.y, level.spawn.z
    );
    for at in &level.arrivals.places {
        println!("arrival {} {} {}", at.x, at.y, at.z);
    }
    for ([x, y, z], block) in level.blocks().filter(|(_, block)| *block != Block::Air) {
        println!("{block:?} {x} {y} {z}");
    }
}
