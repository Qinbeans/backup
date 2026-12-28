//! How long it takes to make a level and the ways on it, and how large it is.
//!
//!     cargo run --release -p backup-sim --example pace -- [factory | forest | dam | moor]

use std::time::Instant;

use backup_sim::level::rooms::{dam, factory, forest, moor};
use backup_sim::level::{Level, Paths};
use backup_sim::player::BODY;
use backup_sim::utils::rng::Rng;

fn main() {
    let level: fn(u64) -> Level = match std::env::args().nth(1).as_deref() {
        Some("forest") => forest,
        Some("dam") => dam,
        Some("moor") => moor,
        _ => factory,
    };
    let since = Instant::now();
    let level = level(1);
    println!("the level: {:.0?}", since.elapsed());
    let since = Instant::now();
    let mut paths = Paths::new(&level, BODY);
    let places = paths.places().count();
    println!("the ways: {:.0?} for {places} places", since.elapsed());
    let mut rng = Rng::new(1);
    let ends = [0; 41].map(|_| paths.anywhere(&mut rng).unwrap_or_default());
    let since = Instant::now();
    for two in ends.windows(2) {
        paths.far(&level, two[0], two[1]);
    }
    println!("one way: {:.2?}", since.elapsed() / 40);
    let trees = level.trees.len();
    println!("{trees} trees, {} arrivals", level.arrivals.places.len());
}
