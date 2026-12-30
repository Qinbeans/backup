//! A paper held up to be read: its picture, pixel for pixel, and what is written on it.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::stash::Stash;
use beam::{Color, Rectangle, Scene, Sprite, Text, Vector2};

use super::inspect::panel;
use super::layout::Area;
use super::view::Words;
use crate::content::{papers, placeholders};
use crate::menus::boxes::Boxes;
use crate::stage::Stage;

/// Around the paper, so that its edge is seen before anything.
const SHADOW: Color = Color::rgb(8, 10, 9);
const EDGE: f32 = 2.0;
/// From there to the words below it.
const BELOW: f32 = 1.0;

struct Sheet {
    kind: &'static str,
    size: [f32; 2],
    picture: Sprite,
    paper: &'static papers::Paper,
}

pub struct Paper {
    shadow: Boxes,
    sheets: Vec<Sheet>,
    lines: Vec<Text>,
}

/// Under which the letters of a hand are kept.
fn font(hand: &str) -> String {
    format!("hand of {hand}")
}

impl Paper {
    pub fn new(scene: &Scene, stage: &Stage) -> Result<Self> {
        let manager = &stage.manager;
        let shadow = Boxes::new(scene, 1);
        let papers = papers::all()?;
        let hands = papers.iter().flat_map(|paper| &paper.lines);
        for hand in hands.map(|line| &*line.hand).collect::<BTreeSet<_>>() {
            if !manager.has_asset(&font(hand)) {
                let path = papers::letters(hand)?;
                let letters = beam::load_font(&path.to_string_lossy())
                    .with_context(|| format!("could not load the letters {}", path.display()))?;
                manager.set_asset(&font(hand), letters)?;
            }
        }
        let sheets = papers.iter().map(|paper| {
            let name = &*paper.picture;
            // Where a sprite looks for its picture before it cuts one out of another.
            let texture = format!("{name}Texture");
            if !manager.has_asset(&texture) {
                let path = paper.path()?;
                let picture = beam::load_texture(&path.to_string_lossy())
                    .with_context(|| format!("could not load the picture {}", path.display()))?;
                manager.set_asset(&texture, picture)?;
            }
            let size = paper.size.map(f32::from);
            let whole = Rectangle::new(0.0, 0.0, size[0], size[1]);
            let picture = Sprite::new(manager, name, Vector2::default(), whole)?;
            picture.set_active(false);
            scene.add(&picture);
            Ok(Sheet {
                kind: placeholders::kind(&paper.item)?,
                size,
                picture,
                paper,
            })
        });
        let sheets = sheets.collect::<Result<_>>()?;
        let most = papers.iter().map(|paper| paper.lines.len()).max();
        let line = |_| {
            let text = Text::new("", 0.0, 0.0);
            text.set_font_size(papers::HIGH);
            text.set_font_spacing(0.0);
            text.set_active(false);
            scene.add(&text);
            text
        };
        let lines = (0..most.unwrap_or(0)).map(line).collect();
        Ok(Self {
            shadow,
            sheets,
            lines,
        })
    }

    pub fn clear(&mut self) {
        self.shadow.clear();
        for sheet in &self.sheets {
            sheet.picture.set_active(false);
        }
        for line in &self.lines {
            line.set_active(false);
        }
    }

    /// Hold it up in a picture this wide, if this kind of thing is a paper. Returns the words below it
    /// then: how many of the pages of a map there are in `all`, if those are all that the player has.
    pub fn show(&mut self, kind: &str, all: Option<&Stash>, width: f32) -> Option<Vec<Words>> {
        let sheet = self.sheets.iter().find(|sheet| sheet.kind == kind)?;
        let room = panel(width);
        let [wide, high] = sheet.size;
        let x = ((width - wide) / 2.0).round();
        let y = (room.y + (room.high - high) / 2.0).round();
        let around = Area {
            x: x - EDGE,
            y: y - EDGE,
            wide: wide + 2.0 * EDGE,
            high: high + 2.0 * EDGE,
        };
        self.shadow.fill(around, SHADOW);
        sheet.picture.set_position(Vector2::new(x, y));
        sheet.picture.set_active(true);
        for (text, line) in self.lines.iter().zip(&sheet.paper.lines) {
            let [right, down] = line.at.map(f32::from);
            let [r, g, b] = line.ink;
            text.set_text(&line.says);
            text.set_font_name(&font(&line.hand));
            text.set_color(Color::rgb(r, g, b));
            text.set_position(x + right, y + down);
            text.set_active(true);
        }
        let has = |all: &Stash, kind: &str| all.things().any(|(_, one)| one.item.kind == kind);
        let counted = all.and_then(|all| sheet.paper.counted(|kind| has(all, kind)));
        let below = (x, y + high + EDGE + BELOW);
        Some(
            counted
                .map(|words| Words::plain(&words, below))
                .into_iter()
                .collect(),
        )
    }
}
