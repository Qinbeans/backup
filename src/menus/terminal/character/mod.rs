//! The tab about the player. On the left are its pages, in the middle is what the open one is
//! about, and on the right the player sees themselves as others do.

mod looks;
mod mirror;
mod panel;
mod records;
mod stats;

use backup_sim::character::Character;

use super::layout::{self, Area, BUTTON, FIGURE, HEADER_END, HEADER_LEFT as LEFT};
use super::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen, SHADE};
use super::view::Seen;
use crate::content::looks::Kind;
use crate::menus::input::Input;
use crate::menus::letters::width;
use crate::menus::screens::Section;
pub use mirror::Mirror;
pub use panel::Panel;

/// The level, and how far it is to the next one.
const LEVEL: f32 = 38.0;
const BAR: Area = Area {
    x: 72.0,
    y: 41.0,
    wide: 60.0,
    high: 4.0,
};
const TOWARDS: f32 = 138.0;

/// What the button below the figure says, and whether that can be done.
fn button(seen: Seen) -> Option<&'static str> {
    match seen.pages.screen().section()? {
        Section::Stats if seen.points.can() => Some(match seen.points.said() {
            Some(_) => "AGAIN",
            None => "SPEND 1",
        }),
        Section::Looks(kind) if seen.looks.number(kind) != seen.pages.selected() => Some("WEAR"),
        _ => None,
    }
}

/// Whether Enter does something here.
pub fn can(seen: Seen) -> bool {
    button(seen).is_some()
}

/// A click on the button is as good as the key for it.
pub fn click(seen: Seen, at: (f32, f32), input: &mut Input) {
    if input.click && can(seen) && BUTTON.holds(at) {
        (input.click, input.choose) = (false, true);
    }
}

/// Where the glass leaves room for the figure.
pub fn figure(seen: Seen) -> Option<Area> {
    let is_open = seen.pages.screen().section().is_some();
    (is_open && !seen.mirror.is_close()).then_some(FIGURE)
}

pub fn show(pen: &mut Pen, section: Section, seen: Seen, character: &Character) {
    level(pen, character);
    for (at, other) in Section::ALL.into_iter().enumerate() {
        let is_look = matches!(other, Section::Looks(_));
        let area = layout::section(at, is_look);
        if other == section {
            let (y, high) = (area.y - 1.0, area.high + 1.0);
            pen.fill(Area { y, high, ..area }, GREEN);
            pen.write(other.name(), area.x + 2.0, area.y, DARK);
        } else {
            pen.type_out(other.name(), area.x + 2.0, area.y, FAINT);
        }
        if other == Section::Looks(Kind::ALL[0]) {
            let (y, high) = (area.y - 5.0, 1.0);
            pen.fill(Area { y, high, ..area }, DIM);
        }
    }
    match section {
        Section::Stats => stats::show(pen, seen.pages, character, seen.points),
        Section::Records => records::show(pen, &character.record),
        Section::Looks(kind) => looks::show(pen, seen.pages, kind, &seen.looks),
    }
    if let Some(words) = button(seen) {
        pen.button(words, BUTTON, true);
    } else if seen.mirror.is_bare() {
        pen.write("Gear off", BUTTON.x, BUTTON.y + 2.0, FAINT);
    }
}

fn level(pen: &mut Pen, character: &Character) {
    pen.write(&format!("LEVEL {}", character.level()), LEFT, LEVEL, GREEN);
    let (share, towards) = match character.towards_next() {
        Some((done, all)) => (done as f32 / all.max(1) as f32, format!("{done}/{all} XP")),
        None => (1.0, "THE LAST".into()),
    };
    pen.fill(BAR, SHADE);
    let wide = (BAR.wide * share).round();
    pen.fill(Area { wide, ..BAR }, GREEN);
    pen.write(&towards, TOWARDS, LEVEL, FAINT);
    let room = HEADER_END - TOWARDS - width(&towards) - 6.0;
    let color = if character.points() > 0 { AMBER } else { DIM };
    pen.write_to(
        &to_spend(character.points(), room),
        HEADER_END,
        LEVEL,
        color,
    );
}

