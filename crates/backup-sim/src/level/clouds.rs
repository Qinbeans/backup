//! Clouds that lie on a mountain as a layer. They rise and sink, and their waves drift along. Where
//! they are comes from the seed and the step alone, so that it is the same for everybody.
//!
//! `src/render/shaders/clouds.glsl` draws them in the same way: whoever is hidden in the picture is
//! hidden from enemies too.

use crate::STEP_RATE;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// The height of their middle, how far they get from it, and half of how thick they are, in metres.
pub const MIDDLE: f32 = 36.0;
pub const RISES: f32 = 7.0;
pub const HALF: f32 = 7.0;
/// How far their top and their bottom are from where they would be without waves, in metres.
pub const TOP: f32 = 3.5;
pub const BOTTOM: f32 = 2.0;
/// The two waves: how long they are along x and z, in parts of a wave for each metre.
pub const ALONG: [[f32; 2]; 2] = [[0.0131, 0.0098], [-0.0149, 0.0224]];
/// So many metres of them hide everything from people, and from enemies.
pub const HIDES: f32 = 12.0;
pub const HIDES_FROM_ENEMIES: f32 = 9.0;

/// A whole wave in the numbers that count on with the steps, so that they never lose anything.
const WHOLE: u64 = 1 << 20;
/// How many steps each wave takes to pass, and rising and sinking once in two ways.
const PASSES: [u64; 2] = [51 * STEP_RATE as u64, 41 * STEP_RATE as u64];
const SINKS: [u64; 2] = [310 * STEP_RATE as u64, 130 * STEP_RATE as u64];

/// Where they are at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// The height of their middle, in metres.
    pub middle: f32,
    /// How far each of the two waves is, from 0 to 1.
    pub waves: [f32; 2],
}

/// The clouds of one raid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clouds {
    /// Where everything begins, in parts of [`WHOLE`].
    begins: [u64; 4],
    /// Where they are in the step that the rules are at.
    now: Layer,
}

/// Up and down between -1 and 1, once for each whole number.
fn wave(at: f32) -> f32 {
    let part = ((at - at.floor()) * 2.0 - 1.0).abs();
    part * part * (3.0 - 2.0 * part) * 2.0 - 1.0
}

impl Clouds {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x0043_4c4f_5544);
        let begins = std::array::from_fn(|_| u64::from(rng.below(WHOLE as u32)));
        let now = Layer {
            middle: MIDDLE,
            waves: [0.0; 2],
        };
        let mut clouds = Self { begins, now };
        clouds.go_to(0);
        clouds
    }

    /// Where they are so many steps after the raid began, and a part of the next one.
    pub fn at(&self, step: u64, part: f32) -> Layer {
        let far = |which: usize, takes: u64| {
            let gone = step % takes * WHOLE / takes + self.begins[which];
            let more = part * WHOLE as f32 / takes as f32;
            ((gone % WHOLE) as f32 + more) / WHOLE as f32
        };
        let sinks = wave(far(0, SINKS[0])) * 0.7 + wave(far(1, SINKS[1])) * 0.3;
        Layer {
            middle: MIDDLE + sinks * RISES,
            waves: [far(2, PASSES[0]), far(3, PASSES[1])],
        }
    }

    /// Be where they are in this step from now on.
    pub fn go_to(&mut self, step: u64) {
        self.now = self.at(step, 0.0);
    }

    pub fn now(&self) -> Layer {
        self.now
    }
}

impl Layer {
    /// How high the bottom and the top are at a place, in metres.
    pub fn ends(&self, at: Vec3) -> [f32; 2] {
        let one = |i: usize| wave(at.x * ALONG[i][0] + at.z * ALONG[i][1] + self.waves[i]);
        let waves = (one(0) + one(1)) * 0.5;
        [
            self.middle - HALF + waves * BOTTOM,
            self.middle + HALF + waves * TOP,
        ]
    }

