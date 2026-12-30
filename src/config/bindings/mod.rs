//! Which key does what in a raid, as the player wants it. Menus have keys of their own, in
//! [`super::keys`].

mod buttons;

use std::collections::BTreeMap;

use beam::Manager;
use serde::{Deserialize, Serialize};

pub use buttons::{Button, CONTROL};

/// Something that has a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    Sprint,
    Jump,
    Crouch,
    Prone,
    LeanLeft,
    LeanRight,
    Fire,
    Aim,
    Melee,
    Reload,
    Count,
    LookOver,
    Chamber,
    FireMode,
    Sight,
    Canted,
    Magnifier,
    Further,
    Nearer,
    Fold,
    Light,
    Goggles,
    Throw,
    NextGrenade,
    Launcher,
    FirstGun,
    SecondGun,
    Inventory,
    Search,
}

/// What has to be pressed for something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bind {
    pub button: Button,
    /// Only while Control is held.
    pub with_control: bool,
}

impl Bind {
    pub const fn key(code: i32) -> Self {
        Self::of(Button::Key(code))
    }

    pub const fn of(button: Button) -> Self {
        Self {
            button,
            with_control: false,
        }
    }

    const fn with_control(code: i32) -> Self {
        Self {
            button: Button::Key(code),
            with_control: true,
        }
    }

    pub fn name(self) -> String {
        let with = if self.with_control { "Ctrl+" } else { "" };
        format!("{with}{}", self.button.name())
    }

    fn named(name: &str) -> Option<Self> {
        let (with_control, button) = match name.strip_prefix("Ctrl+") {
            Some(button) => (true, button),
            None => (false, name),
        };
        let button = Button::named(button)?;
        (!with_control || !button.is_control()).then_some(Self {
            button,
            with_control,
        })
    }
}

impl Action {
    pub const ALL: [Self; 33] = [
        Self::Forward,
        Self::Back,
        Self::Left,
        Self::Right,
        Self::Sprint,
        Self::Jump,
        Self::Crouch,
        Self::Prone,
        Self::LeanLeft,
        Self::LeanRight,
        Self::Fire,
        Self::Aim,
        Self::Melee,
        Self::Reload,
        Self::Count,
        Self::LookOver,
        Self::Chamber,
        Self::FireMode,
        Self::Sight,
        Self::Canted,
        Self::Magnifier,
        Self::Further,
        Self::Nearer,
        Self::Fold,
        Self::Light,
        Self::Goggles,
        Self::Throw,
        Self::NextGrenade,
        Self::Launcher,
        Self::FirstGun,
        Self::SecondGun,
        Self::Inventory,
        Self::Search,
    ];

    /// In the settings, their file, and hints.
    pub fn label(self) -> &'static str {
        match self {
            Self::Forward => "Forward",
            Self::Back => "Backward",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Sprint => "Sprint",
            Self::Jump => "Jump",
            Self::Crouch => "Crouch",
            Self::Prone => "Lie down",
            Self::LeanLeft => "Lean left",
            Self::LeanRight => "Lean right",
            Self::Fire => "Fire",
            Self::Aim => "Aim",
            Self::Melee => "Melee",
            Self::Reload => "Reload",
            Self::Count => "Count rounds",
            Self::LookOver => "Look over",
            Self::Chamber => "Open chamber",
            Self::FireMode => "Fire mode",
            Self::Sight => "Set sight",
            Self::Canted => "Canted sight",
            Self::Magnifier => "Magnifier",
            Self::Further => "Range up",
            Self::Nearer => "Range down",
            Self::Fold => "Fold stock",
            Self::Light => "Light or laser",
            Self::Goggles => "Goggles",
            Self::Throw => "Throw grenade",
            Self::NextGrenade => "Next grenade",
            Self::Launcher => "Launcher",
            Self::FirstGun => "First gun",
            Self::SecondGun => "Second gun",
            Self::Inventory => "Inventory",
            Self::Search => "Search",
        }
    }

    pub fn usual(self) -> Bind {
        match self {
            Self::Forward => Bind::key(87),           // W
            Self::Back => Bind::key(83),              // S
            Self::Left => Bind::key(65),              // A
            Self::Right => Bind::key(68),             // D
            Self::Sprint => Bind::key(340),           // Shift
            Self::Jump => Bind::key(32),              // Space
            Self::Crouch => Bind::of(CONTROL[0]),     // Control
            Self::Prone => Bind::key(90),             // Z
            Self::LeanLeft => Bind::key(81),          // Q
            Self::LeanRight => Bind::key(69),         // E
            Self::Fire => Bind::of(Button::Mouse(0)), // The left one
            Self::Aim => Bind::of(Button::Mouse(1)),  // The right one
            Self::Melee => Bind::key(86),             // V
            Self::Reload => Bind::key(82),            // R
            Self::Count => Bind::with_control(82),
            Self::LookOver => Bind::key(84), // T
            Self::Chamber => Bind::with_control(84),
            Self::FireMode => Bind::key(66),  // B
            Self::Sight => Bind::key(88),     // X
            Self::Canted => Bind::key(71),    // G
            Self::Magnifier => Bind::key(72), // H
            Self::Further => Bind::key(266),  // Page Up
            Self::Nearer => Bind::key(267),   // Page Down
            Self::Fold => Bind::with_control(70),
            Self::Light => Bind::key(67),       // C
            Self::Goggles => Bind::key(78),     // N
            Self::Throw => Bind::key(51),       // 3
            Self::NextGrenade => Bind::key(52), // 4
            Self::Launcher => Bind::key(53),    // 5
            Self::FirstGun => Bind::key(49),    // 1
            Self::SecondGun => Bind::key(50),   // 2
            Self::Inventory => Bind::key(258),  // Tab
            Self::Search => Bind::key(70),      // F
        }
    }

    /// Whether it lasts as long as its key is held. Those cannot need Control as well, which
    /// is held for other things meanwhile.
    pub fn is_held(self) -> bool {
        matches!(
            self,
            Self::Forward
                | Self::Back
                | Self::Left
                | Self::Right
                | Self::Sprint
                | Self::Jump
                | Self::Crouch
                | Self::Prone
                | Self::LeanLeft
                | Self::LeanRight
                | Self::Fire
                | Self::Aim
        )
    }
}

