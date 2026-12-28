//! The ground of a level that is too large to draw all of it as it is: only what is near by is, and
//! further off it is simpler.

pub mod far;
pub mod near;

use backup_sim::level::Level;

pub use near::Near;

/// The edge of the squares that are drawn one way or the other, in blocks.
pub const SQUARE: i32 = 64;

/// The lowest corner of every square of a level.
pub fn squares(level: &Level) -> Vec<[i32; 2]> {
    let [wide, _, long] = level.size();
    let steps = |long: i32| (0..long).step_by(SQUARE as usize);
    steps(long)
        .flat_map(|z| steps(wide).map(move |x| [x, z]))
        .collect()
}
