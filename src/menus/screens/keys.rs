use super::{Act, Page, Row, Screen};
use crate::config::bindings::{Action, Bindings};

/// The keys that are on one page together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Moving,
    Guns,
    Explosives,
    Other,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Self::Moving => "Moving",
            Self::Guns => "Guns",
            Self::Explosives => "Explosives",
            Self::Other => "Other",
        }
    }

    fn actions(self) -> &'static [Action] {
        match self {
            Self::Moving => &[
                Action::Forward,
                Action::Back,
                Action::Left,
                Action::Right,
                Action::Sprint,
                Action::Jump,
                Action::Crouch,
                Action::Prone,
                Action::LeanLeft,
                Action::LeanRight,
            ],
            Self::Guns => &[
                Action::Fire,
                Action::Aim,
                Action::Reload,
                Action::Count,
                Action::LookOver,
                Action::Chamber,
                Action::FireMode,
                Action::Sight,
                Action::Fold,
                Action::Light,
            ],
            Self::Explosives => &[Action::Throw, Action::NextGrenade, Action::Launcher],
            // On the page of the guns there is no room for more.
            Self::Other => &[
                Action::Melee,
                Action::Goggles,
                Action::Canted,
                Action::Magnifier,
                Action::Further,
                Action::Nearer,
                Action::FirstGun,
                Action::SecondGun,
                Action::Inventory,
                Action::Search,
            ],
        }
    }
}

pub fn page() -> Page {
    let group = |group: Group| Row::Choice(group.name(), Act::Open(Screen::Binds(group)));
    Page {
        title: "Keys",
        lines: vec![String::new()],
        rows: vec![
            group(Group::Moving),
            group(Group::Guns),
            group(Group::Explosives),
            group(Group::Other),
            Row::Choice("Usual keys", Act::UsualKeys),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}

pub fn binds(group: Group) -> Page {
    let rows = group.actions().iter().map(|action| Row::Bind(*action));
    Page {
        title: group.name(),
        lines: vec![String::new()],
        rows: rows.chain([Row::Choice("Back", Act::Back)]).collect(),
        // The fullest page there is.
        body: (24.0, 48.0),
        ..Page::default()
    }
}

/// What the line above the keys says: `waiting` for a new key for something, or that `moved`
/// has another one now because of the last change.
pub fn line(
    screen: Screen,
    waiting: Option<Action>,
    moved: Option<Action>,
    keys: &Bindings,
) -> Option<String> {
    let is_own = |action: &Action| keys.get(*action) != Some(action.usual());
    Some(match (screen, waiting, moved) {
        (Screen::Keys, ..) => match Action::ALL.iter().filter(|action| is_own(action)).count() {
            0 => "Everything is on its usual key.".into(),
            1 => "One is on a key of your own.".into(),
            count => format!("{count} are on keys of your own."),
        },
        (Screen::Binds(_), Some(action), _) => {
            format!("{}: press a key or button. Esc: keep it.", action.label())
        }
        (Screen::Binds(_), None, Some(action)) => match keys.get(action) {
            Some(bind) => format!("{} is on {} now.", action.label(), bind.name()),
            None => format!("{} has no key now.", action.label()),
        },
        (Screen::Binds(_), None, None) => "Choose one to change it. Delete: its usual key.".into(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::constants::PICTURE_HEIGHT;
    use crate::menus::pages::Pages;

    const GROUPS: [Group; 4] = [Group::Moving, Group::Guns, Group::Explosives, Group::Other];

    #[test]
    fn every_action_is_on_one_page_and_each_page_fits() {
        let mut shown: Vec<_> = GROUPS.iter().flat_map(|group| group.actions()).collect();
        shown.sort_by_key(|action| **action as usize);
        assert!(shown.into_iter().eq(&Action::ALL));
        for group in GROUPS {
            let pages = Pages::new(&[Screen::Binds(group)]);
            let last = pages.page().rows.len() - 1;
            assert!(pages.row_top(last) + 14.0 < PICTURE_HEIGHT as f32);
        }
    }

    #[test]
    fn what_is_said_fits_on_the_narrowest_screen() {
        let mut keys = Bindings::default();
        let fits = |line: Option<String>| {
            let line = line.unwrap();
            assert!(line.len() as f32 * 5.6 < 320.0 - 24.0, "{line}");
        };
        let screen = Screen::Binds(Group::Guns);
        fits(line(Screen::Keys, None, None, &keys));
        fits(line(screen, None, None, &keys));
        for action in Action::ALL {
            // In place of the space between two columns.
            assert!(action.label().len() as f32 * 5.6 < 90.0);
            fits(line(screen, Some(action), None, &keys));
            fits(line(screen, None, Some(action), &keys));
            keys.set(action, crate::config::bindings::Bind::key(334));
            fits(line(screen, None, Some(action), &keys));
        }
        assert_eq!(line(Screen::Sound, None, None, &keys), None);
    }
}
