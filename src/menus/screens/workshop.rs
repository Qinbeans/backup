use super::{Act, Page, Row, Screen};

pub fn page() -> Page {
    Page {
        title: "Workshop",
        rows: vec![
            Row::Choice("Stash", Act::Open(Screen::Stash)),
            Row::Choice("Workbench", Act::Open(Screen::Workbench)),
            // Closed until they have been built, see `Pages::shut`.
            Row::Choice("Gunbench", Act::Open(Screen::Gunbench)),
            Row::Choice("Range", Act::Range),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}
