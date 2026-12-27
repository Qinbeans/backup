use super::{Act, Page, Row};

pub fn page() -> Page {
    Page {
        title: "You got out",
        lines: vec!["Everything you found is yours now".into()],
        rows: vec![Row::Choice("To the menu", Act::Abandon)],
        ..Page::default()
    }
}
