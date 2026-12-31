//! Tiles with what lies on them: boxes, and over those pictures, and over those numbers.

use backup_sim::stash::{Grid, Id, Item, Packed, Place};
use std::rc::Rc;

use beam::Color;

use super::digits;
use super::layout::{self, Area, Seen, TILE};
use super::pictures::Pictures;
use super::view::LETTER;
use super::work;
use crate::content::pack::POINT;
use crate::content::placeholders::{self, Looks, looks};
use crate::menus::boxes::Boxes;
use crate::render::shaders::{LETTER as SMALL, LETTERS, ScreenShader};
use crate::storage::stash::Locker;

pub const EMPTY: Color = Color::rgb(24, 32, 27);
pub const GRID: Color = Color::rgb(52, 64, 54);
pub const WORDS: Color = Color::rgb(104, 118, 98);
pub const LIGHT: Color = Color::rgb(232, 232, 212);
pub const REFUSED: Color = Color::rgb(178, 40, 28);

/// No more kinds of rounds than this are shown on a tile, one under the other.
const STRIPES: usize = 5;

/// Around the number on a magazine.
const SHADE: Color = Color::new(0, 0, 0, 90);
/// What a thing with a picture lies on.
const METAL: [u8; 3] = [34, 44, 38];
/// The same for a part: many are nearly black, and small.
const BENCH: [u8; 3] = [78, 94, 84];
/// The same for a gun that misses a part, and a place on it that needs one.
const BROKEN: [u8; 3] = [150, 34, 26];

/// What has not been looked at yet.
const UNKNOWN: [u8; 3] = [38, 42, 40];

/// On the tile of a bag with something in it.
const FULL: Color = Color::rgb(255, 176, 72);

pub struct Layer {
    pub boxes: Boxes,
    pub pictures: Pictures,
    /// How many rounds there are, or how many things.
    pub numbers: Boxes,
    /// What writes the labels of rounds, which are finer than those.
    pub screen: Rc<ScreenShader>,
}

impl Layer {
    pub fn clear(&mut self) {
        self.boxes.clear();
        self.pictures.clear();
        self.numbers.clear();
    }

    /// The tiles of a grid, without anything on them.
    pub fn grid(&mut self, locker: &Locker, grid: Grid, seen: Seen) {
        let mut room = locker.stash.room(grid, &locker.catalogue);
        let Some((x, y)) = seen.corner(grid).filter(|_| room.wide > 0) else {
            return;
        };
        if grid == Grid::Stash {
            let bar = layout::bar(room.high, seen.top);
            for (part, color) in bar.into_iter().flatten().zip([GRID, WORDS]) {
                self.boxes.fill(part, color);
            }
            room.high = room.high.min(layout::ROWS);
        }
        let (wide, high) = (f32::from(room.wide) * TILE, f32::from(room.high) * TILE);
        self.boxes.fill(Area { x, y, wide, high }, EMPTY);
        for i in 0..=room.wide {
            let x = x + f32::from(i) * TILE - 1.0;
            let wide = 1.0;
            self.boxes.fill(Area { x, y, wide, high }, GRID);
        }
        for i in 0..=room.high {
            let y = y + f32::from(i) * TILE - 1.0;
            let high = 1.0;
            self.boxes.fill(Area { x, y, wide, high }, GRID);
        }
    }

