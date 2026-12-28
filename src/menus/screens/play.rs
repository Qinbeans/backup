use super::{Act, Mode, Page, Row, Screen};

pub fn page() -> Page {
    let maps = |mode: Mode| Row::Choice(mode.name(), Act::Open(Screen::Maps(mode)));
    Page {
        title: "Play",
        rows: vec![
            maps(Mode::Tunnels),
            maps(Mode::Arena),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}
