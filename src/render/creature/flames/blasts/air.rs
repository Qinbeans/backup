//! What a blast does to the air around it: a wave that runs outwards and bends what is behind it, and
//! dust that hangs low and thins.

use backup_sim::level::Level;
use backup_sim::utils::vec3::Vec3;

use crate::render::shaders::{HAZES, Haze, WAVES, Wave};
use crate::render::view::Head;

/// How fast the wave is to look at, in metres a second, and how long it is seen.
const RUNS: f32 = 34.0;
const SEEN: f32 = 0.32;
/// How thick its shell is, in metres, and how far it bends the picture, in halves of its height.
const SHELL: f32 = 0.7;
const BENDS: f32 = 0.09;
/// Metres in which it gets three times as weak.
const WEAKER: f32 = 8.0;
/// Seconds that dust hangs, how quickly it opens, and how quickly it thins.
const HANGS: f32 = 3.0;
const OPENS: f32 = 5.0;
const THINS: f32 = 1.8;
/// How much of what is behind its middle it hides at first, as a power of e.
const THICK: f32 = 2.7;
/// How high it gets for how wide it is.
const LOW: f32 = 0.42;
/// It ends this much behind walls, so that none of them stands free of it.
const BEHIND: f32 = 1.12;
/// How much its flash lights the dust, and for how long.
const LIT: [f32; 3] = [0.5, 0.3, 0.1];
const FLASH: f32 = 0.12;

/// The air at one blast.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    at: Vec3,
    age: f32,
    /// How far dust gets to the low and the high end of each axis, in metres.
    ends: [Vec3; 2],
    /// As it is lit there.
    color: [f32; 3],
    /// From 0 to 1.
    wave: f32,
    dust: f32,
}

impl Air {
    /// `wide` is how far the dust gets in the open. `wave` and `dust` are how much there is of them.
    pub fn new(
        at: Vec3,
        wide: f32,
        color: [f32; 3],
        [wave, dust]: [f32; 2],
        level: &Level,
    ) -> Self {
        let from = at + Vec3::new(0.0, 0.4, 0.0);
        let free = |x: f32, y: f32, z: f32, most: f32| {
            let ahead = Vec3::new(x, y, z);
            (level.first_hit_within(from, ahead, most).at - from)
                .length()
                .min(most)
        };
        let high = wide * LOW;
        let low = Vec3::new(
            free(-1.0, 0.0, 0.0, wide),
            free(0.0, -1.0, 0.0, 1.0),
            free(0.0, 0.0, -1.0, wide),
        );
        let high = Vec3::new(
            free(1.0, 0.0, 0.0, wide),
            free(0.0, 1.0, 0.0, high),
            free(0.0, 0.0, 1.0, wide),
        );
        let (age, at) = (0.0, from);
        let ends = [low, high];
        Self {
            at,
            age,
            ends,
            color,
            wave,
            dust,
        }
    }

    /// False once nothing is left of it.
    pub fn go_on(&mut self, delta: f32) -> bool {
        self.age += delta;
        self.age < HANGS
    }

    pub fn haze(&self) -> Haze {
        let opens = 0.25 + 0.75 * (1.0 - (-self.age * OPENS).exp()) + 0.08 * self.age;
        let [low, high] = self.ends.map(|end| end * (opens * BEHIND));
        let half = (low + high) * 0.5;
        let half = Vec3::new(half.x.max(0.3), half.y.max(0.3), half.z.max(0.3));
        let ends = ((HANGS - self.age) * 2.0).min(1.0);
        let much =
            THICK * self.dust * (self.age / 0.05).min(1.0) * (-self.age * THINS).exp() * ends;
        // As much is before what is behind it, however large it is.
        let thick = much / (4.0 / 3.0 * half.x.max(half.z));
        let flash = (1.0 - self.age / FLASH).max(0.0);
        Haze {
            middle: self.at + (high - low) * 0.5,
            half,
            thick,
            color: std::array::from_fn(|i| (self.color[i] + LIT[i] * flash).min(1.0)),
        }
    }

    /// None if it is over, behind the eye or a wall, or has run past the eye.
    pub fn wave(&self, (head, field): (&Head, f32), level: &Level) -> Option<Wave> {
        let radius = self.age * RUNS;
        let way = self.at - head.eye;
        let far = way.length();
        if self.age > SEEN || self.wave <= 0.0 || radius >= far * 0.96 {
            return None;
        }
        let along = |x, y, z| way.dot(head.turn(Vec3::new(x, y, z)));
        let ahead = along(0.0, 0.0, -1.0);
        let hit = level.first_hit_within(head.eye, way.normalized(), far);
        if ahead < 0.3 || (hit.at - head.eye).length() + 0.4 < far {
            return None;
        }
        let near = 1.0 / ((field.to_radians() / 2.0).tan() * ahead);
        // The edge of a ball is seen further out than its middle is wide.
        let edge = (1.0 - (radius / far).powi(2)).sqrt();
        let part = self.age / SEEN;
        let fades = (1.0 - part * part) * (-radius / WEAKER).exp() * (edge * 2.0).min(1.0);
        Some(Wave {
            at: [along(1.0, 0.0, 0.0), along(0.0, 1.0, 0.0)].map(|side| side * near),
            radius: radius / edge * near,
            wide: SHELL * near * (1.0 + part),
            shifts: (BENDS * self.wave * fades).min(SHELL * near * 0.6),
        })
    }
}

/// Those of the last few blasts.
#[derive(Default)]
pub struct Airs(Vec<Air>);

impl Airs {
    pub fn add(&mut self, air: Air) {
        if self.0.len() >= HAZES.min(WAVES) {
            self.0.remove(0);
        }
        self.0.push(air);
    }

    pub fn update(&mut self, delta: f32) {
        self.0.retain_mut(|air| air.go_on(delta));
    }

    pub fn hazes(&self) -> Vec<Haze> {
        self.0.iter().map(Air::haze).collect()
    }

    pub fn waves(&self, eye: (&Head, f32), level: &Level) -> Vec<Wave> {
        self.0
            .iter()
            .filter_map(|air| air.wave(eye, level))
            .collect()
    }
}
