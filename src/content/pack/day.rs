//! What the light outdoors is like at each time of the day. This one place knows it: whatever else is
//! to change it, such as weather, belongs into [`Air::at`].

use anyhow::{Context, Result, ensure};
use backup_sim::time::{Above, Time};
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;

use super::map::{Air, Fog, Sky};

/// The most moments that a day can have.
const HOURS: usize = 10;
/// For so much of its way after it has risen and before it sets, the sun and the moon are dimmed.
const LOW: f32 = 0.065;
/// Daylight that gets everywhere: so much of the light in rooms does not go with that outdoors.
const STAYS: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day {
    /// The way to the sun at its highest, and to the moon: right, up and back. They rise and set to
    /// either side of it.
    pub highest: [f32; 3],
    /// How many stars there are.
    #[serde(default)]
    pub stars: u16,
    pub hours: Hours,
}

/// In their order. Between two of them the light is between theirs.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Vec<Hour>")]
pub struct Hours([Option<Hour>; HOURS]);

/// What it is like at one time.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hour {
    /// From 0 to 24.
    pub at: f32,
    /// What comes from everywhere, and from the sun or the moon.
    pub light: [f32; 3],
    pub shines: [f32; 3],
    pub fog: Fog,
    /// The colour of the sky straight up.
    pub sky: [u8; 3],
    /// How much there is to see of the stars, from 0 to 1.
    #[serde(default)]
    pub stars: f32,
}

/// The sun or the moon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skylight {
    pub color: [f32; 3],
    pub is_sun: bool,
    /// The way to it, one long.
    pub towards: Vec3,
    /// How much of its way over the sky is done, from 0 to 1.
    pub way: f32,
}

impl TryFrom<Vec<Hour>> for Hours {
    type Error = String;

    fn try_from(all: Vec<Hour>) -> Result<Self, String> {
        if !(2..=HOURS).contains(&all.len()) {
            return Err(format!("there have to be from 2 to {HOURS} hours"));
        }
        let mut all = all.into_iter();
        Ok(Self(std::array::from_fn(|_| all.next())))
    }
}

impl Hours {
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Hour> + Clone {
        self.0.iter().flatten()
    }

    fn at(&self, hours: f32) -> Option<Hour> {
        let (first, last) = (self.iter().next()?, self.iter().next_back()?);
        let before = self.iter().rev().find(|hour| hour.at <= hours);
        let after = self.iter().find(|hour| hour.at > hours);
        // From the last one of a day to the first one of the next.
        let since = (hours - before.map_or(last.at - 24.0, |hour| hour.at)).max(0.0);
        let long = after.map_or(first.at + 24.0, |hour| hour.at)
            - before.map_or(last.at - 24.0, |hour| hour.at);
        let part = since / long.max(0.01);
        Some(before.unwrap_or(last).mix(after.unwrap_or(first), part))
    }
}

fn mix(a: f32, b: f32, part: f32) -> f32 {
    a + (b - a) * part
}

fn mix_light(a: [f32; 3], b: [f32; 3], part: f32) -> [f32; 3] {
    std::array::from_fn(|i| mix(a[i], b[i], part))
}

fn mix_color(a: [u8; 3], b: [u8; 3], part: f32) -> [u8; 3] {
    std::array::from_fn(|i| mix(f32::from(a[i]), f32::from(b[i]), part).round() as u8)
}

impl Fog {
    /// What is between this one and another.
    pub fn mix(&self, other: &Self, part: f32) -> Self {
        Self {
            color: mix_color(self.color, other.color, part),
            from: mix(self.from, other.from, part),
            to: mix(self.to, other.to, part),
        }
    }
}

impl Hour {
    fn mix(&self, other: &Self, part: f32) -> Self {
        Self {
            at: mix(self.at, other.at, part),
            light: mix_light(self.light, other.light, part),
            shines: mix_light(self.shines, other.shines, part),
            fog: self.fog.mix(&other.fog, part),
            sky: mix_color(self.sky, other.sky, part),
            stars: mix(self.stars, other.stars, part),
        }
    }

    fn bright(&self) -> f32 {
        self.light.iter().sum()
    }

    /// The light on what lies open below the sky.
    fn lit(&self) -> [f32; 3] {
        std::array::from_fn(|i| self.light[i] + self.shines[i] * 0.5)
    }

    fn brightest(&self) -> f32 {
        self.lit().into_iter().fold(0.0, f32::max)
    }
}

impl Day {
    /// The way to the sun or the moon after so much of its own way over the sky.
    pub fn towards(&self, way: f32) -> Vec3 {
        let [x, y, z] = self.highest;
        let highest = Vec3::new(x, y, z).normalized();
        // It rises in the east, which is to the right.
        let side = Vec3::new(highest.z, 0.0, -highest.x).normalized();
        let rises = if side.x < 0.0 { side * -1.0 } else { side };
        let (up, along) = (way * std::f32::consts::PI).sin_cos();
        rises * along + highest * up
    }

