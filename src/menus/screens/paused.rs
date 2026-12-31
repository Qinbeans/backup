use super::{Act, Page, Row, Screen};

/// The raid does not wait while this is open.
pub fn page() -> Page {
    Page {
        title: "In a raid",
        lines: vec![
            "It goes on without you".into(),
            "While you play: [Inventory] inventory, [Search] search".into(),
        ],
        rows: vec![
            Row::Choice("Resume", Act::Resume),
            Row::Choice("Settings", Act::Open(Screen::Settings)),
            Row::Choice("Give up", Act::Open(Screen::GiveUp)),
        ],
        ..Page::default()
    }
}
