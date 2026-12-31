//! What is open over the range.

use super::{Act, Page, Row, Screen};

/// While it is getting ready.
pub fn loading() -> Page {
    Page {
        title: "Range",
        lines: vec![
            "Everything here is a copy. Nothing is used up or lost.".into(),
            String::new(),
            "[Search] sets the targets up again.".into(),
        ],
        title_top: 150.0,
        body: (24.0, 176.0),
        ..Page::default()
    }
}

/// What Escape opens there.
pub fn paused() -> Page {
    Page {
        title: "Range",
        lines: vec![
            "Nothing here is used up or lost".into(),
            "In the lane: [Inventory] guns and parts, [Search] set up".into(),
        ],
        rows: vec![
            Row::Choice("Back to the lane", Act::Resume),
            Row::Choice("Rounds", Act::Open(Screen::RangeRounds)),
            Row::Choice("Set up the targets", Act::SetUp),
            Row::Choice("Compare guns", Act::Open(Screen::RangeGuns)),
            Row::Choice("Settings", Act::Open(Screen::Settings)),
            Row::Choice("Leave", Act::Abandon),
        ],
        ..Page::default()
    }
}

/// Its rows are the kinds that go into the gun in the hands.
pub fn rounds() -> Page {
    Page {
        title: "Rounds",
        rows: vec![Row::Choice("Back", Act::Back)],
        ..Page::default()
    }
}

/// What is said about each gun is drawn by `crate::range`.
pub fn guns() -> Page {
    Page {
        title: "Guns",
        rows: vec![Row::Choice("Back", Act::Back)],
        body: (24.0, 52.0),
        ..Page::default()
    }
}