/// How many points there are, in fewer words if there is less room.
fn to_spend(points: u32, room: f32) -> String {
    let words = match points {
        0 => "NO POINTS LEFT".into(),
        1 => "1 POINT TO SPEND".into(),
        points => format!("{points} POINTS TO SPEND"),
    };
    match width(&words) <= room {
        true => words,
        false => words.replace(" TO SPEND", "").replace(" LEFT", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::looks::Looks;
    use crate::menus::pages::{Outcome, Pages};
    use crate::menus::screens::{Screen, Tab};
    use crate::menus::shop::Counter;
    use crate::menus::terminal::{Closely, Points, Session};
    use backup_sim::character::Stat;

    #[test]
    fn the_points_are_beside_the_experience() {
        assert_eq!(to_spend(1, 200.0), "1 POINT TO SPEND");
        let room = HEADER_END - TOWARDS - width("3400/3500 XP") - 6.0;
        for points in [0, 1, 2, 35] {
            let words = to_spend(points, room);
            assert!(width(&words) <= room, "{words}");
        }
    }

    #[test]
    fn names_have_room_on_the_left() {
        for section in Section::ALL {
            assert!(width(section.name()) <= layout::section(0, false).wide - 3.0);
        }
    }

    /// Press the button, or do not if there is none.
    fn press(pages: &Pages, points: &Points, looks: Looks) -> bool {
        let seen = Seen {
            pages,
            session: &Session::default(),
            counter: &Counter::default(),
            closely: &Closely::default(),
            points,
            mirror: &Mirror::default(),
            looks,
        };
        let mut input = Input {
            click: true,
            ..Input::default()
        };
        click(seen, (BUTTON.x + 3.0, BUTTON.y + 3.0), &mut input);
        assert_ne!(input.click, input.choose);
        input.choose
    }

    #[test]
    fn the_button_is_there_while_a_point_can_be_spent() {
        let pages = Pages::new(&[Screen::Terminal(Tab::Character)]);
        let mut points = Points::default();
        let mut character = Character::default();
        for can in [false, true] {
            points.at(Some(Stat::Strength), &character);
            assert_eq!(press(&pages, &points, Looks::default()), can);
            character.earn(100);
        }
    }

    #[test]
    fn a_shirt_is_only_worn_when_it_is_chosen_again() {
        let mut pages = Pages::new(&[Screen::Looks(Kind::Shirt)]);
        let points = Points::default();
        let worn = Looks::default();
        assert!(!press(&pages, &points, worn), "it is worn already");
        let row = |pages: &Pages, row| (pages.row_left(row) + 40.0, pages.row_top(row) + 5.0);
        let click = |pages: &mut Pages, pointer| {
            pages.update(&Input {
                pointer,
                click: true,
                ..Input::default()
            })
        };
        let (second, third) = (row(&pages, 1), row(&pages, 2));
        assert_eq!(click(&mut pages, second), None, "it is only seen");
        assert_eq!(pages.selected(), 1);
        assert_eq!(click(&mut pages, third), None);
        assert_eq!(
            click(&mut pages, third),
            Some(Outcome::Wear(Kind::Shirt, 2))
        );
        assert!(press(&pages, &points, worn));
        let choose = Input {
            choose: true,
            pointer: third,
            ..Input::default()
        };
        assert_eq!(pages.update(&choose), Some(Outcome::Wear(Kind::Shirt, 2)));
        assert!(!press(&pages, &points, worn.with(Kind::Shirt, 2)));
    }

    #[test]
    fn keys_and_clicks_go_from_page_to_page() {
        let mut pages = Pages::new(&[Screen::Main, Screen::Terminal(Tab::Character)]);
        let key = |right| Input {
            right,
            left: !right,
            ..Input::default()
        };
        for section in &Section::ALL[1..] {
            let opened = Some(Outcome::Opened(section.screen()));
            assert_eq!(pages.update(&key(true)), opened);
        }
        assert_eq!(pages.update(&key(true)), None, "that is the last one");
        assert_eq!(pages.screen(), Screen::Looks(Kind::Pants));
        let hair = layout::section(3, true);
        let click = Input {
            pointer: (hair.x + 5.0, hair.y + 5.0),
            click: true,
            ..Input::default()
        };
        let hair = Some(Outcome::Opened(Screen::Looks(Kind::Hair)));
        assert_eq!(pages.update(&click), hair);
        // All of them are one tab, which is left with Q, and with Escape from anywhere.
        let mut other = Pages::new(&[Screen::Main, Screen::Looks(Kind::Hair)]);
        let q = Input {
            tab_left: true,
            ..Input::default()
        };
        let market = Some(Outcome::Opened(Screen::Terminal(Tab::Market)));
        assert_eq!(other.update(&q), market);
        let back = Input {
            back: true,
            ..Input::default()
        };
        assert_eq!(pages.update(&back), Some(Outcome::Opened(Screen::Main)));
    }
}
