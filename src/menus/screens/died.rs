use super::{Act, Page, Row};

pub fn page() -> Page {
    Page {
        title: "You died",
        // Until death takes everything, as is planned.
        lines: vec!["This time, your things are still in the stash".into()],
        rows: vec![Row::Choice("To the menu", Act::Abandon)],
        ..Page::default()
    }
}