/// What everything is on. No two things are on the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, String>", into = "BTreeMap<String, String>")]
pub struct Bindings([Option<Bind>; Action::ALL.len()]);

impl Default for Bindings {
    fn default() -> Self {
        Self(Action::ALL.map(|action| Some(action.usual())))
    }
}

/// How the settings file says that something has no key.
const NONE: &str = "none";

/// Where the sight was set before there was melee.
const SIGHT_BEFORE: &str = "V";
/// For what came later than somebody's settings, if its usual key is taken in those: J, K, L,
/// M, Y, U, I, O and P. Nothing is usually on one of them.
const SPARE: [i32; 9] = [74, 75, 76, 77, 89, 85, 73, 79, 80];

impl From<Bindings> for BTreeMap<String, String> {
    fn from(bindings: Bindings) -> Self {
        let named = |action: Action| (action.label().into(), bindings.name(action));
        Action::ALL.map(named).into()
    }
}

impl From<BTreeMap<String, String>> for Bindings {
    /// What cannot be understood, or is not there, gets its usual key, unless something else
    /// has that one now.
    fn from(mut names: BTreeMap<String, String>) -> Self {
        let sight = Action::Sight.label();
        // From before there was melee, whose usual key is the one that the sight had.
        let is_there = !names.is_empty();
        let is_old = is_there && !names.contains_key(Action::Melee.label());
        if is_old && names.get(sight).is_some_and(|name| name == SIGHT_BEFORE) {
            names.remove(sight);
        }
        let mut read = Self([None; Action::ALL.len()]);
        let mut left = Vec::new();
        for action in Action::ALL {
            let name = names.get(action.label()).map(String::as_str);
            let bind = name.and_then(Bind::named);
            let bind = bind.filter(|bind| !(action.is_held() && bind.with_control));
            match bind {
                Some(bind) if read.on(bind).is_none() => read.0[action as usize] = Some(bind),
                None if name == Some(NONE) => {}
                _ => left.push(action),
            }
        }
        for action in left {
            let is_later = match action {
                Action::Melee | Action::Sight => is_old,
                Action::Canted
                | Action::Magnifier
                | Action::Further
                | Action::Nearer
                | Action::Goggles
                | Action::Throw
                | Action::NextGrenade
                | Action::Launcher => is_there && !names.contains_key(action.label()),
                _ => false,
            };
            let spare = SPARE.iter().filter(|_| is_later).map(|key| Bind::key(*key));
            let mut free = [action.usual()].into_iter().chain(spare);
            read.0[action as usize] = free.find(|bind| read.on(*bind).is_none());
        }
        read
    }
}

impl Bindings {
    pub fn get(&self, action: Action) -> Option<Bind> {
        self.0[action as usize]
    }

    pub fn name(&self, action: Action) -> String {
        self.get(action).map_or_else(|| NONE.into(), Bind::name)
    }

    /// What is done with this.
    fn on(&self, bind: Bind) -> Option<Action> {
        Action::ALL
            .into_iter()
            .find(|action| self.get(*action) == Some(bind))
    }

