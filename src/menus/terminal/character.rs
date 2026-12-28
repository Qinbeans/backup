//! The tab about the player: their stats beside a radar diagram, what the chosen one is good for,
//! and what they have done.

use backup_sim::character::{Character, Record, Stat, Stats};

use super::layout::{Area, HEADER_END, HEADER_LEFT as LEFT};
use super::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen, SHADE};
use super::points::Points;
use crate::menus::input::Input;
use crate::menus::letters::width;
use crate::menus::pages::Pages;
use crate::menus::radar::{Colors, Radar};
use crate::menus::screens::terminal::stat_name;
use crate::menus::screens::{Screen, Tab};

/// The level, and how far it is to the next one.
const LEVEL: f32 = 38.0;
const BAR: Area = Area {
    x: 72.0,
    y: 41.0,
    wide: 60.0,
    high: 4.0,
};
const TOWARDS: f32 = 138.0;
/// In a row: a box for each point that a stat can have, and how many it has.
const BOXES: f32 = 102.0;
const BOX: (f32, f32) = (5.0, 6.0);
const BOX_PITCH: f32 = 7.0;
const NUMBER: f32 = 182.0;
/// How wide the chosen one is lit.
const LIT: (f32, f32) = (18.0, 168.0);
const RADAR: Radar = Radar {
    middle: (239.0, 94.0),
    radius: 28.0,
};
/// The names of the axes, and where each starts from the middle of its place.
const NAMES: [(&str, f32); 5] = [
    ("STR", -9.0),
    ("DEX", -4.0),
    ("AGI", -4.0),
    ("STA", -12.0),
    ("INT", -12.0),
];
/// What is said about the chosen stat, the button below it, and what that does.
const ABOUT: f32 = 130.0;
const BUTTON: Area = Area {
    x: LEFT,
    y: 144.0,
    wide: 150.0,
    high: 13.0,
};
const WARNING: f32 = 160.0;
/// What the player has done, in columns from here to there.
const RULE: f32 = 174.0;
const RECORD: f32 = 178.0;
const RECORD_LINE: f32 = 12.0;
const COLUMNS: [(f32, f32); 3] = [(22.0, 126.0), (136.0, 206.0), (216.0, 298.0)];

/// A click on the button is as good as the key for it.
pub fn click(pages: &Pages, points: &Points, at: (f32, f32), input: &mut Input) {
    let is_open = pages.screen() == Screen::Terminal(Tab::Character);
    if input.click && is_open && points.can() && BUTTON.holds(at) {
        (input.click, input.choose) = (false, true);
    }
}

