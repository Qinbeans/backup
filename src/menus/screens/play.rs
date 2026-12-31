use super::{Act, Mode, Page, Row, Screen};

pub fn page() -> Page {
    let maps = |mode: Mode| Row::Choice(mode.name(), Act::Open(Screen::Maps(mode)));
    Page {
        title: "Play",
        lines_below: true,
        lines: vec![
            "The Tunnels: go in, find things, get out alive".into(),
            "The Arena does not exist yet".into(),
        ],
        rows: vec![
            maps(Mode::Tunnels),
            maps(Mode::Arena),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}
