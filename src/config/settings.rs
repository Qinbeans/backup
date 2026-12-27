use serde::{Deserialize, Serialize};

use super::constants::{FOG_COLOR, FOG_RANGE};
use crate::render::shaders::Look;

/// What the player can change.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Degrees turned for each pixel the mouse moves.
    pub sensitivity: f32,
    /// From the bottom of the picture to its top, in degrees.
    pub field_of_view: f32,
    /// Whether the window covers the screen.
    pub borderless: bool,
    /// The grid vertices jump on, in pixels of the small picture. 0 is off.
    pub wobble: f32,
    /// How much textures swim, from 0 to 1.
    pub swim: f32,
    /// How much the gun swings with each step, from 0 to 1.
    pub bob: f32,
    /// Aim until the button is pressed again, and not only while it is held.
    pub aim_stays: bool,
    /// Tilt the view when leaning. It makes some people ill.
    pub lean_tilts: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sensitivity: 0.08,
            field_of_view: 60.0,
            borderless: true,
            wobble: 1.0,
            swim: 1.0,
            bob: 1.0,
            aim_stays: false,
            lean_tilts: true,
        }
    }
}

impl Settings {
    /// With everything brought into the range it can have.
    pub fn sound(self) -> Self {
        Self {
            sensitivity: self.sensitivity.clamp(0.01, 1.0),
            field_of_view: self.field_of_view.clamp(50.0, 90.0),
            borderless: self.borderless,
            wobble: self.wobble.clamp(0.0, 6.0),
            swim: self.swim.clamp(0.0, 1.0),
            bob: self.bob.clamp(0.0, 1.0),
            aim_stays: self.aim_stays,
            lean_tilts: self.lean_tilts,
        }
    }

    pub fn look(&self) -> Look {
        Look {
            wobble: self.wobble,
            swim: self.swim,
            fog_color: FOG_COLOR,
            fog_range: FOG_RANGE,
        }
    }
}
