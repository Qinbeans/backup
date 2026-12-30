//! The player's stats, a radar diagram of them, and what the chosen one is good for.

use backup_sim::character::{Character, Stat, Stats};

use crate::menus::pages::Pages;
use crate::menus::radar::{Colors, Radar};
use crate::menus::screens::character::{STATS as LEFT, stat_name};
use crate::menus::terminal::layout::{Area, PITCH, PLACE};
use crate::menus::terminal::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen, SHADE};
use crate::menus::terminal::points::Points;

/// In a row: a box for each point that a stat can have, and how many it has.
const BOXES: f32 = 160.0;
const BOX: (f32, f32) = (5.0, 6.0);
const BOX_PITCH: f32 = 6.0;
const NUMBER: f32 = 230.0;
const RADAR: Radar = Radar {
    middle: (155.0, 176.0),
    radius: 20.0,
};
/// The names of the axes, and where each starts from the middle of its place.
const NAMES: [(&str, f32); Stat::ALL.len()] = [
    ("STR", -9.0),
    ("DEX", -4.0),
    ("AGI", -4.0),
    ("STA", -9.0),
    ("INT", -12.0),
    ("CHA", -12.0),
];
/// What the chosen stat is for, and how much of that there is.
const ABOUT: (f32, f32) = (123.0, 132.0);

pub fn show(pen: &mut Pen, pages: &Pages, character: &Character, points: &Points) {
    let stats = character.stats();
    let numbers = Stat::ALL.map(|stat| stats.get(stat));
    for (row, (stat, has)) in Stat::ALL.into_iter().zip(numbers).enumerate() {
        let y = pages.row_top(row);
        let is_chosen = row == pages.selected();
        let color = if is_chosen { DARK } else { GREEN };
        if is_chosen {
            let (x, wide, high) = (PLACE.0, PLACE.1 - PLACE.0, PITCH - 1.0);
            pen.fill(Area { x, y, wide, high }, GREEN);
        }
        pen.type_out(stat_name(stat), LEFT, y + 1.0, color);
        for at in 0..Stats::MOST {
            let (wide, high) = BOX;
            let area = Area {
                x: BOXES + f32::from(at) * BOX_PITCH,
                y: y + 3.0,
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
        pen.write_to(&has.to_string(), NUMBER, y + 1.0, color);
    }
    diagram(pen, numbers);
    let Some(stat) = Stat::ALL.get(pages.selected()) else {
        return;
    };
    let (what, does) = effect(character, *stat);
    match points.said() {
        Some(said) => pen.write(said, LEFT, ABOUT.0, AMBER),
        None => pen.write(what, LEFT, ABOUT.0, FAINT),
    }
    let (words, color) = match points.said() {
        Some(_) => ("It stays spent".into(), DIM),
        None => (does, GREEN),
    };
    pen.write(&words, LEFT, ABOUT.1, color);
}

fn diagram(pen: &mut Pen, numbers: [u8; Stat::ALL.len()]) {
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
        Stat::Charisma => ("Traders", |stats| format!("level {}", Stats::charms(stats))),
    };
    let now = measure(stats);
    let does = match stats.with_more(stat).map(measure) {
        Some(next) if next == now => now,
        Some(next) => format!("{now}, then {next}"),
        None => format!("{now}, and no more to learn"),
    };
    (what, does)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::letters::width;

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
            for words in [what, &does, stat_name(stat)] {
                assert!(LEFT + width(words) < PLACE.1, "{words}");
            }
            assert!(LEFT + width(stat_name(stat)) < BOXES, "{stat:?}");
        }
    }
}