    pub(super) fn check(&self) -> Result<()> {
        let is_up = self.highest.iter().all(|n| n.is_finite()) && self.highest[1] > 0.0;
        let is_aside = self.highest[0] != 0.0 || self.highest[2] != 0.0;
        ensure!(
            is_up && is_aside,
            "highest has to be above the ground, but not straight up"
        );
        ensure!(self.stars <= 2000, "stars are at most 2000");
        ensure!(
            self.hours.iter().map(|hour| hour.at).is_sorted(),
            "hours have to be in their order"
        );
        for hour in self.hours.iter() {
            let check = || {
                let bright = |light: [f32; 3]| light.iter().all(|n| (0.0..=2.0).contains(n));
                ensure!((0.0..24.0).contains(&hour.at), "at has to be from 0 to 24");
                ensure!(bright(hour.light), "light has to be from 0 to 2");
                ensure!(bright(hour.shines), "shines has to be from 0 to 2");
                ensure!(
                    (0.0..=1.0).contains(&hour.stars),
                    "stars has to be from 0 to 1"
                );
                hour.fog.check()
            };
            check().with_context(|| format!("hours: {}", hour.at))?;
        }
        Ok(())
    }
}

impl Air {
    /// The same as it is at this time. Where there is no day, it always stays as it is.
    pub fn at(&self, time: Time) -> Self {
        let now = |day: &Day| Some((*day, day.hours.at(time.hours())?));
        let Some((day, hour)) = self.day.as_ref().and_then(now) else {
            return *self;
        };
        let brightest = day.hours.iter().map(Hour::bright).fold(0.01, f32::max);
        let share = STAYS + (1.0 - STAYS) * hour.bright() / brightest;
        let inside = self.inside.map(|inside| {
            let color = inside.fog.color.map(|n| (f32::from(n) * share) as u8);
            super::map::Inside {
                light: inside.light.map(|n| n * share),
                fog: Fog {
                    color,
                    ..inside.fog
                },
            }
        });
        // They are lit like the ground below them.
        let clouds = self.clouds.map(|clouds| {
            let brightest = day.hours.iter().map(Hour::brightest).fold(0.01, f32::max);
            let color = std::array::from_fn(|i| {
                (f32::from(clouds.color[i]) * hour.lit()[i] / brightest) as u8
            });
            super::map::Clouds { color }
        });
        let (above, way) = time.above();
        // One goes when the other comes, and nobody sees the light jump.
        let high = (way.min(1.0 - way) / LOW).clamp(0.0, 1.0);
        Self {
            light: hour.light,
            fog: hour.fog,
            sky: Some(Sky {
                top: hour.sky,
                stars: hour.stars,
            }),
            shines: Some(Skylight {
                color: hour.shines.map(|n| n * high),
                is_sun: above == Above::Sun,
                towards: day.towards(way),
                way,
            }),
            inside,
            clouds,
            ..*self
        }
    }

    /// The furthest that one sees at any time, in metres.
    pub fn furthest(&self) -> f32 {
        let hours = self.day.iter().flat_map(|day| day.hours.iter());
        hours.map(|hour| hour.fog.to).fold(self.fog.to, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::time::DAY;

    use super::*;
    use crate::content::maps;

    #[test]
    fn the_light_never_jumps() {
        for map in maps::open().unwrap() {
            let at = |step| map.air.at(Time::from_steps(step));
            // Ten seconds of the player's.
            for step in (0..DAY).step_by(600) {
                let (now, next) = (at(step), at(step + 600));
                let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 0.03);
                assert!(near(now.light, next.light), "{} at {step}", map.id);
                let colors = [now, next].map(|air| air.shines.map_or([0.0; 3], |one| one.color));
                assert!(near(colors[0], colors[1]), "{} at {step}", map.id);
                let fog = [now, next].map(|air| air.fog.color.map(|n| f32::from(n) / 255.0));
                assert!(near(fog[0], fog[1]), "{} at {step}", map.id);
            }
        }
    }

    #[test]
    fn nights_are_dark_and_not_black_and_the_factory_has_none() {
        for map in maps::open().unwrap().iter().filter(|map| map.is_open()) {
            let [noon, night] = [Time::NOON, Time::of_clock(0, 0)].map(|time| map.air.at(time));
            if map.id == "factory" {
                assert_eq!(noon, night);
                continue;
            }
            let bright = |air: &Air| {
                let shines = air.shines.unwrap();
                assert!(shines.towards.y > 0.0);
                (0..3).map(|i| air.light[i] + shines.color[i]).sum::<f32>()
            };
            let share = bright(&night) / bright(&noon);
            assert!((0.2..0.6).contains(&share), "{}: {share}", map.id);
            assert_eq!(noon.sky.unwrap().stars, 0.0);
            assert_eq!(night.sky.unwrap().stars, 1.0);
        }
    }

    #[test]
    fn clouds_are_as_dark_as_the_land_by_night() {
        let maps = maps::open().unwrap();
        let mut all = maps.iter().filter(|map| map.air.clouds.is_some());
        let air = all.next().unwrap().air;
        let bright = |time| -> u32 {
            let color = air.at(time).clouds.unwrap().color;
            color.into_iter().map(u32::from).sum()
        };
        let [noon, night] = [Time::NOON, Time::of_clock(0, 0)].map(bright);
        assert!(noon > 400 && night * 3 < noon * 2, "{noon} {night}");
    }
}
