//! What the player sees with: their eyes, night vision goggles, or a scope that shows how warm
//! things are.

mod goggles;
mod heat;
mod shader;
mod tubes;
mod veil;

use crate::content::pack::Air;

use super::shaders::Look;

pub use goggles::{BOXES, Goggles, show};
pub use heat::warmth;
pub use shader::{TUBES, Told, whole};
pub use tubes::{Round, ToldTubes, Tubes};
pub use veil::Veil;

/// How much further one sees in the dark with night vision, as it is the dark that hides most
/// there, and with warmth, which gets through fog, but not through all of it.
const NIGHT_FURTHER: f32 = 1.3;
const HEAT_FURTHER: f32 = 1.8;
/// What a thermal scope leaves of mist that lies low.
const HEAT_MIST: f32 = 0.5;
/// The light that night vision makes out of what there is around somebody, how little and how much
/// it can do for that, and the seconds in which it gets most of the way there.
const BRIGHT: f32 = 0.75;
const GAIN: (f32, f32) = (4.0, 16.0);
const SETTLES: f32 = 0.35;
/// From how much light on it is too bright for that, where nearly nothing is seen, and how much that is.
const DAY: (f32, f32) = (0.35, 0.9);
const DAZED: f32 = 0.96;
/// How warm the air looks through a thermal scope, as in vision.glsl.
const AIR: f32 = 0.09;
/// What a laser is drawn in for goggles that leave only edges. Nothing else is more green than red and blue
/// there, and screen.frag makes it shine.
const LASER: [u8; 3] = [0, 255, 0];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Sees {
    #[default]
    Eye,
    /// `gain` is how many times brighter everything is, and the brightest channel of `phosphor` is 1.
    Night {
        gain: f32,
        phosphor: [f32; 3],
        /// Whether only the edges of everything are left of it, and those of what is warm shine.
        outlines: bool,
    },
    /// How warm everything is, through a scope or goggles.
    Heat,
}

impl Sees {
    /// Whether bodies have to be marked as warm for it.
    pub fn needs_warmth(self) -> bool {
        matches!(self, Self::Heat | Self::Night { outlines: true, .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vision {
    pub sees: Sees,
    /// The part of the picture in which that is so.
    pub round: Round,
    /// Whether what is beside it is seen with the eye alone.
    pub bare: bool,
    /// How much of it a light in the eyes takes, or the day, from 0 to 1.
    pub veil: f32,
    /// How far it is out of focus, from 0 to 1.
    pub blur: f32,
}

impl Default for Vision {
    fn default() -> Self {
        Self {
            sees: Sees::Eye,
            round: Tubes::Two.round([1.0; 2]),
            bare: false,
            veil: 0.0,
            blur: 0.0,
        }
    }
}

impl Vision {
    /// The look of the world through it.
    pub fn look(&self, look: Look) -> Look {
        let further = match self.sees {
            Sees::Eye => return look,
            Sees::Night { .. } => NIGHT_FURTHER,
            Sees::Heat => HEAT_FURTHER,
        };
        let [up_to, fades, hides] = look.mist;
        let left = if self.sees == Sees::Heat {
            HEAT_MIST
        } else {
            1.0
        };
        Look {
            fog_range: look.fog_range.map(|away| away * further),
            mist: [up_to, fades, hides * left],
            ..look
        }
    }

    /// The colour of what is so far away that only the fog is seen.
    pub fn furthest(&self, air: &Air) -> [u8; 3] {
        match self.sees {
            Sees::Heat => [(AIR * 255.0) as u8; 3],
            _ => self.light(air.fog.color),
        }
    }

    /// How a light looks that is drawn in its own colour.
    pub fn light(&self, light: [u8; 3]) -> [u8; 3] {
        match self.sees {
            Sees::Night { gain, phosphor, .. } => {
                let [r, g, b] = light.map(|channel| f32::from(channel) / 255.0);
                // As in vision.glsl.
                let grey = 0.3 * r + 0.59 * g + 0.11 * b;
                let much = 1.0 - (-1.3 * grey * gain).exp();
                phosphor.map(|channel| (channel * much * 255.0) as u8)
            }
            Sees::Eye | Sees::Heat => light,
        }
    }

    /// How a laser looks, and its dot.
    pub fn laser(&self, light: [u8; 3]) -> [u8; 3] {
        if self.marks_lasers() {
            LASER
        } else {
            self.light(light)
        }
    }

    /// Whether lasers are only marked, for screen.frag to make them shine. Beside a single tube the mark itself
    /// would be seen.
    pub fn marks_lasers(&self) -> bool {
        matches!(self.sees, Sees::Night { outlines: true, .. }) && !self.bare
    }

    pub fn is_night(&self) -> bool {
        matches!(self.sees, Sees::Night { .. })
    }
}

/// How much of the picture the day takes for somebody who stands in so much light. It is too much for night
/// vision long before it is as bright as the sun.
fn glare(light: f32) -> f32 {
    let (from, to) = DAY;
    let part = ((light - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part) * DAZED
}

/// How many times brighter night vision makes everything for somebody who stands in so much light,
/// some seconds after it was `before`.
fn gained(before: f32, light: f32, delta: f32) -> f32 {
    let (least, most) = GAIN;
    let wanted = (BRIGHT / light.max(0.001)).clamp(least, most);
    wanted + (before - wanted) * (-delta / SETTLES).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_darker_it_is_the_more_there_is_made_of_it() {
        let after = |light| gained(1.0, light, 60.0);
        assert!(after(0.05) > after(0.1) && after(0.1) > after(0.5));
        assert_eq!((after(0.0), after(5.0)), (GAIN.1, GAIN.0));
        // It takes a moment to get used to a lamp.
        assert!(gained(16.0, 5.0, 0.05) > 10.0);
    }

    #[test]
    fn the_day_blinds_and_the_night_does_not() {
        assert_eq!((glare(0.2), glare(1.5)), (0.0, DAZED));
        assert!(glare(0.5) > 0.1 && glare(0.5) < glare(0.7));
    }

    #[test]
    fn everything_has_the_colour_of_the_phosphor() {
        let night = Vision {
            sees: Sees::Night {
                gain: 4.0,
                phosphor: [0.5, 1.0, 0.0],
                outlines: false,
            },
            ..Vision::default()
        };
        let [r, g, b] = night.light([255, 40, 26]);
        assert!(g > 100 && r.abs_diff(g / 2) <= 1 && b == 0);
        assert_eq!(Vision::default().light([255, 40, 26]), [255, 40, 26]);
    }

    /// Only goggles that leave edges mark it. Through all others it is a light like any other.
    #[test]
    fn a_laser_is_marked_where_only_edges_are_left() {
        let through = |outlines, bare| Vision {
            sees: Sees::Night {
                gain: 4.0,
                phosphor: [1.0, 0.69, 0.48],
                outlines,
            },
            bare,
            ..Vision::default()
        };
        let edges = through(true, false);
        for light in [[70, 255, 80], [255; 3]] {
            assert_eq!(edges.laser(light), LASER);
            // Nothing else may look like the mark, such as a tracer.
            let [r, g, b] = edges.light(light);
            assert!(g <= r.max(b));
            for other in [
                through(false, false),
                through(true, true),
                Vision::default(),
            ] {
                assert_eq!(other.laser(light), other.light(light));
            }
        }
    }
}
