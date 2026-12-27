use super::{Act, Page, Row, Screen, Tab};

/// These are decided, though the place of Terminal is only proposed.
pub fn page() -> Page {
    Page {
        title: "BACKUP",
        rows: vec![
            Row::Choice("Play", Act::Open(Screen::Play)),
            Row::Choice("Workshop", Act::Open(Screen::Workshop)),
            Row::Choice("Terminal", Act::Open(Screen::Terminal(Tab::Traders))),
            Row::Choice("Settings", Act::Open(Screen::Settings)),
            Row::Choice("Exit", Act::Exit),
        ],
        ..Page::default()
    }
}
