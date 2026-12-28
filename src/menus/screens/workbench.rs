use super::{Act, Page, Row};
use crate::content::recipes;

/// What can be made, one row for each. What each takes is drawn beside them by
/// `menus::workbench`.
pub fn page() -> Page {
    let make = |(i, entry): (usize, &recipes::Entry)| Row::Choice(entry.name, Act::Make(i));
    let mut rows: Vec<Row> = recipes::all().iter().enumerate().map(make).collect();
    rows.push(Row::Choice("Back", Act::Back));
    Page {
        title: "Workbench",
        rows,
        reach: 110.0,
        ..Page::default()
    }
}
