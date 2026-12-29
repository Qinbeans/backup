//! What the dark hides. Whoever is in it is seen from less far away, unless a light is on them: one of
//! their own, or that of a lamp.

use super::Whom;
use crate::level::Level;
use crate::time::Time;
use crate::utils::vec3::Vec3;

/// How far enemies see in the middle of the night, as a part of how far they do by day.
const SEES: f32 = 0.4;
/// Whoever is as near as this to a lamp stands in its light, in metres.
const LIT: f32 = 5.0;

/// How dark it is now, and where it is not.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Night<'a> {
    dark: f32,
    lamps: &'a [Vec3],
}

impl<'a> Night<'a> {
    /// Where there is no sky, it is always the same.
    pub fn at(time: Time, level: &Level, lamps: &'a [Vec3]) -> Self {
        let dark = if level.has_sky { time.dark() } else { 0.0 };
        Self { dark, lamps }
    }

    /// How far one sees somebody who is in the dark, as a part of how far one does by day.
    pub fn sees(&self) -> f32 {
        1.0 - (1.0 - SEES) * self.dark
    }

    /// Whether a light shows somebody.
    pub fn shows(&self, level: &Level, whom: &Whom) -> bool {
        let is_in = |lamp: &&Vec3| (**lamp - whom.chest).length() < LIT;
        let mut near = self.lamps.iter().filter(is_in);
        whom.seen > 1.0 || near.any(|lamp| level.is_open(whom.chest, *lamp))
    }
}
