//! Keys and mouse buttons, and what they are called.

use beam::Manager;

/// Something that can be pressed, in raylib's codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Key(i32),
    Mouse(i32),
}

/// Together with another key, either of them does something else.
pub const CONTROL: [Button; 2] = [Button::Key(341), Button::Key(345)];

/// All that something can be put on. Escape is not among them: it always leads out.
const NAMES: [(Button, &str); 69] = [
    (Button::Mouse(0), "Left mouse"),
    (Button::Mouse(1), "Right mouse"),
    (Button::Mouse(2), "Middle mouse"),
    (Button::Mouse(3), "Side mouse"),
    (Button::Mouse(4), "Extra mouse"),
    (Button::Mouse(5), "Forward mouse"),
    (Button::Mouse(6), "Back mouse"),
    (Button::Key(32), "Space"),
    (Button::Key(257), "Enter"),
    (Button::Key(258), "Tab"),
    (Button::Key(259), "Backspace"),
    (Button::Key(260), "Insert"),
    (Button::Key(261), "Delete"),
    (Button::Key(262), "Right arrow"),
    (Button::Key(263), "Left arrow"),
    (Button::Key(264), "Down arrow"),
    (Button::Key(265), "Up arrow"),
    (Button::Key(266), "Page Up"),
    (Button::Key(267), "Page Down"),
    (Button::Key(268), "Home"),
    (Button::Key(269), "End"),
    (Button::Key(280), "Caps Lock"),
    (Button::Key(340), "Shift"),
    (CONTROL[0], "Ctrl"),
    (Button::Key(342), "Alt"),
    (Button::Key(344), "Right Shift"),
    (CONTROL[1], "Right Ctrl"),
    (Button::Key(346), "Right Alt"),
    (Button::Key(39), "'"),
    (Button::Key(44), ","),
    (Button::Key(45), "-"),
    (Button::Key(46), "."),
    (Button::Key(47), "/"),
    (Button::Key(59), ";"),
    (Button::Key(61), "="),
    (Button::Key(91), "["),
    (Button::Key(92), "\\"),
    (Button::Key(93), "]"),
    (Button::Key(96), "`"),
    (Button::Key(290), "F1"),
    (Button::Key(291), "F2"),
    (Button::Key(292), "F3"),
    (Button::Key(293), "F4"),
    (Button::Key(294), "F5"),
    (Button::Key(295), "F6"),
    (Button::Key(296), "F7"),
    (Button::Key(297), "F8"),
    (Button::Key(298), "F9"),
    (Button::Key(299), "F10"),
    (Button::Key(300), "F11"),
    (Button::Key(301), "F12"),
    (Button::Key(320), "Pad 0"),
    (Button::Key(321), "Pad 1"),
    (Button::Key(322), "Pad 2"),
    (Button::Key(323), "Pad 3"),
    (Button::Key(324), "Pad 4"),
    (Button::Key(325), "Pad 5"),
    (Button::Key(326), "Pad 6"),
    (Button::Key(327), "Pad 7"),
    (Button::Key(328), "Pad 8"),
    (Button::Key(329), "Pad 9"),
    (Button::Key(330), "Pad ."),
    (Button::Key(331), "Pad /"),
    (Button::Key(332), "Pad *"),
    (Button::Key(333), "Pad -"),
    (Button::Key(334), "Pad +"),
    (Button::Key(335), "Pad Enter"),
    (Button::Key(336), "Pad ="),
    (Button::Key(348), "Menu"),
];

/// These are called what their code stands for: 0 to 9 and A to Z.
fn letters() -> impl Iterator<Item = u8> {
    (b'0'..=b'9').chain(b'A'..=b'Z')
}

impl Button {
    pub fn all() -> impl Iterator<Item = Self> {
        let named = NAMES.into_iter().map(|(button, _)| button);
        named.chain(letters().map(|letter| Self::Key(letter.into())))
    }

    pub fn name(self) -> String {
        let named = NAMES.into_iter().find(|(button, _)| *button == self);
        match (named, self) {
            (Some((_, name)), _) => name.into(),
            (None, Self::Key(code)) => letters()
                .find(|letter| i32::from(*letter) == code)
                .map_or_else(|| format!("Key {code}"), |letter| char::from(letter).into()),
            (None, Self::Mouse(code)) => format!("Mouse {code}"),
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::all().find(|button| button.name().eq_ignore_ascii_case(name))
    }

    pub fn is_control(self) -> bool {
        CONTROL.contains(&self)
    }

    pub fn is_down(self, manager: &Manager) -> bool {
        match self {
            Self::Key(code) => manager.is_key_down(code),
            Self::Mouse(code) => manager.is_mouse_button_down(code),
        }
    }

    pub fn is_pressed(self, manager: &Manager) -> bool {
        match self {
            Self::Key(code) => manager.is_key_pressed(code),
            Self::Mouse(code) => manager.is_mouse_button_pressed(code),
        }
    }
}
