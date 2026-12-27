use super::constants::{FOG_COLOR, FOG_RANGE};
use crate::render::shaders::Look;

/// What the player can change. Only from the command line, until there is a menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Degrees turned for each pixel the mouse moves.
    pub sensitivity: f32,
    /// From the bottom of the picture to its top, in degrees.
    pub field_of_view: f32,
    pub borderless: bool,
    pub look: Look,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sensitivity: 0.08,
            field_of_view: 60.0,
            borderless: true,
            look: Look {
                wobble: 1.0,
                swim: 1.0,
                fog_color: FOG_COLOR,
                fog_range: FOG_RANGE,
            },
        }
    }
}
