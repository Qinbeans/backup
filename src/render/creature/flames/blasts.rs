//! What is seen where something goes off: a moment of fire, dirt that is thrown up and falls, and a
//! cloud that hangs there for a while. It is over soon, and one can see through it again.

use backup_sim::utils::vec3::Vec3;

use super::Flames;

/// How many of each there are for one that hurts as far as [`USUAL`] metres.
const FIRE: f32 = 46.0;
const CLOUD: f32 = 44.0;
const DIRT: f32 = 38.0;
const USUAL: f32 = 3.5;
/// Seconds that the cloud hangs there, and that dirt is in the air at most.
const HANGS: f32 = 3.4;
const FALLS: f32 = 1.3;
/// How much brighter it is than the fire of a lance, for a moment.
const BRIGHT: f32 = 3.2;
const NONE_THERE: f32 = 0.12;

impl Flames {
    /// Something goes off there that hurts this far, in metres. `soil` is the colour of what it throws
    /// up, if it lies on something.
    pub fn go_off(&mut self, at: Vec3, wide: f32, soil: Option<[u8; 3]>) {
        let much = (wide / USUAL).clamp(0.5, 1.7);
        let some = |count: f32| (count * much) as usize;
        let at = at + Vec3::new(0.0, 0.1, 0.0);
        for _ in 0..some(FIRE) {
            let to = Vec3::new(self.about(), self.about().abs() * 0.9, self.about());
            let (speed, size) = (9.0 + 5.0 * self.about(), (2.4 + self.about()) * much);
            self.add(|lick| {
                (lick.from, lick.ahead, lick.way) = (at, to.normalized(), wide * 0.35);
                (lick.speed, lick.size, lick.lasts) = (speed, size, 0.3);
            });
        }
        for _ in 0..some(CLOUD) {
            let to = Vec3::new(self.about(), self.about().abs() * 0.8 + 0.1, self.about());
            let (way, size) = (wide * (0.35 + 0.2 * self.about()), 4.0 + 1.6 * self.about());
            let speed = 2.6 + 1.4 * self.about();
            let lasts = HANGS * (0.75 + 0.25 * self.about());
            let is_pale = self.about() > 0.0;
            self.add(|lick| {
                (lick.from, lick.ahead, lick.way) = (at, to.normalized(), way);
                (lick.speed, lick.size, lick.lasts) = (speed, size * much, lasts);
                (lick.is_smoke, lick.is_pale) = (true, is_pale);
            });
        }
        let Some(soil) = soil else {
            self.light = (at, BRIGHT);
            return;
        };
        for _ in 0..some(DIRT) {
            let to = Vec3::new(self.about() * 0.55, 1.0, self.about() * 0.55);
            let (speed, size) = (6.0 + 2.6 * self.about(), 1.1 + 0.5 * self.about());
            let shade = 1.0 + 0.25 * self.about();
            let soil = soil.map(|channel| f32::from(channel) * shade);
            self.add(|lick| {
                (lick.from, lick.ahead, lick.way) = (at, to.normalized(), f32::MAX);
                (lick.speed, lick.size, lick.lasts) = (speed, size, FALLS);
                lick.falls = Some(soil);
            });
        }
        self.light = (at + Vec3::new(0.0, 0.6, 0.0), BRIGHT);
    }

    /// `delta` seconds of what a round in the air leaves behind it, so that one sees it come.
    pub fn streak(&mut self, at: Vec3, delta: f32) {
        if self.rng.below(1000) as f32 >= 60.0 * delta * 1000.0 {
            return;
        }
        self.add(|lick| {
            (lick.from, lick.ahead, lick.way) = (at, Vec3::new(0.0, 1.0, 0.0), NONE_THERE);
            (lick.speed, lick.size, lick.lasts) = (0.2, 0.8, 0.5);
            (lick.is_smoke, lick.is_pale) = (true, true);
        });
    }
}
