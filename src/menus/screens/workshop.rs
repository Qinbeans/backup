use super::{Act, Page, Row, Screen};

pub fn page() -> Page {
    Page {
        title: "Workshop",
        rows: vec![
            Row::Choice("Stash", Act::Open(Screen::Stash)),
            Row::Choice("Workbench", Act::Open(Screen::Workbench)),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}
