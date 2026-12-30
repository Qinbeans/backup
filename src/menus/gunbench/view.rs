use anyhow::Result;
use backup_sim::stash::Place;
use beam::{Color, Scene};

use super::plan::guns;
use super::{GUNS, Gunbench, LEFT, LINE, PRESETS, Spot, gun_of};
use crate::content::placeholders::looks;
use crate::content::traders::MONEY;
use crate::menus::boxes::{Area, Boxes};
use crate::menus::stash::Words;
use crate::menus::stash::inspect::{BACK, Closeup, EDGE, FAINT, NAME, PLAIN};
use crate::menus::stash::panel::{Panel, Sketch, small};
use crate::menus::stash::parts::{Drawn, Parts};
use crate::stage::Stage;
use crate::storage::stash::Locker;

const CHOSEN: Color = Color::rgb(255, 176, 72);
const LIT: Color = Color::rgb(34, 44, 38);
const BETTER: Color = Color::rgb(96, 196, 104);
const WORSE: Color = Color::rgb(232, 96, 72);
const INSET: f32 = 4.0;
/// So many reasons are told at once.
const PROBLEMS: usize = 3;
/// Over what is put on and taken off.
const YOURS: &str = "Yours: + on, - off";

/// Draws the bench: the gun in the same window as in the stash, and what is on its left.
pub struct View {
    boxes: Boxes,
    parts: Drawn,
    closeup: Closeup,
    panel: Panel,
}

/// Words that begin on the left and others that end on the right of an area.
fn both(on: &mut Sketch, area: Area, (left, right): (&str, &str), (ink, other): (Color, Color)) {
    let room = area.wide - 2.0 * INSET - small::width(right) - 3.0;
    let mut words = left.to_owned();
    while small::width(&words) > room && !words.is_empty() {
        words.pop();
    }
    let y = area.y + 2.0;
    small::write(on, (area.x + INSET, y), words.trim_end(), ink);
    let x = area.x + area.wide - INSET - small::width(right);
    small::write(on, (x, y), right, other);
}

impl View {
    pub fn new(scene: &Scene, stage: &Stage) -> Result<Self> {
        Ok(Self {
            boxes: Boxes::new(scene, 20),
            parts: Drawn::new(scene),
            closeup: Closeup::new("gunbench, closely", scene, stage)?,
            panel: Panel::new("gunbench, details", scene, stage)?,
        })
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.parts.clear();
        self.closeup.clear();
        self.panel.clear();
    }

    /// Returns the words that go with it.
    pub fn show(
        &mut self,
        bench: &Gunbench,
        locker: &Locker,
        pointer: (f32, f32),
        width: f32,
    ) -> Vec<Words> {
        self.clear();
        let mut words = Vec::new();
        let mut sketch = Sketch::default();
        let Some((parts, draft)) = bench.parts.as_ref().zip(bench.draft.as_ref()) else {
            self.left(bench, locker, pointer, &mut sketch);
            let area = Area {
                x: LEFT.x + LEFT.wide + 6.0,
                wide: 180.0,
                high: 40.0,
                ..LEFT
            };
            self.boxes.fill(area, BACK);
            match &bench.design {
                Some(_) => below(bench, area, false, &mut sketch),
                None => both(&mut sketch, area, ("You have no gun", ""), (FAINT, FAINT)),
            }
            self.panel.show_only(sketch, width);
            return words;
        };
        let after = &draft.after;
        let closeup = &mut self.closeup;
        (sketch, _) = self
            .parts
            .show(after, parts, None, &[], pointer, closeup, &mut words);
        if let Some(area) = parts.free() {
            let beside = self.beside(bench, parts, &mut sketch);
            below(bench, area, beside, &mut sketch);
        }
        self.left(bench, locker, pointer, &mut sketch);
        self.panel.show_beside(after, parts, false, width, sketch);
        words
    }

