//! Every block of a level as text, for `tools/levels/plan.py`: its size, where one starts and
//! where enemies come from, the corners of its cars and what one can reach on foot, and then a line
//! for each block that is not air, or of the moor and the mountain for the uppermost in each column.
//!
//!     cargo run -p backup-sim --example blocks -- SEED [factory | forest | dam | moor | carpathia | quarry]

use backup_sim::level::rooms::{carpathia, dam, factory, forest, moor, quarry};
use backup_sim::level::{Block, Level, Paths};
use backup_sim::player::BODY;

fn main() {
    let mut words = std::env::args().skip(1);
    let seed = words.next().and_then(|seed| seed.parse().ok()).unwrap_or(1);
    let level = match words.next().as_deref() {
        Some("dam") => dam(seed),
        Some("forest") => forest(seed),
        Some("moor") => moor(seed),
        Some("carpathia") => carpathia(seed),
        Some("quarry") => quarry(seed),
        _ => factory(seed),
    };
    print(&level);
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
    for car in &level.cars {
        let [wide, long] = car.kind.size().map(|size| size / 2.0);
        let corners = [(-wide, -long), (wide, -long), (wide, long), (-wide, long)];
        let corners = corners.map(|(right, back)| {
            let at = car.place([right, 0.0, back]);
            format!("{} {}", at.x, at.z)
        });
        println!("car {} {}", car.at.y, corners.join(" "));
    }
    for at in Paths::new(level, BODY).places() {
        println!("reached {} {} {}", at.x, at.y, at.z);
    }
    for one in &level.containers {
        println!("container {} {} {}", one.at().x, one.at().y, one.at().z);
    }
    if level.goes_on {
        return from_above(level);
    }
    for ([x, y, z], block) in level.blocks().filter(|(_, block)| *block != Block::Air) {
        println!("{block:?} {x} {y} {z}");
    }
}

/// Only the uppermost of each column, as nothing else is seen from there.
fn from_above(level: &Level) {
    let [wide, high, long] = level.size();
    for (z, x) in (0..long).flat_map(|z| (0..wide).map(move |x| (z, x))) {
        let mut down = (0..high).rev().map(|y| (y, level.block([x, y, z])));
        let is_seen = |block| !matches!(block, Block::Air | Block::Brink);
        if let Some((y, block)) = down.find(|(_, block)| is_seen(*block)) {
            println!("{block:?} {x} {y} {z}");
        }
        hollows(level, [x, z]);
    }
}

/// Galleries and rooms in a column, each from its floor to its ceiling.
fn hollows(level: &Level, [x, z]: [i32; 2]) {
    let is_air = |y| level.block([x, y, z]) == Block::Air;
    let top = (0..level.size()[1]).rev().find(|y| !is_air(*y));
    let mut floor = None;
    for y in 1..=top.unwrap_or(0) {
        match (floor, is_air(y)) {
            (None, true) => floor = Some(y),
            (Some(from), false) => {
                println!("hollow {x} {from} {z} {y}");
                floor = None;
            }
            _ => {}
        }
    }
}
