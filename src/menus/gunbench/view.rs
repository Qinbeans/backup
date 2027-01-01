use anyhow::Result;
use backup_sim::stash::Place;
use beam::{Color, Scene};

use super::lists::{List, Tone};
use super::placing::{self, Ghosts};
use super::plan::guns;
use super::{GUNS, Gunbench, INSET, LEFT, LINE, PRESETS, Spot, gun_of};
use crate::config::bindings::Bindings;
use crate::content::placeholders::looks;
use crate::content::traders::MONEY;
use crate::menus::boxes::{Area, Boxes, Fill};
use crate::menus::stash::Words;
use crate::menus::stash::inspect::{BACK, Closeup, EDGE, FAINT, NAME, PLAIN};
use crate::menus::stash::panel::{Panel, Sketch, small};
use crate::menus::stash::parts::Drawn;
use crate::stage::Stage;
use crate::storage::stash::Locker;

pub(super) const CHOSEN: Color = Color::rgb(255, 176, 72);
pub(super) const LIT: Color = Color::rgb(34, 44, 38);
/// Behind what the arrows are on.
pub(super) const KEYS: Color = Color::rgb(60, 76, 64);
pub(super) const BETTER: Color = Color::rgb(96, 196, 104);
pub(super) const WORSE: Color = Color::rgb(232, 96, 72);

/// Draws the bench: the gun in the same window as in the stash, and what is on its left.
pub struct View {
    boxes: Boxes,
    parts: Drawn,
    closeup: Closeup,
    ghosts: Ghosts,
    panel: Panel,
}

/// With a frame around it.
fn grown(area: Area) -> Area {
    Area {
        x: area.x - 1.0,
        y: area.y - 1.0,
        wide: area.wide + 2.0,
        high: area.high + 2.0,
    }
}

