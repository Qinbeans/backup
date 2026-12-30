use super::{Act, Page, Row};

/// The gun and all around it is drawn by `menus::gunbench`.
pub fn page() -> Page {
    Page {
        title: "Gunbench",
        rows: vec![Row::Choice("Back", Act::Back)],
        title_top: 12.0,
        body: (144.0, 16.0),
        ..Page::default()
    }
}