    /// What is used and what comes off, where the changes of a part are told otherwise. Returns whether
    /// there is room for it.
    fn beside(&mut self, bench: &Gunbench, parts: &Parts, on: &mut Sketch) -> bool {
        let x = LEFT.x + LEFT.wide + 3.0;
        let area = Area {
            x,
            wide: parts.middle().x - x - 2.0,
            ..LEFT
        };
        let is_free = parts.is_wide() && parts.left().is_none();
        let Some(plan) = bench.plan.as_ref().filter(|_| is_free) else {
            return false;
        };
        let yours = yours(plan);
        if !yours.is_empty() {
            let edge = Area {
                x: area.x - 1.0,
                y: area.y - 1.0,
                wide: area.wide + 2.0,
                high: area.high + 2.0,
            };
            self.boxes.fill(edge, EDGE);
            self.boxes.fill(area, BACK);
            self.boxes.fill(Area { high: LINE, ..area }, LIT);
            column(on, area, YOURS, &yours);
        }
        true
    }

    /// The guns, the presets, and what it all costs.
    fn left(&mut self, bench: &Gunbench, locker: &Locker, pointer: (f32, f32), on: &mut Sketch) {
        let edge = Area {
            x: LEFT.x - 1.0,
            y: LEFT.y - 1.0,
            wide: LEFT.wide + 2.0,
            high: LEFT.high + 2.0,
        };
        self.boxes.fill(edge, EDGE);
        self.boxes.fill(LEFT, BACK);
        let guns = guns(locker);
        let line = |down: usize| Area {
            y: LEFT.y + LINE * down as f32,
            high: LINE,
            ..LEFT
        };
        let many = |all: usize, seen: usize| match all > seen {
            true => all.to_string(),
            false => String::new(),
        };
        let mut head = |down, name, count: String| {
            self.boxes.fill(line(down), LIT);
            both(on, line(down), (name, &count), (NAME, FAINT));
        };
        head(0, "Your guns", many(guns.len(), GUNS));
        let presets = many(locker.presets.len(), PRESETS);
        head(GUNS + 1, "Presets", presets);
        if locker.presets.is_empty() {
            let at = line(GUNS + 2);
            both(on, at, ("None saved yet", ""), (FAINT, FAINT));
        }
        for (spot, area) in bench.spots(locker) {
            let is_on_it = area.holds(pointer);
            let ink = if is_on_it { NAME } else { PLAIN };
            match spot {
                Spot::Gun(i) => {
                    let Some((id, place)) = guns.get(i) else {
                        continue;
                    };
                    let name = locker.stash.get(*id).map(|gun| looks(&gun.item.kind).name);
                    let is_it = bench.gun == Some(*id);
                    let is_worn = matches!(place, Place::Worn(_));
                    let worn = if is_worn { "worn" } else { "" };
                    let ink = if is_it { CHOSEN } else { ink };
                    both(on, area, (name.unwrap_or_default(), worn), (ink, FAINT));
                }
                Spot::Preset(i) => {
                    let Some(preset) = locker.presets.get(i) else {
                        continue;
                    };
                    let is_it = bench.preset == Some(i);
                    if is_it {
                        self.boxes.fill(area, LIT);
                    }
                    let typed = bench.typed.as_ref().filter(|_| is_it);
                    let name = typed.map_or(preset.name.clone(), |typed| format!("{typed}_"));
                    let gun = if typed.is_some() { "" } else { gun_of(preset) };
                    let gun = if preset.name.starts_with(gun) {
                        ""
                    } else {
                        gun
                    };
                    let ink = if is_it { CHOSEN } else { ink };
                    both(on, area, (&name, gun), (ink, FAINT));
                }
                Spot::Save => both(on, area, ("+ Save this gun", ""), (ink, ink)),
                Spot::Rename => both(on, area, ("Rename", ""), (ink, ink)),
                Spot::Delete => {
                    let says = if bench.deletes { "Sure?" } else { "Delete" };
                    both(on, area, (says, ""), (ink, ink));
                }
                Spot::Build => self.build(bench, locker, (area, is_on_it), on),
            }
        }
    }

