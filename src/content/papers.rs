//! Papers that can be read, from `papers/papers.json` in the core pack: a picture, and what somebody
//! wrote on it.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::pack::file;
use super::placeholders;
use crate::config::paths;

/// How high the letters of all hands are, in pixels, with the room above and below them.
pub const HIGH: f32 = 11.0;
/// The largest that a paper can be, so that all of it is seen in the narrowest picture.
const LARGEST: [u16; 2] = [292, 184];
/// The most lines on one.
pub const MOST: usize = 40;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Papers {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    papers: Vec<Paper>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paper {
    /// The full id of the thing that it is.
    pub item: String,
    /// Beside the file.
    pub picture: String,
    /// How wide and high that is, in pixels of the small picture.
    pub size: [u16; 2],
    pub lines: Vec<Line>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// Whose letters they are: the name of a font beside the file.
    pub hand: String,
    pub ink: [u8; 3],
    /// The upper left corner, in pixels from that of the paper.
    pub at: [u16; 2],
    pub says: String,
}

fn folder() -> Result<PathBuf> {
    Ok(paths::core_pack()?.join("papers"))
}

impl Paper {
    pub fn path(&self) -> Result<PathBuf> {
        file::beside(&folder()?.join("papers.json"), &self.picture)
    }

    fn check(&self) -> Result<()> {
        let fits = self
            .size
            .iter()
            .zip(LARGEST)
            .all(|(size, most)| *size <= most);
        ensure!(fits, "size: at most {LARGEST:?}");
        ensure!(self.lines.len() <= MOST, "lines: at most {MOST}");
        placeholders::kind(&self.item)?;
        self.path().map(drop)
    }
}

/// The file with the letters of a hand.
pub fn letters(hand: &str) -> Result<PathBuf> {
    file::beside(&folder()?.join("papers.json"), &format!("{hand}.fnt"))
}

/// How far each letter of a hand goes, in pixels.
pub fn widths(hand: &str) -> Result<BTreeMap<char, u16>> {
    let text = String::from_utf8(file::bytes(&letters(hand)?)?)?;
    let number = |line: &str, field: &str| -> Option<u32> {
        let mut fields = line.split_whitespace();
        fields.find_map(|one| one.strip_prefix(field)?.parse().ok())
    };
    let letters = text.lines().filter(|line| line.starts_with("char "));
    let widths = letters.map(|line| {
        let letter = number(line, "id=").and_then(char::from_u32);
        let wide = number(line, "xadvance=").and_then(|wide| u16::try_from(wide).ok());
        letter.zip(wide).with_context(|| format!("{hand}: {line}"))
    });
    widths.collect()
}

/// All of them. They are read once.
pub fn all() -> Result<&'static [Paper]> {
    static ALL: OnceLock<Vec<Paper>> = OnceLock::new();
    if let Some(all) = ALL.get() {
        return Ok(all);
    }
    let Papers { papers, .. } = file::json(&folder()?.join("papers.json"))?;
    for paper in &papers {
        paper
            .check()
            .with_context(|| format!("papers: {}", paper.item))?;
    }
    Ok(ALL.get_or_init(|| papers))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::content::maps;
    use crate::content::pack::Container;

    const CONTAINERS: [&str; 7] = [
        "car", "chest", "gun_case", "locker", "lorry", "shelf", "van",
    ];

    /// The width and height that a picture says it has.
    fn size(path: &Path) -> [u32; 2] {
        let bytes = file::bytes(path).unwrap();
        [16, 20].map(|at| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()))
    }

    #[test]
    fn every_open_map_has_one_that_is_only_found_there() {
        let papers = all().unwrap();
        let open: Vec<_> = maps::all().iter().filter(|map| map.is_open()).collect();
        assert_eq!(papers.len(), open.len());
        let mut found = Vec::new();
        for map in &open {
            let mut here: Vec<&str> = map.lies.iter().map(|lies| &*lies.item).collect();
            for id in CONTAINERS {
                let there = Container::load(id).unwrap().on(Some(map.id));
                let there = there.things.iter().map(|thing| thing.item.clone());
                let there: Vec<_> = there.collect();
                here.extend(
                    papers
                        .iter()
                        .map(|paper| &*paper.item)
                        .filter(|item| there.iter().any(|there| there == item)),
                );
            }
            here.retain(|item| papers.iter().any(|paper| paper.item == *item));
            here.dedup();
            assert_eq!(here.len(), 1, "{}: {here:?}", map.id);
            assert!(
                here[0].starts_with(&format!("core:{}_", map.id)),
                "{here:?}"
            );
            found.extend(here);
        }
        found.sort_unstable();
        found.dedup();
        assert_eq!(found.len(), open.len());
        for id in CONTAINERS {
            let elsewhere = Container::load(id).unwrap().on(None);
            let is_paper = |item: &str| papers.iter().any(|paper| paper.item == item);
            assert!(!elsewhere.things.iter().any(|thing| is_paper(&thing.item)));
        }
    }

    #[test]
    fn they_take_one_tile_and_nobody_gets_rich_with_them() {
        let catalogue = placeholders::catalogue().unwrap();
        for paper in all().unwrap() {
            let kind = placeholders::kind(&paper.item).unwrap();
            let size = placeholders::size(kind);
            assert_eq!((size.wide, size.high), (1, 1), "{kind}");
            assert!(catalogue.kind(&catalogue.new_item(kind)).unwrap().price <= 10);
            assert!(placeholders::looks(kind).model.is_some());
        }
    }

    #[test]
    fn what_is_written_fits_on_the_paper_and_is_not_over_other_words() {
        for paper in all().unwrap() {
            let [wide, high] = paper.size;
            assert_eq!(size(&paper.path().unwrap()), paper.size.map(u32::from));
            let mut taken: Vec<([u16; 4], &str)> = Vec::new();
            for line in &paper.lines {
                let widths = widths(&line.hand).unwrap();
                let letter = |letter: char| {
                    let known = widths.get(&letter);
                    *known.unwrap_or_else(|| panic!("{} has no {letter:?}", line.hand))
                };
                let long: u16 = line.says.chars().map(letter).sum();
                let [x, y] = line.at;
                let to = [x + long, y + HIGH as u16];
                let says = &*line.says;
                assert!(
                    to[0] <= wide - 2 && to[1] <= high,
                    "{says:?} ends at {to:?}"
                );
                for ([left, top, right, foot], other) in &taken {
                    // The rows above and below the letters may touch.
                    let is_apart =
                        x >= *right || to[0] <= *left || y + 2 >= *foot || to[1] <= top + 2;
                    assert!(is_apart, "{says:?} is over {other:?}");
                }
                taken.push(([x, y, to[0], to[1]], says));
            }
        }
    }
}
