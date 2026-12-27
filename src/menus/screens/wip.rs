use super::{Act, Page, Row};

/// For everything that can be chosen but does not exist yet.
pub fn page(name: &'static str) -> Page {
    Page {
        title: name,
        lines: vec!["WIP".into(), "This does not exist yet".into()],
        rows: vec![Row::Choice("Back", Act::Back)],
        ..Page::default()
    }
}