pub fn show(pen: &mut Pen, pages: &Pages, character: &Character, points: &Points) {
    level(pen, character);
    let stats = character.stats();
    let numbers = Stat::ALL.map(|stat| stats.get(stat));
    for (row, (stat, has)) in Stat::ALL.into_iter().zip(numbers).enumerate() {
        let y = pages.row_top(row);
        let is_chosen = row == pages.selected();
        let color = if is_chosen { DARK } else { GREEN };
        if is_chosen {
            let ((x, wide), high) = (LIT, 13.0);
            pen.fill(Area { x, y, wide, high }, GREEN);
        }
        pen.type_out(stat_name(stat), LEFT, y + 2.0, color);
        for at in 0..Stats::MOST {
            let (wide, high) = BOX;
            let area = Area {
                x: BOXES + f32::from(at) * BOX_PITCH,
                y: y + 4.0,
                wide,
                high,
            };
            let color = match at {
                at if at < has => color,
                // The one that a point would fill.
                at if at == has && is_chosen && points.can() => AMBER,
                _ => SHADE,
            };
            pen.fill(area, color);
        }
        pen.write_to(&has.to_string(), NUMBER, y + 2.0, color);
    }
    diagram(pen, numbers);
    if let Some(stat) = Stat::ALL.get(pages.selected()) {
        about(pen, character, *stat, points);
    }
    pen.rule(RULE, DIM);
    for (i, (what, number)) in record(&character.record).iter().enumerate() {
        let (left, right) = COLUMNS[i % COLUMNS.len()];
        let y = RECORD + (i / COLUMNS.len()) as f32 * RECORD_LINE;
        pen.write(what, left, y, FAINT);
        pen.write_to(number, right, y, GREEN);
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

fn diagram(pen: &mut Pen, numbers: [u8; 5]) {
    let (x, y) = RADAR.middle;
    let radar = Radar {
        middle: (x + pen.shift, y),
        ..RADAR
    };
    let shares = numbers.map(|points| f32::from(points) / f32::from(Stats::MOST));
    let colors = Colors {
        grid: FAINT,
        fill: SHADE,
        edge: GREEN,
    };
    radar.draw(pen.boxes, &shares, colors);
    for ((name, left), (x, y)) in NAMES.into_iter().zip(RADAR.names(NAMES.len(), 9.0)) {
        pen.write(name, x + left, y - 5.0, FAINT);
    }
}

/// What a stat does now and with one more point, and how to give it one.
fn about(pen: &mut Pen, character: &Character, stat: Stat, points: &Points) {
    let (what, does) = effect(character, stat);
    pen.write(what, LEFT, ABOUT, FAINT);
    pen.write(&does, LEFT + width(what) + 8.0, ABOUT, GREEN);
    if !points.can() {
        return;
    }
    let (words, warning, color) = match points.said() {
        Some(said) => (said.into(), "It stays spent", AMBER),
        None => (spend(stat), "ENTER twice: it stays spent", DIM),
    };
    pen.button(&words, BUTTON, true);
    pen.write(warning, LEFT, WARNING, color);
}

fn spend(stat: Stat) -> String {
    format!("SPEND 1 ON {}", stat_name(stat))
}

/// What a stat is good for, and how much of that there is now and with one more point.
fn effect(character: &Character, stat: Stat) -> (&'static str, String) {
    let stats = character.stats();
    let (what, measure): (_, fn(_) -> String) = match stat {
        Stat::Strength => ("Carries with ease", |stats| {
            format!("{} kg", Stats::carries(stats) / 1000)
        }),
        Stat::Dexterity => ("Gun delay and kick", |stats| {
            format!("{}%", Stats::handling(stats))
        }),
        Stat::Agility => ("Speed", |stats| format!("{}%", Stats::speed(stats, 0))),
        Stat::Stamina => ("Sprints for", |stats| {
            format!("{} s", Stats::sprints(stats))
        }),
        Stat::Intelligence => ("Workbench", |stats| {
            format!("level {}", Stats::crafts(stats))
        }),
    };
    let now = measure(stats);
    let does = match stats.with_more(stat).map(measure) {
        Some(next) if next == now => now,
        Some(next) => format!("{now}, then {next}"),
        None => format!("{now}, and no more to learn"),
    };
    (what, does)
}

/// What the player has done, by name, for one row of columns after the other.
fn record(record: &Record) -> [(&'static str, String); 6] {
    let Record {
        raids,
        escapes,
        deaths,
        kills,
        looted,
        metres,
        seconds,
    } = record;
    let distance = match *metres {
        far if far >= 1_000_000.0 => format!("{:.0} km", far / 1000.0),
        far if far >= 1000.0 => format!("{:.1} km", far / 1000.0),
        near => format!("{near:.0} m"),
    };
    let minutes = (seconds / 60.0) as u64;
    [
        ("Got out", format!("{escapes} of {raids}")),
        ("Deaths", deaths.to_string()),
        ("Kills", kills.to_string()),
        ("Walked", distance),
        ("Looted", looted.to_string()),
        ("Time", format!("{} h {:02}", minutes / 60, minutes % 60)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_a_point_is_good_for() {
        let mut character = Character::default();
        let does = |character: &Character, stat| effect(character, stat).1;
        assert_eq!(does(&character, Stat::Strength), "13 kg, then 15 kg");
        assert_eq!(does(&character, Stat::Dexterity), "100%, then 96%");
        assert_eq!(does(&character, Stat::Agility), "100%, then 103%");
        assert_eq!(does(&character, Stat::Stamina), "9 s, then 10 s");
        character.earn(1_000_000);
        while character.spend(Stat::Stamina) {}
        assert!(does(&character, Stat::Stamina).ends_with(", and no more to learn"));
        for stat in Stat::ALL {
            let (what, does) = effect(&character, stat);
            let end = LEFT + width(what) + 8.0 + width(&does);
            assert!(end < HEADER_END, "{what} {does}");
            assert!(width(&spend(stat)) <= BUTTON.wide - 4.0, "{stat:?}");
        }
    }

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
    fn what_was_done_has_room() {
        let much = Record {
            raids: 1234,
            escapes: 1000,
            deaths: 1234,
            kills: 12_345,
            looted: 12_345,
            metres: 1_234_567.0,
            seconds: 3_900_000.0,
        };
        let some = Record {
            metres: 12_340.0,
            seconds: 3_900.0,
            ..Record::default()
        };
        let said = record(&some);
        assert_eq!([&said[3].1, &said[5].1], ["12.3 km", "1 h 05"]);
        for (i, (what, number)) in record(&much).iter().enumerate() {
            let (left, right) = COLUMNS[i % 3];
            let wide = width(what) + 4.0 + width(number);
            assert!(wide <= right - left, "{what} {number}: {wide}");
        }
    }

    #[test]
    fn the_button_is_there_while_a_point_can_be_spent() {
        let pages = Pages::new(&[Screen::Terminal(Tab::Character)]);
        let mut points = Points::default();
        let mut character = Character::default();
        for can in [false, true] {
            points.at(Some(Stat::Strength), &character);
            let mut input = Input {
                click: true,
                ..Input::default()
            };
            click(
                &pages,
                &points,
                (BUTTON.x + 3.0, BUTTON.y + 3.0),
                &mut input,
            );
            assert_eq!((input.click, input.choose), (!can, can));
            character.earn(100);
        }
    }
}