    /// A thing, as far as it is seen and as it is as a whole. One that is `away` is held just now.
    pub fn thing(
        &mut self,
        locker: &Locker,
        (id, packed): (Id, &Packed),
        (area, whole): (Area, Area),
        away: bool,
        width: f32,
    ) {
        let looks = looks(&packed.item.kind);
        let turned = matches!(packed.place, Place::Tiles { turned: true, .. });
        if locker.unknown.contains(&id) {
            thing(&mut self.boxes, area, "?", UNKNOWN);
            return;
        }
        if let Some(most) = locker.catalogue.most(&packed.item) {
            let count = packed.item.count;
            thing(&mut self.boxes, area, "", METAL);
            let is_magazine = work::can_be_filled(id, &locker.stash, &locker.catalogue);
            if !away {
                // What is on one tile takes no other tile when it is turned, and is easier to tell
                // upright. A round lies as far up as it can, for what is written below it.
                let is_one = whole.wide.max(whole.high) <= TILE;
                let is_round = placeholders::label(&packed.item.kind).is_some();
                let up = if is_round { 1.0 } else { 0.0 };
                let at = Area {
                    y: whole.y - up,
                    ..whole
                };
                self.pictures.show(id, at, turned && !is_one, 1.0, width);
            }
            let full = (count, most);
            if is_magazine {
                self.write_magazine(area, full, away);
            } else if self.write_label(area, &packed.item) {
                self.write_line(area, full, away);
            } else {
                self.write_count(area, count, full, away);
            }
        } else if !away && self.pictures.show(id, whole, turned, 1.0, width) {
            thing(&mut self.boxes, area, "", behind(locker, id));
        } else {
            let part = if away { 3 } else { 1 };
            let color = looks.color.map(|c| c / part);
            thing(&mut self.boxes, area, label(looks, area), color);
        }
        if locker.catalogue.has_tube(&packed.item) {
            self.write_mix(area, locker, &packed.item);
        }
        if let Some((_, item)) = locker
            .stash
            .magazine_in(id, &locker.catalogue)
            .filter(|_| !away)
        {
            // How many rounds are in a gun.
            digits::write(&mut self.numbers, foot(last_tile(area)), item.count, LIGHT);
        }
        let held = locker.stash.held_in(id).count();
        let is_closed = locker.stash.is_closed(id);
        if (held > 0 || is_closed) && !away && matches!(packed.place, Place::Tiles { .. }) {
            // That something is in a bag, and how many things.
            let count = u16::try_from(held).unwrap_or(u16::MAX);
            let end = foot(last_tile(area));
            let tag = Area {
                x: end.x + 1.0,
                y: end.y - 3.0,
                wide: end.wide - 3.0,
                high: end.high + 4.0,
            };
            self.numbers.fill(tag, EMPTY);
            self.numbers.fill(Area { high: 1.0, ..tag }, FULL);
            if is_closed {
                digits::write_unknown(&mut self.numbers, end, FULL);
            } else {
                digits::write(&mut self.numbers, end, count, FULL);
            }
        }
        if let Some((left, new)) = locker.left(id) {
            let points = left.div_ceil(POINT);
            self.write_count(area, points, (left, new), away);
        }
    }

    /// How many rounds are in a magazine, small, so that its picture is still seen: that tells which
    /// guns it is for. Under it is how full it is.
    fn write_magazine(&mut self, area: Area, (count, most): (u16, u16), away: bool) {
        // Without the line between tiles, and with one pixel around it.
        let corner = Area {
            wide: area.wide - 2.0,
            high: area.high - 2.0,
            ..area
        };
        digits::write_corner(&mut self.numbers, corner, count, [LIGHT, SHADE]);
        self.write_line(area, (count, most), away);
    }

    /// What rounds these are and how many, at the foot of a stack. Whether that was written: not if it is
    /// something else, is cut off, or is one of too many.
    fn write_label(&mut self, area: Area, item: &Item) -> bool {
        let Some([calibre, kind]) = placeholders::label(&item.kind) else {
            return false;
        };
        if area.high < TILE {
            return false;
        }
        let lower = format!("{kind:<4}{:>2}", item.count);
        let high = 2.0 * SMALL.1;
        let wide = (LETTERS as f32 * SMALL.0).floor();
        let (x, y) = (area.x + 1.0, area.y + area.high - 2.0 - high);
        let Some(color) = self.screen.label((x, y), [calibre, &lower]) else {
            return false;
        };
        // In every other column, see `ScreenShader::label`.
        for column in (0..wide as u8).step_by(2) {
            let x = x + f32::from(column);
            self.numbers.fill(
                Area {
                    x,
                    y,
                    wide: 1.0,
                    high,
                },
                color,
            );
        }
        true
    }

