use super::{Act, Mode, Page, Row, Screen};

pub fn page() -> Page {
    let lounge = |mode: Mode| Row::Choice(mode.name(), Act::Open(Screen::Lounge(mode)));
    Page {
        title: "Play",
        rows: vec![
            lounge(Mode::Tunnels),
            lounge(Mode::Arena),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}
