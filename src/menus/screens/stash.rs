use super::{Act, Page, Row};

/// The tiles are drawn by `menus::stash`; this is only what is written around them.
pub fn page() -> Page {
    Page {
        title: "Stash",
        rows: vec![Row::Choice("Back", Act::Back)],
        title_top: 12.0,
        // Above the tiles, as beside them are the places of a gun.
        body: (110.0, 10.0),
        ..Page::default()
    }
}