    /// How full something is, in one line at its foot, if it is not.
    fn write_line(&mut self, area: Area, (count, most): (u16, u16), away: bool) {
        if away || count >= most {
            return;
        }
        let gone = Area {
            y: area.y + area.high - 2.0,
            high: 1.0,
            wide: area.wide - 1.0,
            ..area
        };
        let wide = gone.wide * f32::from(count) / f32::from(most);
        self.numbers.fill(gone, REFUSED);
        self.numbers.fill(Area { wide, ..gone }, LIGHT);
    }

    /// The colours of the shells in a gun, the next one on top, if they are not all the same.
    fn write_mix(&mut self, area: Area, locker: &Locker, item: &Item) {
        let layers = locker.catalogue.layers(item);
        let first = layers.first().map(|(kind, _)| kind);
        if layers.iter().all(|(kind, _)| Some(kind) == first) {
            return;
        }
        let inside = grown(area, -1.0);
        for (row, (kind, _)) in layers.iter().rev().take(STRIPES).enumerate() {
            let stripe = Area {
                y: inside.y + row as f32 * 2.0,
                wide: 3.0,
                high: 2.0,
                ..inside
            };
            let [r, g, b] = looks(kind).color;
            self.numbers.fill(stripe, Color::rgb(r, g, b));
        }
    }

    /// How many there are, at the foot of a thing, and under it how much of all that is gone.
    fn write_count(&mut self, area: Area, count: u16, (left, most): (u16, u16), away: bool) {
        digits::write(&mut self.numbers, foot(area), count, LIGHT);
        if away || left >= most {
            return;
        }
        let inside = grown(area, -1.0);
        let wide = inside.wide * f32::from(left) / f32::from(most);
        let y = inside.y + inside.high - 2.0;
        let gone = Area {
            y,
            high: 1.0,
            ..inside
        };
        self.numbers.fill(gone, REFUSED);
        self.numbers.fill(Area { wide, ..gone }, LIGHT);
    }
}

fn last_tile(area: Area) -> Area {
    Area {
        x: area.x + area.wide - TILE,
        wide: TILE,
        ..area
    }
}

/// The colour behind a picture: red for a gun that cannot be fired as it is, and lighter for parts.
pub fn behind(locker: &Locker, id: Id) -> [u8; 3] {
    let is_whole = locker.stash.lacks(id, &locker.catalogue).next().is_none();
    let packed = locker.stash.get(id);
    match is_whole {
        false => BROKEN,
        true if packed.is_some_and(|packed| locker.catalogue.is_fitted(&packed.item)) => BENCH,
        true => METAL,
    }
}

pub fn thing(boxes: &mut Boxes, area: Area, words: &str, [r, g, b]: [u8; 3]) {
    let inside = Area {
        wide: area.wide - 1.0,
        high: area.high - 1.0,
        ..area
    };
    boxes.fill(inside, Color::rgb(r / 2, g / 2, b / 2));
    boxes.draw(grown(inside, -1.0), Color::rgb(r, g, b), words, LIGHT);
}

/// Where the number is on a magazine: on its foot, over the line that tells how full it is.
fn foot(area: Area) -> Area {
    let high = 6.0;
    let y = area.y + area.high - high - 3.0;
    Area { y, high, ..area }
}

/// What fits on a thing that has no picture. Better nothing than half a word: the name is
/// shown when it is pointed at.
pub fn label(looks: Looks, area: Area) -> &'static str {
    let letters = ((area.wide - 2.0) / LETTER) as usize;
    let fits = |words: &&str| words.len() <= letters;
    let words = [looks.name, looks.short].into_iter().find(fits);
    words.unwrap_or("")
}

pub fn grown(area: Area, by: f32) -> Area {
    Area {
        x: area.x - by,
        y: area.y - by,
        wide: area.wide + by * 2.0,
        high: area.high + by * 2.0,
    }
}
