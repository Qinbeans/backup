use beam::Manager;

use crate::config::keys;

/// What the player did in a menu since the last frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// As far up or down as there is on the screen.
    pub page_up: bool,
    pub page_down: bool,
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
    /// Ask what can be done with what is under the pointer.
    pub context: bool,
    /// Tell more about the chosen row.
    pub details: bool,
    /// How wide the picture is.
    pub width: f32,
    /// Whether the button is still down.
    pub holding: bool,
    /// Whether a button that moves things aside is down.
    pub shoving: bool,
    /// How many notches the wheel was turned, away from the player.
    pub wheel: f32,
    /// Turn what is held on its side.
    pub turn: bool,
    /// What is clicked goes to the other side at once.
    pub quick: bool,
    /// Open what one has, or close it.
    pub inventory: bool,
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
            page_up: pressed(&[keys::PAGE_UP]),
            page_down: pressed(&[keys::PAGE_DOWN]),
            choose: pressed(&[keys::ENTER, keys::SPACE]),
            back: pressed(&[keys::ESCAPE]),
            tab_left: pressed(&[keys::TAB_LEFT]),
            tab_right: pressed(&[keys::TAB_RIGHT]),
            any: click || manager.get_key_pressed() != 0,
            pointer: (manager.get_mouse_x() as f32, manager.get_mouse_y() as f32),
            click,
            context: manager.is_mouse_button_pressed(keys::RIGHT_BUTTON),
            details: pressed(&[keys::DETAILS]),
            width: manager.get_screen_width() as f32,
            holding: manager.is_mouse_button_down(keys::LEFT_BUTTON),
            shoving: (keys::SHOVING.iter()).any(|&button| manager.is_mouse_button_down(button)),
            wheel: manager.get_mouse_wheel(),
            turn: pressed(&[keys::TURN]),
            quick: keys::QUICK.iter().any(|&key| manager.is_key_down(key)),
            inventory: pressed(&[keys::INVENTORY]),
        }
    }
}
