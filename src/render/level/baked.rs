//! The light on a corner of something that stays where it is, for every time of the day. It is worked
//! out while a level loads, and from then on the graphics card puts it together: nothing has to be made
//! again when the sun goes on.

use super::light::to_color;
use crate::render::voxel::Corner;

/// How many places of the sun and the moon shadows are known for. Between two of them one shadow goes
/// while the next one comes. `world.vert` has as many.
pub const WAYS: usize = 8;
/// The most of each share that can be told, and in how many steps.
const MOST_AROUND: f32 = 2.0;
const AROUND: f32 = 4095.0;
const MOST_SHINES: f32 = 1.5;
const SHINES: f32 = 63.0;

/// How much of its way over the sky is done at each of those places.
pub fn way(place: usize) -> f32 {
    (place as f32 + 0.5) / WAYS as f32
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Baked {
    pub lamps: [f32; 3],
    /// How much there is of the light outdoors, and of that in rooms.
    pub around: f32,
    pub inside: f32,
    /// And of that from the sky, for each of the [`WAYS`].
    pub shines: [f32; WAYS],
}

impl Baked {
    pub fn times(self, much: f32) -> Self {
        Self::default().plus(self, much)
    }

    /// With so much of another.
    pub fn plus(self, other: Self, much: f32) -> Self {
        Self {
            lamps: std::array::from_fn(|i| self.lamps[i] + other.lamps[i] * much),
            around: self.around + other.around * much,
            inside: self.inside + other.inside * much,
            shines: std::array::from_fn(|i| self.shines[i] + other.shines[i] * much),
        }
    }

    /// What of it changes, as `world.vert` reads it.
    pub fn sky(&self) -> [f32; 3] {
        let step = |much: f32, most: f32, steps: f32| {
            (much / most * steps).round().clamp(0.0, steps) as u32
        };
        let around = |much| step(much, MOST_AROUND, AROUND);
        let shines = |from: usize| {
            let four = self.shines[from..from + 4].iter().rev();
            four.fold(0, |all, much| all << 6 | step(*much, MOST_SHINES, SHINES))
        };
        // All of them stay below what a number with a point counts without leaving any out.
        [
            around(self.around) | around(self.inside) << 12,
            shines(0),
            shines(4),
        ]
        .map(|n| (n + 1) as f32)
    }
}

impl From<Baked> for Corner {
    fn from(baked: Baked) -> Self {
        Self {
            color: baked.lamps.map(to_color),
            sky: baked.sky(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::voxel::NO_SKY;

    /// As the shader does it.
    fn read([around, first, second]: [f32; 3]) -> (f32, f32, [f32; WAYS]) {
        let whole = [around, first, second].map(|n| n as u32 - 1);
        let around = |n: u32| (n & 4095) as f32 / AROUND * MOST_AROUND;
        let shines = |i: usize| {
            let n = whole[1 + i / 4] >> (6 * (i % 4)) & 63;
            n as f32 / SHINES * MOST_SHINES
        };
        (
            around(whole[0]),
            around(whole[0] >> 12),
            std::array::from_fn(shines),
        )
    }

    #[test]
    fn the_shader_reads_what_was_written() {
        let one = Baked {
            around: 0.83,
            inside: 0.17,
            shines: [0.0, 0.1, 0.4, 0.7, 1.0, 1.27, 9.0, 0.02],
            ..Baked::default()
        };
        let (around, inside, shines) = read(one.sky());
        assert!((around - 0.83).abs() < 1e-3 && (inside - 0.17).abs() < 1e-3);
        for (read, wrote) in shines.into_iter().zip(one.shines) {
            assert!((read - wrote.min(MOST_SHINES)).abs() < 0.013, "{wrote}");
        }
        assert_eq!(Baked::default().sky(), NO_SKY);
        let most = Baked {
            around: 9.0,
            inside: 9.0,
            shines: [9.0; WAYS],
            ..Baked::default()
        };
        let (around, inside, shines) = read(most.sky());
        assert_eq!((around, inside), (MOST_AROUND, MOST_AROUND));
        assert_eq!(shines, [MOST_SHINES; WAYS]);
    }
}
