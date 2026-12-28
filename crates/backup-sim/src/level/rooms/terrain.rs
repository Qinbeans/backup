//! What the ground outdoors is made with.

use crate::utils::rng::Rng;

/// Smooth, from 0 to 1, and different every `wide` metres.
pub fn noise([x, z]: [f32; 2], wide: f32, which: u64) -> f32 {
    let (x, z) = (x / wide + 64.0, z / wide + 64.0);
    let (left, top) = (x.floor(), z.floor());
    let smooth = |n: f32| n * n * (3.0 - 2.0 * n);
    let (right, down) = (smooth(x - left), smooth(z - top));
    let at = |dx: u64, dz: u64| {
        let corner = (left as u64 + dx) << 32 | (top as u64 + dz) << 8 | which;
        Rng::new(corner).below(1 << 16) as f32 / 65536.0
    };
    let mix = |a: f32, b: f32, part: f32| a + (b - a) * part;
    mix(
        mix(at(0, 0), at(1, 0), right),
        mix(at(0, 1), at(1, 1), right),
        down,
    )
}

/// From 0 at `from` to 1 at `to` and beyond.
pub fn rise(from: f32, to: f32, n: f32) -> f32 {
    let part = ((n - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// Take off whatever is more than one block higher than what is beside it, in rows this wide.
pub fn level_off(high: &mut [i32], wide: i32) {
    let long = high.len() as i32 / wide;
    for i in 0..high.len() {
        let (x, z) = (i as i32 % wide, i as i32 / wide);
        if x > 0 {
            high[i] = high[i].min(high[i - 1] + 1);
        }
        if z > 0 {
            high[i] = high[i].min(high[i - wide as usize] + 1);
        }
    }
    for i in (0..high.len()).rev() {
        let (x, z) = (i as i32 % wide, i as i32 / wide);
        if x < wide - 1 {
            high[i] = high[i].min(high[i + 1] + 1);
        }
        if z < long - 1 {
            high[i] = high[i].min(high[i + wide as usize] + 1);
        }
    }
}
