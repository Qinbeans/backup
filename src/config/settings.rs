use serde::{Deserialize, Serialize};

use crate::config::bindings::Bindings;
use crate::content::maps;
use crate::content::pack::Air;
use crate::raid::compass;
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
    /// Which screen it is on, counted from 1. 0 is the one with the mouse, and on Windows the
    /// primary one.
    pub screen: u8,
    /// Whether a corner tells how many pictures there are in a second.
    pub show_fps: bool,
    /// Whether the top of the picture tells which way one looks in a raid.
    pub show_compass: bool,
    /// How solid the dark panel behind that is, from 0 to 1.
    pub compass_panel: f32,
    /// The most pictures in a second. 0 is no limit.
    pub frame_limit: u32,
    /// The grid vertices jump on, in pixels of the small picture. 0 is off.
    pub wobble: f32,
    /// How much textures swim, from 0 to 1.
    pub swim: f32,
    /// How much the gun swings with each step, from 0 to 1.
    pub bob: f32,
    /// How much one is dazed when something goes off nearby, from 0 to 1: the view shakes, the air bends, and
    /// the world is seen twice.
    pub shake: f32,
    /// Aim until the button is pressed again, and not only while it is held.
    pub aim_stays: bool,
    /// Tilt the view when leaning. It makes some people ill.
    pub lean_tilts: bool,
    /// How loud everything is, and music and sound effects within that, from 0 to 1.
    pub master: f32,
    pub music: f32,
    pub sfx: f32,
    /// What each key does in a raid.
    pub keys: Bindings,
    /// Where the player went last.
    pub map: maps::Id,
    /// How often it was said how a sight is set.
    pub sight_hints: u8,
    /// The same for how a scope is set for a distance.
    pub range_hints: u8,
    /// And how a gun is aimed with its second sight.
    pub canted_hints: u8,
    /// And how its magnifier is swung aside.
    pub magnifier_hints: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sensitivity: 0.08,
            field_of_view: 60.0,
            borderless: true,
            screen: 0,
            show_fps: false,
            show_compass: true,
            compass_panel: compass::PANEL,
            frame_limit: 240,
            wobble: 1.0,
            swim: 1.0,
            bob: 1.0,
            shake: 1.0,
            aim_stays: false,
            lean_tilts: true,
            master: 0.8,
            music: 0.7,
            sfx: 1.0,
            keys: Bindings::default(),
            map: maps::Id::FIRST,
            sight_hints: 0,
            range_hints: 0,
            canted_hints: 0,
            magnifier_hints: 0,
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
            screen: self.screen,
            show_fps: self.show_fps,
            show_compass: self.show_compass,
            compass_panel: self.compass_panel.clamp(0.0, 1.0),
            frame_limit: match self.frame_limit {
                0 => 0,
                limit => limit.clamp(30, 1000),
            },
            wobble: self.wobble.clamp(0.0, 6.0),
            swim: self.swim.clamp(0.0, 1.0),
            bob: self.bob.clamp(0.0, 1.0),
            shake: self.shake.clamp(0.0, 1.0),
            aim_stays: self.aim_stays,
            lean_tilts: self.lean_tilts,
            master: self.master.clamp(0.0, 1.0),
            music: self.music.clamp(0.0, 1.0),
            sfx: self.sfx.clamp(0.0, 1.0),
            keys: self.keys,
            map: self.map,
            sight_hints: self.sight_hints,
            range_hints: self.range_hints,
            canted_hints: self.canted_hints,
            magnifier_hints: self.magnifier_hints,
        }
    }

    /// How loud music is played, and sound effects. Ears hear half of this as much more than
    /// half as loud, so it falls faster than the sliders do.
    pub fn volumes(&self) -> (f32, f32) {
        let heard = |share: f32| (self.master * share).powi(2);
        (heard(self.music), heard(self.sfx))
    }

    /// How everything is drawn, in this air.
    pub fn look(&self, air: &Air) -> Look {
        let fog = air.fog;
        let shines = air.shines;
        Look {
            wobble: self.wobble,
            swim: self.swim,
            fog_color: fog.color,
            fog_range: [fog.from, fog.to],
            light: air.light,
            inside: air.inside.map_or([0.0; 3], |inside| inside.light),
            shines: shines.map_or([0.0; 3], |shines| shines.color),
            way: shines.map_or(0.0, |shines| shines.way),
            mist: air
                .mist
                .map_or([0.0; 3], |mist| [mist.up_to, mist.fades, mist.hides]),
        }
    }
}
