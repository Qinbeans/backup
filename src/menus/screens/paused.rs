use super::{Act, Page, Row, Screen};

/// The raid does not wait while this is open.
pub fn page() -> Page {
    Page {
        title: "In a raid",
        lines: vec![
            "It goes on without you".into(),
            "Tab  Inventory      F  Search".into(),
        ],
        rows: vec![
            Row::Choice("Resume", Act::Resume),
            Row::Choice("Settings", Act::Open(Screen::Settings)),
            Row::Choice("Abandon", Act::Abandon),
        ],
        ..Page::default()
    }
}
