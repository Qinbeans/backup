use std::collections::BTreeMap;

use anyhow::Result;
use backup_sim::stash::{Grid, Id, Size, Stash};
use beam::{Color, Scene};

use super::{Sheet, State, states};
use crate::content::placeholders;
use crate::content::recipes;
use crate::menus::boxes::{Area, Boxes};
use crate::menus::pages::Pages;
use crate::menus::stash::layout::TILE;
use crate::menus::stash::{Pictures, Words, letters, lines};
use crate::stage::Stage;
use crate::storage::stash::Locker;

const BACK: Color = Color::rgb(14, 19, 16);
const EDGE: Color = Color::rgb(168, 184, 152);
const TILES: Color = Color::rgb(34, 44, 38);
const GRID: Color = Color::rgb(52, 64, 54);
const NAME: Color = Color::rgb(232, 232, 212);
const PLAIN: Color = Color::rgb(168, 184, 152);
const FAINT: Color = Color::rgb(104, 118, 98);
const ENOUGH: Color = Color::rgb(96, 196, 104);
const MISSING: Color = Color::rgb(232, 96, 72);
const ASKS: Color = Color::rgb(255, 176, 72);

/// The sheet begins here, right of the rows, and is as wide as the picture lets it be, up to so
/// much.
const LEFT: f32 = 146.0;
const TOP: f32 = 22.0;
const WIDEST: f32 = 220.0;
const EDGES: f32 = 6.0;
const LINE: f32 = 10.0;
/// What a thing lies on, and how far the rows of things are from each other.
const CELL: (f32, f32) = (2.0 * TILE + 2.0, 18.0);
const ROW: f32 = 20.0;

/// The sheet of a recipe, with pictures of what it takes.
pub struct View {
    boxes: Boxes,
    pictures: Pictures,
    /// One of each material, to take pictures of.
    samples: BTreeMap<&'static str, Id>,
}

impl View {
    /// The sheet with its edge, and a cell for each thing with an edge. And small words beside
    /// each row.
    const MOST: usize = 2 + 2 * 5 + 2 + 8 * "ready".len() * letters::MOST;

    pub fn new(scene: &Scene, stage: &Stage, locker: &Locker) -> Result<Self> {
        let mut all = locker.taken_along(Size::default())?;
        all.stash = Stash::new(Size::new(4, 40));
        let mut samples = BTreeMap::new();
        for entry in recipes::all() {
            for (kind, _) in &entry.recipe.needs {
                let kind = super::known(kind);
                let item = all.catalogue.new_item(kind);
                if !samples.contains_key(kind)
                    && let Ok(id) = all.stash.add_anywhere(&item, Grid::Stash, &all.catalogue)
                {
                    samples.insert(kind, id);
                }
            }
        }
        Ok(Self {
            boxes: Boxes::new(scene, Self::MOST),
            pictures: Pictures::new("materials", scene, stage, &all, 0, |_| true)?,
            samples,
        })
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.pictures.clear();
    }

    /// Show a sheet beside the rows, in a picture this wide, and how far one is with each of
    /// those. Returns the words that go with it.
    pub fn show(
        &mut self,
        sheet: Option<&Sheet>,
        pages: &Pages,
        locker: &Locker,
        level: u8,
        width: f32,
    ) -> Vec<Words> {
        self.clear();
        for (row, state) in states(locker, level).enumerate() {
            let (word, color) = match state {
                State::Made => ("made", ENOUGH),
                State::Ready => ("ready", ASKS),
                State::Blocked => continue,
            };
            let end = LEFT - 3.0 - 4.0 * word.len() as f32;
            let at = (end, pages.row_top(row) + 5.0);
            letters::write(&mut self.boxes, at, word, color);
        }
        sheet.map_or_else(Vec::new, |sheet| self.sheet(sheet, width))
    }