    fn build(
        &mut self,
        bench: &Gunbench,
        locker: &Locker,
        (area, is_on_it): (Area, bool),
        on: &mut Sketch,
    ) {
        let Some(plan) = &bench.plan else { return };
        let above = |up: f32| Area {
            y: area.y - up,
            high: LINE,
            ..LEFT
        };
        let have = format!("{} {MONEY}", locker.money);
        both(on, above(20.0), ("You have", &have), (FAINT, FAINT));
        let costs = format!("{} {MONEY}", plan.total);
        let ink = if plan.total > locker.money {
            WORSE
        } else {
            NAME
        };
        both(on, above(11.0), ("Costs", &costs), (PLAIN, ink));
        let is_listed = bench
            .parts
            .as_ref()
            .is_none_or(|p| p.chosen_place().is_none());
        let (says, ink) = match bench.says {
            Some(says) => (says, if says == "Built" { BETTER } else { WORSE }),
            None if plan.is_done() => ("Nothing to build", FAINT),
            None if !plan.problems.is_empty() => ("Cannot be built", WORSE),
            None if !is_listed => ("Build: see the list", CHOSEN),
            None => ("Build", CHOSEN),
        };
        let is_ready = plan.problems.is_empty() && !plan.is_done();
        let back = if is_on_it && is_ready { EDGE } else { LIT };
        self.boxes.fill(area, back);
        let x = area.x + (area.wide - small::width(says)) / 2.0;
        let ink = if back == EDGE { BACK } else { ink };
        small::write(on, (x.round(), area.y + 4.0), says, ink);
    }
}

/// What is bought, before anything is done, and beside it what is used and what comes off, unless that is
/// told apart from it.
fn below(bench: &Gunbench, area: Area, is_apart: bool, on: &mut Sketch) {
    let Some(plan) = &bench.plan else { return };
    let mut top = area;
    let mut next = |words: &str, ink: Color| {
        both(on, top, (words, ""), (ink, ink));
        top.y += small::LINE;
        top.high -= small::LINE;
    };
    if plan.is_done() {
        return next("Trying is free until you build", FAINT);
    }
    let more = plan.problems.len().saturating_sub(PROBLEMS);
    for problem in plan.problems.iter().take(PROBLEMS) {
        next(problem, WORSE);
    }
    if more > 0 {
        next(&format!("and {more} more"), WORSE);
    }
    let mut bought = Vec::new();
    for line in &plan.lines {
        let price = line.price.map(|price| format!("{price} {MONEY}"));
        bought.extend(price.map(|price| (line.name.clone(), price, NAME)));
    }
    let yours = yours(plan);
    // Half as wide, there is room for twice as many.
    let half = |right: f32| Area {
        x: top.x + right * (top.wide / 2.0).floor(),
        wide: (top.wide / 2.0).floor(),
        ..top
    };
    let room = (top.high / small::LINE) as usize - 1;
    let is_told = is_apart || yours.is_empty();
    if bought.is_empty() {
        return match is_told {
            true => column(on, top, "Nothing is bought", &[]),
            false => column(on, top, YOURS, &yours),
        };
    }
    if !is_told {
        column(on, half(0.0), "Bought", &bought);
        column(on, half(1.0), YOURS, &yours);
    } else if bought.len() > room {
        column(on, half(0.0), "Bought", &bought[..room]);
        column(on, half(1.0), "", &bought[room..]);
    } else {
        column(on, top, "Bought", &bought);
    }
}

/// What the player had goes on, and what comes off goes to the stash.
fn yours(plan: &super::Plan) -> Vec<Told> {
    let used = plan.lines.iter().filter(|line| line.price.is_none());
    let used = used.map(|line| (format!("+ {}", line.name), String::new(), BETTER));
    let off = plan.off.iter();
    let off = off.map(|off| (format!("- {off}"), String::new(), PLAIN));
    used.chain(off).collect()
}

/// A name, what is said behind it, and the colour of the name.
type Told = (String, String, Color);

/// A list below its name, and how many more there are if it is too long.
fn column(on: &mut Sketch, area: Area, name: &str, rows: &[Told]) {
    both(on, area, (name, ""), (FAINT, FAINT));
    let room = (area.high / small::LINE) as usize - 1;
    let seen = if rows.len() > room {
        room - 1
    } else {
        rows.len()
    };
    let line = |down: usize| Area {
        y: area.y + small::LINE * (down + 1) as f32,
        ..area
    };
    for (down, (name, note, ink)) in rows.iter().take(seen).enumerate() {
        both(on, line(down), (name, note), (*ink, FAINT));
    }
    if rows.len() > seen {
        let more = format!("and {} more", rows.len() - seen);
        both(on, line(seen), (&more, ""), (FAINT, FAINT));
    }
}
