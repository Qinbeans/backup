//! Words in lines, and whether something is over them.

use super::layout::Area;
use super::view::{LETTER, Words};

const LINE: f32 = 10.0;
/// Letters are narrower than the widest of them.
const USUAL_LETTER: f32 = 5.7;

/// Whether words are behind something.
pub fn covers(area: Area, words: &Words) -> bool {
    let ((x, y), wide) = (words.at, words.words.len() as f32 * LETTER);
    x < area.x + area.wide && x + wide > area.x && y < area.y + area.high && y + LINE > area.y
}

/// Words in lines that are at most about so wide.
pub fn lines(words: &str, wide: f32) -> Vec<String> {
    let most = (wide / USUAL_LETTER) as usize;
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= most => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.into()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_broken_between_words() {
        assert_eq!(
            lines("one two three", 7.0 * USUAL_LETTER + 1.0),
            ["one two", "three"]
        );
        assert!(lines("", 50.0).is_empty());
    }

    #[test]
    fn words_beside_it_stay() {
        let area = Area {
            x: 50.0,
            y: 50.0,
            wide: 40.0,
            high: 40.0,
        };
        let at = |x, y| covers(area, &Words::plain("Head", (x, y)));
        assert!(at(60.0, 60.0) && at(30.0, 45.0));
        assert!(!at(92.0, 60.0) && !at(10.0, 60.0) && !at(60.0, 95.0));
    }
}
