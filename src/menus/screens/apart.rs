use super::{Act, Page, Row};
use crate::online::version::Version;

/// The game and the server do not go together, so there are no raids until they do.
pub fn page(server: Version) -> Page {
    let own = Version::own();
    let what = match server > own {
        true => "Update the game to go into raids",
        false => "The server is not updated yet. Try again later",
    };
    Page {
        title: "Wrong version",
        lines: vec![
            format!("This game is {own}, but the server is {server}"),
            what.into(),
        ],
        rows: vec![
            Row::Choice("Back", Act::Back),
            Row::Choice("Exit", Act::Exit),
        ],
        ..Page::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_which_of_the_two_is_old() {
        let says = |server: &str| page(server.parse().expect("a version")).lines.join("\n");
        assert!(says("99.0.0").contains("the server is 99.0.0\nUpdate the game"));
        assert!(says("0.0.1").contains("The server is not updated"));
    }
}
