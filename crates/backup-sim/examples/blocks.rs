//! Every block of a level as text, for `tools/levels/plan.py`: its size, where one starts and
//! where enemies come from, the corners of its cars and what one can reach on foot, and then a line
//! for each block that is not air.
//!
//!     cargo run -p backup-sim --example blocks -- SEED [factory | dam | moor]

use backup_sim::level::rooms::{dam, factory, moor};
use backup_sim::level::{Block, Level, Paths};
use backup_sim::player::BODY;

fn main() {
    let mut words = std::env::args().skip(1);
    let seed = words.next().and_then(|seed| seed.parse().ok()).unwrap_or(1);
    let level = match words.next().as_deref() {
        Some("dam") => dam(seed),
        Some("moor") => moor(seed),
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
    for ([x, y, z], block) in level.blocks().filter(|(_, block)| *block != Block::Air) {
        println!("{block:?} {x} {y} {z}");
    }
}
