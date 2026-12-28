//! How wide words are in raylib's own letters, to end them where they should and to keep them where
//! there is room. The letters are part of raylib, so their widths never change.

/// Of each letter from the space on, in pixels.
const WIDTHS: [u8; 95] = [
    3, 1, 4, 6, 5, 7, 6, 2, 3, 3, 5, 5, 2, 4, 1, 7, 5, 2, 5, 5, 5, 5, 5, 5, 5, 5, 1, 1, 3, 4, 3, 6,
    7, 6, 6, 6, 6, 6, 6, 6, 6, 3, 5, 6, 5, 7, 6, 6, 6, 6, 6, 6, 7, 6, 7, 7, 6, 6, 6, 2, 7, 2, 3, 5,
    2, 5, 5, 5, 5, 5, 4, 5, 5, 1, 2, 5, 2, 5, 5, 5, 5, 5, 5, 5, 4, 5, 5, 5, 5, 5, 5, 3, 1, 3, 4,
];
const GAP: f32 = 1.0;
/// For any other letter, which is drawn as a question mark.
const OTHER: u8 = 6;

/// How wide words are, in pixels of the small picture.
pub fn width(words: &str) -> f32 {
    let letter = |letter: char| {
        let at = (letter as usize).checked_sub(32);
        let wide = at.and_then(|at| WIDTHS.get(at)).unwrap_or(&OTHER);
        f32::from(*wide) + GAP
    };
    (words.chars().map(letter).sum::<f32>() - GAP).max(0.0)
}

/// As much of these words as there is room for.
pub fn cut(words: &str, room: f32) -> &str {
    let mut words = words;
    while width(words) > room && !words.is_empty() {
        let last = words.char_indices().next_back().map_or(0, |(at, _)| at);
        words = words[..last].trim_end();
    }
    words
}

/// Lines of whole words that are no wider than that.
pub fn lines(words: &str, room: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        let longer = lines.last().map(|line| format!("{line} {word}"));
        match (lines.last_mut(), longer) {
            (Some(line), Some(longer)) if width(&longer) <= room => *line = longer,
            _ => lines.push(word.into()),
        }
    }
    lines
}

/// Whole words from the end that there is room for, or else as much of the last one as there is:
/// the end of a name tells it from others of the same maker.
pub fn end(words: &str, room: f32) -> &str {
    let starts = words.match_indices(' ').map(|(at, _)| at + 1);
    let mut ends = [0].into_iter().chain(starts).map(|at| &words[at..]);
    let last = words.rsplit(' ').next().unwrap_or(words);
    ends.find(|end| width(end) <= room)
        .unwrap_or_else(|| cut(last, room))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_cut_to_the_room_there_is() {
        assert_eq!(width(""), 0.0);
        assert_eq!(width("BUY"), 20.0);
        assert_eq!(width("3000 CR"), 41.0);
        assert_eq!(cut("Red dot", 99.0), "Red dot");
        assert_eq!(cut("Red dot", 22.0), "Red");
        assert_eq!(cut("Red dot", 0.0), "");
        assert_eq!(end("Maelstrom hit eagle", 200.0), "Maelstrom hit eagle");
        assert_eq!(end("Maelstrom hit eagle", 65.0), "hit eagle");
        assert_eq!(end("Maelstrom hit eagle", 10.0), "e");
        assert_eq!(lines("Red dot", 99.0), ["Red dot"]);
        assert_eq!(lines("Red dot", 22.0), ["Red", "dot"]);
        assert!(lines("", 22.0).is_empty());
    }
}
