//! What the player sees with: their eyes, night vision goggles, or a scope that shows how warm
//! things are.

mod goggles;
mod heat;
mod shader;
mod veil;

use crate::content::pack::Air;

use super::shaders::Look;

pub use goggles::{BOXES, Goggles, RADIUS, show};
pub use heat::warmth;
pub use shader::{SkyShader, Told, whole};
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
const GAIN: (f32, f32) = (1.5, 16.0);
const SETTLES: f32 = 0.35;
/// How warm the air looks through a thermal scope, as in vision.glsl.
const AIR: f32 = 0.09;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Sees {
    #[default]
    Eye,
    /// `gain` is how many times brighter everything is, and the brightest channel of `phosphor` is 1.
    Night {
        gain: f32,
        phosphor: [f32; 3],
    },
    Heat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vision {
    pub sees: Sees,
    /// How much of the picture a light in the eyes takes, from 0 to 1.
    pub veil: f32,
    /// How far it is out of focus, from 0 to 1.
    pub blur: f32,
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
            Sees::Night { gain, phosphor } => {
                let [r, g, b] = light.map(|channel| f32::from(channel) / 255.0);
                // As in vision.glsl.
                let grey = 0.3 * r + 0.59 * g + 0.11 * b;
                let much = 1.0 - (-1.3 * grey * gain).exp();
                phosphor.map(|channel| (channel * much * 255.0) as u8)
            }
            Sees::Eye | Sees::Heat => light,
        }
    }

    pub fn is_night(&self) -> bool {
        matches!(self.sees, Sees::Night { .. })
    }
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
        assert!(after(0.05) > after(0.2) && after(0.2) > after(0.5));
        assert_eq!((after(0.0), after(5.0)), (GAIN.1, GAIN.0));
        // It takes a moment to get used to a lamp.
        assert!(gained(16.0, 5.0, 0.05) > 10.0);
    }

    #[test]
    fn everything_has_the_colour_of_the_phosphor() {
        let night = Vision {
            sees: Sees::Night {
                gain: 4.0,
                phosphor: [0.5, 1.0, 0.0],
            },
            ..Vision::default()
        };
        let [r, g, b] = night.light([255, 40, 26]);
        assert!(g > 100 && r.abs_diff(g / 2) <= 1 && b == 0);
        assert_eq!(Vision::default().light([255, 40, 26]), [255, 40, 26]);
    }
}