    fn sheet(&mut self, sheet: &Sheet, width: f32) -> Vec<Words> {
        let wide = wide(width);
        let (x, right) = (LEFT + EDGES, LEFT + wide - EDGES);
        let mut words = Vec::new();
        let mut write = |text: &str, x: f32, y: f32, color| {
            words.push(Words {
                words: text.into(),
                at: (x, y),
                color,
            });
        };
        let mut y = TOP + EDGES;
        let area = Area {
            x: LEFT,
            y: TOP,
            wide,
            high: high(sheet, width),
        };
        let edge = Area {
            x: area.x - 1.0,
            y: area.y - 1.0,
            wide: area.wide + 2.0,
            high: area.high + 2.0,
        };
        self.boxes.fill(edge, EDGE);
        self.boxes.fill(area, BACK);
        write(sheet.name, x, y, NAME);
        y += LINE + 3.0;
        for line in lines(sheet.says, wide - 2.0 * EDGES) {
            write(&line, x, y, PLAIN);
            y += LINE;
        }
        y += 4.0;
        for need in &sheet.needs {
            let (color, count) = match (need.enough, sheet.state) {
                (_, State::Made) => (FAINT, FAINT),
                (true, _) => (PLAIN, ENOUGH),
                (false, _) => (PLAIN, MISSING),
            };
            let (left, high) = match need.kind {
                Some(kind) => {
                    self.cell(kind, (x, y), width);
                    (x + CELL.0 + 6.0, ROW)
                }
                None => (x, LINE + 2.0),
            };
            // In the middle of its row.
            let down = y + ((high - LINE - 2.0) / 2.0).round();
            write(&need.what, left, down, color);
            write(&need.is, right - long(&need.is), down, count);
            y += high;
        }
        y += 4.0;
        write(&sheet.gives, x, y, NAME);
        y += LINE + 4.0;
        let color = match sheet.state {
            State::Made => ENOUGH,
            State::Ready => ASKS,
            State::Blocked => MISSING,
        };
        write(&sheet.said, x, y, color);
        words
    }

    /// The picture of a material.
    fn cell(&mut self, kind: &str, (x, y): (f32, f32), width: f32) {
        let (wide, high) = CELL;
        let area = Area { x, y, wide, high };
        self.boxes.fill(area, GRID);
        let inside = Area {
            x: x + 1.0,
            y: y + 1.0,
            wide: wide - 2.0,
            high: high - 2.0,
        };
        self.boxes.fill(inside, TILES);
        let size = placeholders::size(kind);
        let least = |tiles: u8, room: f32| room / (f32::from(tiles) * TILE);
        let scale = least(size.wide, wide).min(least(size.high, high)).min(1.0);
        if let Some(&id) = self.samples.get(kind) {
            self.pictures.show(id, area, false, scale, width);
        }
    }
}

/// How long a count is, as raylib's own small letters are not all as wide. Only of digits and
/// small letters.
fn long(words: &str) -> f32 {
    let letter = |letter| match letter {
        'i' => 1.0,
        '1' | 'j' | 'l' => 2.0,
        ' ' => 3.0,
        'f' | 't' => 4.0,
        _ => 5.0,
    };
    // With a pixel between them.
    words.chars().map(|c| letter(c) + 1.0).sum::<f32>() - 1.0
}

fn wide(width: f32) -> f32 {
    (width - LEFT - 8.0).min(WIDEST)
}

/// How high the sheet is in a picture this wide.
fn high(sheet: &Sheet, width: f32) -> f32 {
    let says = lines(sheet.says, wide(width) - 2.0 * EDGES).len() as f32;
    let needs = sheet.needs.iter().map(|need| match need.kind {
        Some(_) => ROW,
        None => LINE + 2.0,
    });
    let needs: f32 = needs.sum();
    EDGES + LINE + 3.0 + says * LINE + 4.0 + needs + 4.0 + 2.0 * LINE + 4.0 + EDGES
}

#[cfg(test)]
mod tests {
    use super::super::Bench;
    use super::*;
    use crate::config::constants::PICTURE_HEIGHT;
    use crate::menus::screens::Screen;

    #[test]
    fn every_sheet_is_whole_on_the_narrowest_screen() {
        let locker = Locker::unsaved().unwrap();
        let narrowest = 320.0;
        let bench = Bench::default();
        // Letters are a little narrower than that on average.
        let long = |words: &str| words.len() as f32 * 5.7;
        let room = wide(narrowest) - 2.0 * EDGES;
        for row in 0..recipes::all().len() {
            for level in [3, 10] {
                let sheet = bench.sheet(row, &locker, level).unwrap();
                let end = TOP + high(&sheet, narrowest) + 1.0;
                assert!(end < PICTURE_HEIGHT as f32, "{} ends at {end}", sheet.name);
                for words in [&sheet.said, &sheet.gives] {
                    assert!(long(words) <= room + 8.0, "{words}");
                }
                for need in &sheet.needs {
                    let picture = need.kind.map_or(0.0, |_| CELL.0 + 6.0);
                    let all = picture + long(&need.what) + long(&need.is);
                    assert!(all <= room, "{need:?}");
                }
            }
        }
    }

    #[test]
    fn the_small_words_are_beside_the_names() {
        let pages = Pages::new(&[Screen::Workbench]);
        for (row, entry) in recipes::all().iter().enumerate() {
            let end = pages.row_left(row) + entry.name.len() as f32 * 6.0;
            assert!(end < LEFT - 3.0 - 20.0, "{}", entry.name);
        }
    }
}