    /// Put something on another key. What was there gets the old one in return, so nothing is
    /// lost by a slip.
    ///
    /// Returns that.
    pub fn set(&mut self, action: Action, mut bind: Bind) -> Option<Action> {
        bind.with_control &= !action.is_held();
        let before = self.get(action);
        let other = self.on(bind).filter(|other| *other != action);
        if let Some(other) = other {
            let fits = before.filter(|bind| !(other.is_held() && bind.with_control));
            self.0[other as usize] = fits;
        }
        self.0[action as usize] = Some(bind);
        other
    }

    /// Replace what stands in square brackets by the key for it, such as `[Search]`.
    pub fn fill(&self, words: &str) -> String {
        let mut filled = words.to_string();
        if !filled.contains('[') {
            return filled;
        }
        for action in Action::ALL {
            let label = format!("[{}]", action.label());
            if filled.contains(&label) {
                filled = filled.replace(&label, &self.name(action));
            }
        }
        filled
    }

    /// Whether the key for something is held, whatever else is.
    pub fn is_down(&self, action: Action, manager: &Manager) -> bool {
        self.get(action)
            .is_some_and(|bind| bind.button.is_down(manager))
    }

    /// Whether something was asked for just now.
    pub fn is_pressed(&self, action: Action, manager: &Manager) -> bool {
        let control = || CONTROL.iter().any(|key| key.is_down(manager));
        self.get(action).is_some_and(|bind| {
            bind.button.is_pressed(manager) && self.means(action, bind, control())
        })
    }

    /// Whether pressing its button means this, with Control held or not. The same button can
    /// do something else together with it; if it does not, Control does not matter, as one may
    /// just be crouching.
    fn means(&self, action: Action, bind: Bind, control: bool) -> bool {
        match (bind.with_control, control) {
            (true, control) => control,
            (false, true) if !action.is_held() => {
                let with_control = true;
                self.on(Bind {
                    with_control,
                    ..bind
                })
                .is_none()
            }
            _ => true,
        }
    }