    /// How much of them there is between two places, in metres. Between the two, their top and
    /// bottom are taken to be straight.
    pub fn between(&self, from: Vec3, to: Vec3) -> f32 {
        let (near, far) = (self.ends(from), self.ends(to));
        let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
        // How far inside each end of the way is, below the top and above the bottom.
        for (a, b) in [
            (near[1] - from.y, far[1] - to.y),
            (from.y - near[0], to.y - far[0]),
        ] {
            if a <= 0.0 && b <= 0.0 {
                return 0.0;
            }
            if a < 0.0 {
                enters = enters.max(a / (a - b));
            } else if b < 0.0 {
                leaves = leaves.min(a / (a - b));
            }
        }
        (leaves - enters).max(0.0) * (to - from).length()
    }

    /// Whether a place is in them.
    pub fn has(&self, at: Vec3) -> bool {
        let [bottom, top] = self.ends(at);
        (bottom..top).contains(&at.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: u64 = STEP_RATE as u64 * 60;

    fn at(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    #[test]
    fn they_are_the_same_for_a_seed_and_a_step() {
        let mut one = Clouds::new(7);
        let two = Clouds::new(7);
        for step in [0, 1, 999, MINUTE * 90, u64::from(u32::MAX) * 9] {
            one.go_to(step);
            assert_eq!(one.now(), two.at(step, 0.0));
        }
        assert_ne!(Clouds::new(8).now(), two.now());
    }

    /// Nothing jumps from one step to the next, nor between them.
    #[test]
    fn they_drift_slowly() {
        let clouds = Clouds::new(3);
        let place = at(210.0, 0.0, 190.0);
        for step in 0..MINUTE * 12 {
            let [now, next] = [step, step + 1].map(|step| clouds.at(step, 0.0).ends(place));
            let between = clouds.at(step, 0.5).ends(place);
            for i in 0..2 {
                assert!((next[i] - now[i]).abs() < 0.02, "{step}: {now:?} {next:?}");
                assert!((between[i] - now[i]).abs() < 0.02, "{step}");
            }
        }
    }

    /// The foot of the mountain and its top are always free, and what lies between is not always
    /// in them, nor always out.
    #[test]
    fn a_safe_place_does_not_stay_one() {
        for seed in 0..12 {
            let clouds = Clouds::new(seed);
            let is_in = |high: f32| {
                let steps = (0..MINUTE * 12).step_by(60);
                let all = steps.clone().count();
                let within = steps.filter(|step| {
                    let layer = clouds.at(*step, 0.0);
                    layer.has(at(150.0, high, 220.0))
                });
                (within.count(), all)
            };
            assert_eq!(is_in(19.0).0, 0, "seed {seed}");
            assert_eq!(is_in(54.0).0, 0, "seed {seed}");
            let (within, all) = is_in(36.0);
            assert!(within * 3 > all && within < all, "seed {seed}: {within}");
        }
    }

    #[test]
    fn as_much_of_them_counts_as_one_looks_through() {
        let layer = Layer {
            middle: 40.0,
            waves: [0.0; 2],
        };
        // Along a line on which the waves are the same everywhere, more or less.
        let near = |a: f32, b: f32| (a - b).abs() < 0.2;
        let place = |up: f32| at(100.0, up, 100.0);
        let [bottom, top] = layer.ends(place(0.0));
        assert!(near(layer.between(place(10.0), place(90.0)), top - bottom));
        assert!(near(layer.between(place(90.0), place(10.0)), top - bottom));
        assert!(near(layer.between(place(10.0), place(bottom + 3.0)), 3.0));
        assert!(near(layer.between(place(39.0), place(41.0)), 2.0));
        assert_eq!(layer.between(place(10.0), place(20.0)), 0.0);
        assert_eq!(layer.between(place(70.0), at(300.0, 60.0, 9.0)), 0.0);
        let inside = layer.between(place(40.0), at(130.0, 40.0, 140.0));
        assert!(near(inside, 50.0), "{inside}");
    }
}
