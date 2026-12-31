use super::{Act, Page, Row};

/// Asked before a raid is given up.
pub fn page() -> Page {
    Page {
        title: "Give up?",
        // As many as in what was open before: "No" is where "Resume" was, and not "Give up".
        lines: vec![
            "You lose everything that you have with you".into(),
            "The raid goes on while you decide".into(),
        ],
        rows: vec![
            Row::Choice("No", Act::Back),
            Row::Choice("Give up", Act::Abandon),
        ],
        ..Page::default()
    }
}