    /// Whether Control was only pressed for what it does together with another key, although
    /// `action` is on it.
    pub fn is_meant_for_another(&self, action: Action, manager: &Manager) -> bool {
        let on_control = (self.get(action)).is_some_and(|bind| bind.button.is_control());
        on_control
            && self.is_down(action, manager)
            && self
                .0
                .into_iter()
                .flatten()
                .any(|bind| bind.with_control && bind.button.is_pressed(manager))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Bind = Bind::key(82);
    const T: Bind = Bind::key(84);

    #[test]
    fn every_button_has_a_name_of_its_own() {
        let names: Vec<_> = Button::all().map(Button::name).collect();
        for button in Button::all() {
            assert_eq!(Button::named(&button.name()), Some(button));
        }
        assert_eq!(names.len(), 69 + 36);
        assert_eq!(Button::named("Escape"), None);
    }

    #[test]
    fn everything_is_there_once_and_on_a_key_of_its_own() {
        let usual = Bindings::default();
        for (place, action) in Action::ALL.into_iter().enumerate() {
            assert_eq!(action as usize, place);
            assert_eq!(usual.on(action.usual()), Some(action));
            assert!(!(action.is_held() && action.usual().with_control));
        }
    }

    #[test]
    fn a_key_that_is_taken_changes_places() {
        let mut keys = Bindings::default();
        assert_eq!(keys.set(Action::Reload, T), Some(Action::LookOver));
        assert_eq!(keys.name(Action::Reload), "T");
        assert_eq!(keys.name(Action::LookOver), "R");
        assert_eq!(keys.name(Action::Count), "Ctrl+R");
        // On its own already, and on one that is free.
        assert_eq!(keys.set(Action::Reload, T), None);
        assert_eq!(keys.set(Action::Reload, Bind::key(74)), None);
        assert_eq!(keys.name(Action::Reload), "J");
        // Walking cannot need Control, so it is left without a key here.
        let w = Bind::key(87);
        assert_eq!(keys.set(Action::Count, w), Some(Action::Forward));
        assert_eq!(keys.get(Action::Forward), None);
        assert_eq!(keys.name(Action::Forward), "none");
        keys.set(Action::Back, Bind::with_control(71));
        assert_eq!(keys.name(Action::Back), "G");
    }

    #[test]
    fn control_only_matters_where_it_changes_something() {
        let keys = Bindings::default();
        let means = |action: Action, control| keys.means(action, action.usual(), control);
        assert!(means(Action::Reload, false) && !means(Action::Reload, true));
        assert!(means(Action::Count, true) && !means(Action::Count, false));
        // While crouching.
        assert!(means(Action::FireMode, true) && means(Action::Forward, true));
    }

    #[test]
    fn they_survive_being_written_down() {
        let mut keys = Bindings::default();
        keys.set(Action::Aim, Bind::of(Button::Mouse(3)));
        keys.set(Action::Light, Bind::with_control(76));
        keys.set(Action::Count, Bind::key(87));
        let text = serde_json::to_string(&keys).unwrap();
        assert!(text.contains(r#""Light or laser":"Ctrl+L""#), "{text}");
        assert_eq!(serde_json::from_str::<Bindings>(&text).unwrap(), keys);
    }

    #[test]
    fn what_makes_no_sense_in_the_file_gets_its_usual_key() {
        let read = |text: &str| serde_json::from_str::<Bindings>(text).unwrap();
        assert_eq!(read("{}"), Bindings::default());
        let strange = r#"{"Reload": "Banana", "Dance": "X", "Jump": "Ctrl+J", "Aim": "Ctrl+Ctrl"}"#;
        assert_eq!(read(strange), Bindings::default());
        // Two on one key, and one on the usual key of another.
        let keys = read(r#"{"Reload": "G", "Search": "G", "Light or laser": "T"}"#);
        assert_eq!(keys.name(Action::Reload), "G");
        assert_eq!(keys.name(Action::Search), "F");
        assert_eq!(keys.name(Action::Light), "T");
        assert_eq!(keys.name(Action::LookOver), "none");
        assert_eq!(keys.on(R), None);
    }

    #[test]
    fn settings_from_before_there_was_melee_get_its_key_and_lose_none() {
        let mut old: BTreeMap<String, String> = Bindings::default().into();
        old.remove("Melee");
        old.insert("Set sight".into(), "V".into());
        let read = |changes: &[(&str, &str)]| {
            let mut names = old.clone();
            let changes = changes.iter();
            names.extend(changes.map(|(what, key)| (what.to_string(), key.to_string())));
            let keys = Bindings::from(names.clone());
            // Whatever else was chosen stays, and nothing is left without a key.
            for action in Action::ALL {
                let before = names.get(action.label());
                let moves = matches!(action, Action::Melee | Action::Sight);
                assert!(moves || before == Some(&keys.name(action)), "{action:?}");
                assert_ne!(keys.name(action), "none", "{action:?}");
            }
            // Written down, it is not from before any more.
            let again: BTreeMap<_, _> = keys.into();
            assert_eq!(Bindings::from(again), keys);
            [Action::Melee, Action::Sight].map(|action| keys.name(action))
        };
        assert_eq!(read(&[]), ["V", "X"]);
        assert_eq!(read(&[("Light or laser", "X")]), ["V", "J"]);
        assert_eq!(read(&[("Reload", "X"), ("Jump", "J")]), ["V", "K"]);
        // The sight, and what is on V, as somebody wanted them.
        assert_eq!(read(&[("Set sight", "Y")]), ["V", "Y"]);
        assert_eq!(read(&[("Set sight", "Y"), ("Reload", "V")]), ["J", "Y"]);
        // Whoever has melee and still wants the sight on V has it there.
        let mut own = old.clone();
        own.insert("Melee".into(), "J".into());
        assert_eq!(Bindings::from(own).name(Action::Sight), "V");
    }

    #[test]
    fn settings_from_before_scopes_had_ranges_get_keys_for_them() {
        let mut old: BTreeMap<String, String> = Bindings::default().into();
        old.retain(|what, _| !what.starts_with("Range"));
        let keys = |old: &BTreeMap<_, _>| {
            let keys = Bindings::from(old.clone());
            [Action::Reload, Action::Further, Action::Nearer].map(|action| keys.name(action))
        };
        assert_eq!(keys(&old), ["R", "Page Up", "Page Down"]);
        old.insert("Reload".into(), "Page Up".into());
        assert_eq!(keys(&old), ["Page Up", "J", "Page Down"]);
    }

    #[test]
    fn settings_from_before_second_sights_and_magnifiers_get_keys_for_them() {
        for (what, action, usual) in [
            ("Canted sight", Action::Canted, "G"),
            ("Magnifier", Action::Magnifier, "H"),
        ] {
            let mut old: BTreeMap<String, String> = Bindings::default().into();
            old.remove(what);
            let key = |old: &BTreeMap<_, _>| Bindings::from(old.clone()).name(action);
            assert_eq!(key(&old), usual);
            old.insert("Set sight".into(), usual.into());
            assert_eq!(key(&old), "J");
            assert_eq!(Bindings::from(old).name(Action::Sight), usual);
        }
    }

    #[test]
    fn hints_name_the_key_that_is_set() {
        let mut keys = Bindings::default();
        let hint = "[Search]  Search, [Count rounds] [what]";
        assert_eq!(keys.fill(hint), "F  Search, Ctrl+R [what]");
        keys.set(Action::Search, Bind::key(71));
        assert_eq!(keys.fill(hint), "G  Search, Ctrl+R [what]");
    }
}
