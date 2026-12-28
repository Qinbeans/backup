//! The tab about the player: their stats beside a radar diagram, and what they have done.

use backup_sim::character::{Character, Stat, Stats};

use super::layout::{COLUMN, LEFT};
use super::view::{AMBER, DARK, FAINT, GREEN, SHADE};
use crate::menus::boxes::Boxes;
use crate::menus::pages::{LINE, Pages};
use crate::menus::radar::{Colors, Radar};
use crate::menus::screens::terminal::{effect, record, warns};
use crate::menus::writing::Writing;

/// Where the numbers of the stats start.
const NUMBERS: f32 = LEFT + 82.0;
/// How wide the list of them is.
pub const LIST: f32 = 104.0;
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

/// What is beside the lines and the rows. Everything moves to the right by `shift`.
pub fn stats(
    boxes: &mut Boxes,
    writing: &mut Writing,
    pages: &Pages,
    character: &Character,
    shift: f32,
) {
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
        writing.plain(&format!("{points}{more}"), NUMBERS + shift, y, color);
    }
    let (x, y) = RADAR.middle;
    let radar = Radar {
        middle: (x + shift, y),
        ..RADAR
    };
    let shares = numbers.map(|points| f32::from(points) / f32::from(Stats::MOST));
    let colors = Colors {
        grid: FAINT,
        fill: SHADE,
        edge: GREEN,
    };
    radar.draw(boxes, &shares, colors);
    for ((name, left), (x, y)) in NAMES.into_iter().zip(radar.names(NAMES.len(), 9.0)) {
        writing.plain(name, x + left, y - 5.0, FAINT);
    }
    if let Some(stat) = Stat::ALL.get(pages.selected()) {
        for (i, line) in effect(character, *stat).iter().enumerate() {
            let color = match i {
                _ if warns(line) => AMBER,
                0 => FAINT,
                _ => GREEN,
            };
            writing.plain(line, COLUMN + 6.0 + shift, ABOUT + i as f32 * LINE, color);
        }
    }
}

/// The numbers beside the lines about what the player has done.
pub fn records(writing: &mut Writing, pages: &Pages, character: &Character, shift: f32) {
    for (i, (_, number)) in record(&character.record).iter().enumerate() {
        writing.plain(number, COLUMN + shift, pages.line_top(i), GREEN);
    }
}
