use anyhow::Result;
use backup_sim::stash::{Grid, Place, Slot};
use beam::{Color, Scene};

use super::drag::Drag;
use super::layout::{self, Area, TILE};
use super::pictures::Pictures;
use crate::content::placeholders::{Looks, looks};
use crate::menus::boxes::Boxes;
use crate::stage::Stage;
use crate::storage::stash::Locker;

const EMPTY: Color = Color::rgb(24, 32, 27);
const GRID: Color = Color::rgb(52, 64, 54);
const WORDS: Color = Color::rgb(104, 118, 98);
const LIGHT: Color = Color::rgb(232, 232, 212);
const FITS: Color = Color::rgb(64, 156, 72);
const REFUSED: Color = Color::rgb(178, 40, 28);

/// What a thing with a picture lies on.
const METAL: [u8; 3] = [34, 44, 38];

/// Letters of raylib's font are at most this wide, in pixels.
const LETTER: f32 = 6.5;

/// The tiles, and what lies on them. What is held lies over everything else.
pub struct View {
    boxes: Boxes,
    pictures: Pictures,
    held: Boxes,
    held_picture: Pictures,
}

impl View {
    /// Each grid is lines over one box, and each thing takes one with an edge.
    const MOST: usize = 128;

    pub fn new(scene: &Scene, stage: &Stage, locker: &Locker) -> Result<Self> {
        Ok(Self {
            boxes: Boxes::new(scene, Self::MOST),
            pictures: Pictures::new("things", scene, stage, locker)?,
            held: Boxes::new(scene, 3),
            held_picture: Pictures::new("held", scene, stage, locker)?,
        })
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.pictures.clear();
        self.held.clear();
        self.held_picture.clear();
    }

    fn draw(&mut self, area: Area, color: Color, words: &str, ink: Color) {
        self.boxes.draw(area, color, words, ink);
    }

    pub fn show(&mut self, locker: &Locker, drag: &Drag, pointer: (f32, f32), width: f32) {
        self.clear();
        for grid in [Grid::Stash, Grid::Backpack] {
            self.grid(locker, grid);
        }
        for slot in Slot::ALL {
            let (area, name) = layout::slot(slot);
            self.draw(grown(area, 1.0), GRID, "", GRID);
            self.draw(area, EMPTY, name, WORDS);
        }
        let held = drag.held;
        for (id, packed) in locker.stash.things() {
            let Some(area) = layout::area(&packed.item, packed.place, &locker.catalogue) else {
                continue;
            };
            let looks = looks(&packed.item.kind);
            let turned = matches!(packed.place, Place::Tiles { turned: true, .. });
            let away = held.is_some_and(|held| held.id == id);
            if !away && self.pictures.show(id, area, turned, width) {
                thing(&mut self.boxes, area, "", METAL);
            } else {
                let part = if away { 3 } else { 1 };
                let color = looks.color.map(|c| c / part);
                thing(&mut self.boxes, area, label(looks, area), color);
            }
        }

        let Some(held) = held else { return };
        let Some(packed) = locker.stash.get(held.id) else {
            return;
        };
        if let Some((place, allowed)) = held.over
            && let Some(area) = layout::area(&packed.item, place, &locker.catalogue)
        {
            let color = if allowed { FITS } else { REFUSED };
            // Over the pictures, or one would hide that something is in the way.
            self.held.fill(within(area, place, locker), color);
        }
        let Some(size) = locker.catalogue.size(&packed.item) else {
            return;
        };
        let size = size.turned(held.turned);
        let looks = looks(&packed.item.kind);
        let area = Area {
            x: pointer.0 - (f32::from(held.by.0) + 0.5) * TILE,
            y: pointer.1 - (f32::from(held.by.1) + 0.5) * TILE,
            wide: f32::from(size.wide) * TILE,
            high: f32::from(size.high) * TILE,
        };
        let area = grown(area, -1.0);
        if self.held_picture.show(held.id, area, held.turned, width) {
            thing(&mut self.held, area, "", METAL);
        } else {
            thing(&mut self.held, area, label(looks, area), looks.color);
        }
    }

    fn grid(&mut self, locker: &Locker, grid: Grid) {
        let room = locker.stash.room(grid, &locker.catalogue);
        if room.wide == 0 {
            return;
        }
        let (x, y) = layout::grid(grid);
        let (wide, high) = (f32::from(room.wide) * TILE, f32::from(room.high) * TILE);
        self.draw(Area { x, y, wide, high }, EMPTY, "", EMPTY);
        for i in 0..=room.wide {
            let x = x + f32::from(i) * TILE - 1.0;
            let wide = 1.0;
            self.draw(Area { x, y, wide, high }, GRID, "", GRID);
        }
        for i in 0..=room.high {
            let y = y + f32::from(i) * TILE - 1.0;
            let high = 1.0;
            self.draw(Area { x, y, wide, high }, GRID, "", GRID);
        }
    }
}

fn thing(boxes: &mut Boxes, area: Area, words: &str, [r, g, b]: [u8; 3]) {
    let inside = Area {
        wide: area.wide - 1.0,
        high: area.high - 1.0,
        ..area
    };
    boxes.fill(inside, Color::rgb(r / 2, g / 2, b / 2));
    boxes.draw(grown(inside, -1.0), Color::rgb(r, g, b), words, LIGHT);
}

/// What fits on a thing that has no picture. Better nothing than half a word: the name is
/// shown when it is pointed at.
fn label(looks: Looks, area: Area) -> &'static str {
    let letters = ((area.wide - 2.0) / LETTER) as usize;
    let fits = |words: &&str| words.len() <= letters;
    let words = [looks.name, looks.short].into_iter().find(fits);
    words.unwrap_or("")
}

fn grown(area: Area, by: f32) -> Area {
    Area {
        x: area.x - by,
        y: area.y - by,
        wide: area.wide + by * 2.0,
        high: area.high + by * 2.0,
    }
}

/// The part of an area that is on its grid.
fn within(area: Area, place: Place, locker: &Locker) -> Area {
    let Place::Tiles { grid, .. } = place else {
        return area;
    };
    let room = locker.stash.room(grid, &locker.catalogue);
    let (left, top) = layout::grid(grid);
    Area {
        wide: area.wide.min(left + f32::from(room.wide) * TILE - area.x),
        high: area.high.min(top + f32::from(room.high) * TILE - area.y),
        ..area
    }
}