/// Words that begin on the left and others that end on the right of an area.
fn both(on: &mut Sketch, area: Area, (left, right): (&str, &str), (ink, other): (Color, Color)) {
    let between = if right.is_empty() { 0.0 } else { 3.0 };
    let room = area.wide - 2.0 * INSET - small::width(right) - between;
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
            boxes: Boxes::new(scene, 40),
            parts: Drawn::new(scene),
            closeup: Closeup::new("gunbench, closely", scene, stage)?,
            ghosts: Ghosts::new(scene, stage)?,
            panel: Panel::new("gunbench, details", scene, stage)?,
        })
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.parts.clear();
        self.closeup.clear();
        self.ghosts.clear();
        self.panel.clear();
    }

    /// Returns the words that go with it.
    pub fn show(
        &mut self,
        bench: &Gunbench,
        locker: &Locker,
        keys: &Bindings,
        pointer: (f32, f32),
        width: f32,
    ) -> Vec<Words> {
        self.clear();
        let mut words = Vec::new();
        let mut sketch = Sketch::default();
        let Some((parts, draft)) = bench.parts.as_ref().zip(bench.draft.as_ref()) else {
            self.left(bench, locker, pointer, &mut sketch);
            for list in bench.lists() {
                self.boxes.fill(grown(list.area), EDGE);
                self.list(&list, true, keys, &mut sketch);
            }
            if bench.design.is_none() {
                let area = Area {
                    x: LEFT.x + LEFT.wide + 3.0,
                    ..LEFT
                };
                both(&mut sketch, area, ("You have no gun", ""), (NAME, FAINT));
            }
            self.panel.show_only(sketch, width);
            return words;
        };
        let after = &draft.after;
        let closeup = &mut self.closeup;
        (sketch, _) = self
            .parts
            .show(after, parts, None, &[], pointer, closeup, &mut words);
        match bench.moved() {
            Some((wanted, Some(moved))) => {
                // Until that is made the gun is seen as it is.
                if self.ghosts.show(&wanted, parts, moved) {
                    self.closeup.clear();
                }
            }
            Some((wanted, None)) => self.ghosts.expect(&wanted),
            None => {}
        }
        for wanted in bench.soon() {
            self.ghosts.expect(&wanted);
        }
        match bench.placing.is_some() {
            true => placing::draw(bench, keys, pointer, &mut sketch),
            false => placing::offer(bench, keys, pointer, &mut sketch),
        }
        let beside = bench.beside();
        for list in bench.lists() {
            let is_beside = beside.is_some_and(|area| area.x == list.area.x);
            if let Some(area) = beside.filter(|_| is_beside) {
                self.boxes.fill(grown(area), EDGE);
                self.boxes.fill(area, BACK);
            }
            self.list(&list, is_beside, keys, &mut sketch);
        }
        self.left(bench, locker, pointer, &mut sketch);
        let tried = bench.tried.as_ref();
        let tried = tried.filter(|(subject, _)| parts.told() == Some(*subject));
        let then = tried.and_then(|(_, then)| then.as_ref());
        self.panel
            .show_beside(after, (parts, then), false, width, sketch);
        words
    }

    /// A list of what it takes. Where nothing else is around it, its names are lit.
    fn list(&mut self, list: &List, is_alone: bool, keys: &Bindings, on: &mut Sketch) {
        if is_alone {
            self.boxes.fill(list.area, BACK);
        }
        let bar = list.bar();
        let wide = bar.map_or(list.area.wide, |[groove, _]| groove.x - 1.0 - list.area.x);
        let seen = list.lines.iter().skip(list.top).take(list.seen());
        for (line, down) in seen.zip(0u8..) {
            let area = Area {
                y: list.area.y + small::LINE * f32::from(down),
                wide,
                high: small::LINE,
                ..list.area
            };
            let ink = match line.tone {
                Tone::Head | Tone::Hint => FAINT,
                Tone::Bought => NAME,
                Tone::Used => BETTER,
                Tone::Off => PLAIN,
                Tone::Problem => WORSE,
            };
            both(on, area, (&keys.fill(&line.words), &line.end), (ink, FAINT));
        }
        // The window of the gun is over all other boxes.
        for (area, color) in bar.into_iter().flatten().zip([LIT, EDGE]) {
            on.fill(area, color);
        }
    }

    /// The guns, the presets, and what it all costs.
    fn left(&mut self, bench: &Gunbench, locker: &Locker, pointer: (f32, f32), on: &mut Sketch) {
        self.boxes.fill(grown(LEFT), EDGE);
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
            let is_walked_on = bench.walks_on() == Some(spot);
            let is_on_it = area.holds(pointer) || is_walked_on;
            let ink = if is_on_it { NAME } else { PLAIN };
            if is_walked_on {
                self.boxes.fill(area, KEYS);
            }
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
                    if is_it && !is_walked_on {
                        self.boxes.fill(area, LIT);
                    }
                    let typed = bench.typed.as_ref().filter(|_| is_it);
                    let name = typed.map_or(preset.name.clone(), |typed| format!("{typed}_"));
                    // The name is there as a whole, and the gun if there is room for it.
                    let gun = gun_of(preset);
                    let room = area.wide - 2.0 * INSET - small::width(&name) - 6.0;
                    let is_said = typed.is_some() || preset.name.starts_with(gun);
                    let has_room = small::width(gun) <= room;
                    let gun = if is_said || !has_room { "" } else { gun };
                    let ink = if is_it { CHOSEN } else { ink };
                    match is_it && bench.deletes {
                        // The question is on the button, and here is what it is about.
                        true => both(on, area, (&name, "delete?"), (WORSE, WORSE)),
                        false => both(on, area, (&name, gun), (ink, FAINT)),
                    }
                }
                Spot::Save => both(on, area, ("+ Save this gun", ""), (ink, ink)),
                Spot::Rename if bench.is_typing() => {
                    let area = Area {
                        wide: LEFT.wide,
                        ..area
                    };
                    both(on, area, ("Enter: ok", "Esc: no"), (FAINT, FAINT));
                }
                Spot::Delete if bench.is_typing() => {}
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
        let back = match is_on_it {
            true if is_ready => EDGE,
            true => KEYS,
            false => LIT,
        };
        self.boxes.fill(area, back);
        let x = area.x + (area.wide - small::width(says)) / 2.0;
        let ink = if back == EDGE { BACK } else { ink };
        small::write(on, (x.round(), area.y + 4.0), says, ink);
    }
}
