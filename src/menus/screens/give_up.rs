use super::{Act, Page, Row};

/// Asked before a raid is given up.
pub fn page() -> Page {
    Page {
        title: "Give up?",
        lines: vec!["You lose everything that you have with you".into()],
        rows: vec![
            Row::Choice("No", Act::Back),
            Row::Choice("Give up", Act::Abandon),
        ],
        ..Page::default()
    }
}
