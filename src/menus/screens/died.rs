use super::{Act, Page, Row};

pub fn page() -> Page {
    Page {
        title: "You died",
        lines: vec!["What you had with you is gone".into()],
        rows: vec![Row::Choice("To the menu", Act::Abandon)],
        ..Page::default()
    }
}
