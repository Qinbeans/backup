use beam::Manager;

use crate::config::bindings::{Action, Bindings, Button, CONTROL};
use crate::config::keys;

/// What the player did in a menu since the last frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    /// Whether those keys are still down.
    pub up_held: bool,
    pub down_held: bool,
    pub left: bool,
    pub right: bool,
    /// As far up or down as there is on the screen.
    pub page_up: bool,
    pub page_down: bool,
    /// To the first or the last of a long list.
    pub home: bool,
    pub end: bool,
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
    /// From what is bought to what is sold, or back.
    pub across: bool,
    /// The one before it, which only a click asks for.
    pub before: bool,
    /// Only what goes on the player's own gun, or everything.
    pub own: bool,
    /// So many steps more is asked for what one sells, or less, which only a click does.
    pub dearer: i8,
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
    /// Search what is near, or stop doing so.
    pub search: bool,
    /// Whatever was pressed that something can be put on.
    pub pressed: Option<Button>,
    /// Whether Control is held.
    pub control: bool,
    /// Put something back on its usual key.
    pub usual: bool,
}

impl Input {
    /// Whether a key goes along the rows.
    pub fn walks(&self) -> bool {
        let (steps, pages) = (self.up || self.down, self.page_up || self.page_down);
        steps || pages || self.home || self.end
    }

    pub fn read(manager: &Manager, bindings: &Bindings) -> Self {
        // Buttons of the mouse are needed for other things here.
        let asked = |action| {
            let bind = bindings.get(action);
            bind.is_some_and(|bind| matches!(bind.button, Button::Key(_)))
                && bindings.is_pressed(action, manager)
        };
        let inventory = asked(Action::Inventory);
        let new = || Button::all().filter(|button| button.is_pressed(manager));
        let pressed = |codes: &[i32]| codes.iter().any(|&key| manager.is_key_pressed(key));
        let held = |codes: &[i32]| codes.iter().any(|&key| manager.is_key_down(key));
        let click = manager.is_mouse_button_pressed(keys::LEFT_BUTTON);
        Self {
            up: pressed(&keys::UP),
            down: pressed(&keys::DOWN),
            up_held: held(&keys::UP),
            down_held: held(&keys::DOWN),
            left: pressed(&keys::LEFT),
            right: pressed(&keys::RIGHT),
            page_up: pressed(&[keys::PAGE_UP]),
            page_down: pressed(&[keys::PAGE_DOWN]),
            home: pressed(&[keys::HOME]),
            end: pressed(&[keys::END]),
            choose: pressed(&keys::CHOOSE),
            back: pressed(&[keys::ESCAPE]),
            tab_left: pressed(&[keys::TAB_LEFT]),
            tab_right: pressed(&[keys::TAB_RIGHT]),
            any: click || manager.get_key_pressed() != 0,
            pointer: (manager.get_mouse_x() as f32, manager.get_mouse_y() as f32),
            click,
            context: manager.is_mouse_button_pressed(keys::RIGHT_BUTTON),
            details: pressed(&[keys::DETAILS]),
            across: pressed(&[keys::ACROSS]),
            before: false,
            dearer: 0,
            own: pressed(&[keys::OWN]),
            width: manager.get_screen_width() as f32,
            holding: manager.is_mouse_button_down(keys::LEFT_BUTTON),
            shoving: (keys::SHOVING.iter()).any(|&button| manager.is_mouse_button_down(button)),
            wheel: manager.get_mouse_wheel(),
            turn: pressed(&[keys::TURN]) && !inventory,
            quick: held(&keys::QUICK),
            inventory,
            search: asked(Action::Search),
            pressed: new().find(|button| !button.is_control()).or(new().next()),
            control: CONTROL.iter().any(|key| key.is_down(manager)),
            usual: pressed(&keys::USUAL),
        }
    }
}

/// What was typed since the last frame, for where letters are written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    pub letters: Vec<char>,
    pub erase: bool,
    pub enter: bool,
    /// The arrows alone: W and S are letters.
    pub up: bool,
    pub down: bool,
}

impl Typed {
    pub fn read(manager: &Manager) -> Self {
        Self {
            letters: std::iter::from_fn(|| manager.get_char_pressed()).collect(),
            erase: manager.is_key_pressed(keys::ERASE),
            enter: manager.is_key_pressed(keys::ENTER),
            up: manager.is_key_pressed(keys::ARROW_UP),
            down: manager.is_key_pressed(keys::ARROW_DOWN),
        }
    }
}
