//! The tab about the player: their stats beside a radar diagram, and what they have done.

use backup_sim::character::{Character, Stat, Stats};

use super::layout::Area;
use super::pen::{AMBER, DARK, FAINT, GREEN, Pen, SHADE};
use crate::menus::pages::{LINE, Pages};
use crate::menus::radar::{Colors, Radar};
use crate::menus::screens::terminal::{effect, record, warns};

const LEFT: f32 = 52.0;
const COLUMN: f32 = 158.0;
/// Where the numbers of the stats start.
const NUMBERS: f32 = LEFT + 82.0;
/// How wide the list of them is.
const LIST: f32 = 104.0;
const RADAR: Radar = Radar {
    middle: (212.0, 96.0),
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
/// What is said about the chosen stat.
const ABOUT: f32 = 146.0;

pub fn stats(pen: &mut Pen, pages: &Pages, character: &Character) {
    rows(pen, pages, LIST);
    let stats = character.stats();
    let numbers = Stat::ALL.map(|stat| stats.get(stat));
    for (i, points) in numbers.into_iter().enumerate() {
        let chosen = i == pages.selected();
        let more = if character.points() > 0 && points < Stats::MOST {
            " +"
        } else {
            ""
        };
        let color = if chosen { DARK } else { GREEN };
        let y = pages.row_top(i) + 2.0;
        pen.write(&format!("{points}{more}"), NUMBERS, y, color);
    }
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
    if let Some(stat) = Stat::ALL.get(pages.selected()) {
        for (i, line) in effect(character, *stat).iter().enumerate() {
            let color = match i {
                _ if warns(line) => AMBER,
                0 => FAINT,
                _ => GREEN,
            };
            pen.write(line, COLUMN + 6.0, ABOUT + i as f32 * LINE, color);
        }
    }
}

/// The numbers beside the lines about what the player has done.
pub fn records(pen: &mut Pen, pages: &Pages, character: &Character) {
    rows(pen, pages, LIST);
    for (i, (_, number)) in record(&character.record).iter().enumerate() {
        pen.write(number, COLUMN, pages.line_top(i), GREEN);
    }
}

/// The lines, and the rows below them.
fn rows(pen: &mut Pen, pages: &Pages, wide: f32) {
    for (i, line) in pages.page().lines.iter().enumerate() {
        let color = if warns(line) { AMBER } else { GREEN };
        pen.type_out(line, LEFT, pages.line_top(i), color);
    }
    for (i, row) in pages.page().rows.iter().enumerate() {
        let (y, chosen) = (pages.row_top(i), i == pages.selected());
        if chosen {
            let (x, high) = (LEFT - 4.0, LINE - 1.0);
            pen.fill(Area { x, y, wide, high }, GREEN);
        }
        let color = if chosen { DARK } else { GREEN };
        pen.type_out(row.label(), LEFT, y + 2.0, color);
    }
}
