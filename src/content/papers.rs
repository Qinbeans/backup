//! Papers that can be read, from `papers/papers.json` in the core pack: a picture, and what somebody
//! wrote on it.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::pack::{self, file};
use super::{maps, placeholders};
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
    /// The full id of the map that it is one of the pages of. A drawn map is none.
    pub page_of: Option<String>,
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
        if self.page_of.is_some() {
            self.map().context("page_of: there is no such map")?;
        }
        self.path().map(drop)
    }

    /// The one that it is a page of.
    fn map(&self) -> Option<&'static maps::Map> {
        let id = pack::name(self.page_of.as_deref()?).ok()?;
        maps::all().iter().find(|map| map.id == id)
    }

    /// How many of the pages of its map somebody has, in words, if it is one of them. `has` says whether
    /// they have a thing of this kind.
    pub fn counted(&self, has: impl Fn(&str) -> bool) -> Option<String> {
        let map = self.map()?;
        let pages = all().ok()?.iter().filter(|one| one.page_of == self.page_of);
        let kinds: Vec<_> = pages
            .filter_map(|page| placeholders::kind(&page.item).ok())
            .collect();
        let had = kinds.iter().filter(|kind| has(kind)).count();
        Some(format!(
            "{had} of {} pages of the {}",
            kinds.len(),
            map.name
        ))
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
    use crate::content::pack::Container;

    const CONTAINERS: [&str; 7] = [
        "car", "chest", "gun_case", "locker", "lorry", "shelf", "van",
    ];

    /// The width and height that a picture says it has.
    fn size(path: &Path) -> [u32; 2] {
        let bytes = file::bytes(path).unwrap();
        [16, 20].map(|at| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()))
    }

    /// Which of these papers are found on a map: on its floor, or in what can be searched there.
    fn found<'a>(map: &maps::Map, papers: &[&'a Paper]) -> Vec<&'a str> {
        let mut here: Vec<String> = map.lies.iter().map(|lies| lies.item.clone()).collect();
        for id in CONTAINERS {
            let there = Container::load(id).unwrap().on(Some(map.id));
            here.extend(there.things.into_iter().map(|thing| thing.item));
        }
        let items = papers.iter().map(|paper| &*paper.item);
        items
            .filter(|item| here.iter().any(|here| here == item))
            .collect()
    }

    #[test]
    fn every_open_map_has_a_drawn_one_that_is_only_found_there() {
        let papers = all().unwrap();
        let drawn: Vec<_> = papers.iter().filter(|one| one.page_of.is_none()).collect();
        let open: Vec<_> = maps::all().iter().filter(|map| map.is_open()).collect();
        assert_eq!(drawn.len(), open.len());
        let mut all_found = Vec::new();
        for map in &open {
            let here = found(map, &drawn);
            assert_eq!(here.len(), 1, "{}: {here:?}", map.id);
            assert!(
                here[0].starts_with(&format!("core:{}_", map.id)),
                "{here:?}"
            );
            all_found.extend(here);
        }
        all_found.sort_unstable();
        all_found.dedup();
        assert_eq!(all_found.len(), open.len());
    }

    #[test]
    fn every_page_is_found_on_its_own_map_and_on_no_other() {
        let pages = all().unwrap().iter().filter(|one| one.page_of.is_some());
        let pages: Vec<_> = pages.collect();
        assert!(!pages.is_empty());
        for map in maps::all() {
            let its_own = pages
                .iter()
                .filter(|page| page.page_of == Some(format!("core:{}", map.id)));
            let its_own: Vec<_> = its_own.map(|page| &*page.item).collect();
            assert!(map.is_open() || its_own.is_empty(), "{}", map.id);
            assert_eq!(found(map, &pages), its_own, "{}", map.id);
            let named = format!("core:{}_", map.id);
            assert!(
                its_own.iter().all(|item| item.starts_with(&named)),
                "{its_own:?}"
            );
        }
    }

    #[test]
    fn none_is_found_where_there_is_no_map() {
        for id in CONTAINERS {
            let elsewhere = Container::load(id).unwrap().on(None);
            let is_paper = |item: &str| all().unwrap().iter().any(|paper| paper.item == item);
            assert!(!elsewhere.things.iter().any(|thing| is_paper(&thing.item)));
        }
    }

    #[test]
    fn pages_are_counted_by_kind_and_drawn_maps_are_not() {
        let papers = all().unwrap();
        let of = |item: &str| papers.iter().find(|paper| paper.item == item).unwrap();
        let had = [
            "placeholder:moor_school_letter",
            "placeholder:moor_shop_list",
        ];
        let has = |kind: &str| had.contains(&kind);
        let page = of("core:moor_shop_list");
        assert_eq!(page.counted(has).unwrap(), "2 of 5 pages of the Moor");
        assert_eq!(page.counted(|_| true).unwrap(), "5 of 5 pages of the Moor");
        assert_eq!(of("core:moor_range_card").counted(has), None);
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
