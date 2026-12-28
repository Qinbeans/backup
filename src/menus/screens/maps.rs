use super::{Act, Mode, Page, Row, Screen};
use crate::content::maps::{self, Map};

/// Where to go. Each map is a row at its own place in the picture of the region.
pub fn page(mode: Mode) -> Page {
    let row = |(number, map): (usize, &Map)| {
        let to = match map.is_open() {
            true => Screen::Lounge(mode, number),
            false => Screen::Wip(map.name),
        };
        Row::Choice(map.sign, Act::Open(to))
    };
    let rows = maps::all().iter().enumerate().map(row);
    Page {
        title: mode.name(),
        rows: rows.chain([Row::Choice("Back", Act::Back)]).collect(),
        places: maps::all().iter().map(|map| map.place).collect(),
        // Clear of the trees in the north.
        body: (24.0, 46.0),
        ..Page::default()
    }
}

/// What is said of the chosen row, if it is a map.
pub fn lines(row: usize) -> Vec<String> {
    let map = maps::all().get(row);
    map.map(|map| map.says.into()).into_iter().collect()
}
