use beam::Manager;

use crate::config::keys;

/// What the player did in a menu since the last frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub choose: bool,
    pub back: bool,
    /// To the tab on this side.
    pub tab_left: bool,
    pub tab_right: bool,
    /// Any key or button at all.
    pub any: bool,
    /// Where the pointer is, in pixels of the small picture.
    pub pointer: (f32, f32),
    pub click: bool,
    /// Whether the button is still down.
    pub holding: bool,
    /// Turn what is held on its side.
    pub turn: bool,
}

impl Input {
    pub fn read(manager: &Manager) -> Self {
        let pressed = |codes: &[i32]| codes.iter().any(|&key| manager.is_key_pressed(key));
        let click = manager.is_mouse_button_pressed(keys::LEFT_BUTTON);
        Self {
            up: pressed(&[keys::UP_ARROW, keys::FORWARD]),
            down: pressed(&[keys::DOWN_ARROW, keys::BACK]),
            left: pressed(&[keys::LEFT_ARROW, keys::LEFT]),
            right: pressed(&[keys::RIGHT_ARROW, keys::RIGHT]),
            choose: pressed(&[keys::ENTER, keys::SPACE]),
            back: pressed(&[keys::ESCAPE]),
            tab_left: pressed(&[keys::TAB_LEFT]),
            tab_right: pressed(&[keys::TAB_RIGHT]),
            any: click || manager.get_key_pressed() != 0,
            pointer: (manager.get_mouse_x() as f32, manager.get_mouse_y() as f32),
            click,
            holding: manager.is_mouse_button_down(keys::LEFT_BUTTON),
            turn: pressed(&[keys::TURN]),
        }
    }
}
