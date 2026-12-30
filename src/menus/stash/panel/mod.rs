//! The panel with the details of a thing, beside the stash and the window of a gun: always in the same
//! place, and there until it is no longer wanted.

mod canvas;
mod sheet;
pub mod small;

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::Builder;

use anyhow::{Result, bail};
use backup_sim::stash::{Id, Stash};
use beam::{Color, Scene};

use self::canvas::Canvas;
pub use self::canvas::Sketch;
use self::sheet::{Against, Row, Sheet};
use self::small::LINE;
use super::details::Tone;
use super::drag::Subject;
use super::layout::{self, Area};
use super::lines::covers;
use super::parts::Parts;
use super::view::Words;
use crate::logging::events;
use crate::menus::boxes::Fill;
use crate::menus::radar::{Colors, Radar};
use crate::stage::Stage;
use crate::storage::stash::Locker;

const BACK: Color = Color::rgb(14, 19, 16);
const EDGE: Color = Color::rgb(168, 184, 152);
const NAME: Color = Color::rgb(232, 232, 212);
const PLAIN: Color = Color::rgb(184, 200, 168);
const FAINT: Color = Color::rgb(130, 146, 122);
const BETTER: Color = Color::rgb(112, 212, 120);
const WORSE: Color = Color::rgb(240, 112, 86);
/// As the outline of a gun that needs something else first.
const WAITS: Color = super::view::WAITS;
/// The shape of what is worn.
const OTHER: Color = Color::rgb(232, 168, 72);
const COLORS: Colors = Colors {
    grid: Color::rgb(46, 58, 49),
    fill: Color::rgb(52, 84, 58),
    edge: Color::rgb(120, 200, 128),
};

const WIDE: f32 = 104.0;
const TOP: f32 = 47.0;
const HIGH: f32 = 190.0;
/// From its edge to its words.
const INSET: f32 = 4.0;
/// Between what a number is of and the number.
const BETWEEN: f32 = 3.0;
/// In the window of a gun, from the top to the first words below its title.
const UNDER_TITLE: f32 = 15.0;
/// Between two things that it says.
const GAP: f32 = 4.0;
/// The diagram with the names of its axes, and from its middle to an end of one.
const DIAGRAM: f32 = 46.0;
const RADIUS: f32 = 16.0;
/// The same for a narrow column.
const SMALL_RADIUS: f32 = 10.0;
/// A column has room for the names of the axes only if it is this wide.
const NARROW: f32 = 78.0;
/// So many of the last numbers may be left out for it.
const LEFT_OUT: usize = 3;
const NOTHING: &str = "Point at something to see its details";

/// Where it is in a picture this wide: at its right edge.
pub fn area(width: f32) -> Area {
    Area {
        x: (width - WIDE - 2.0).round(),
        y: TOP,
        wide: WIDE,
        high: HIGH,
    }
}

/// Whether nothing that takes things is under it, however large the backpack is.
pub fn is_beside_all(area: Area) -> bool {
    let (left, _) = layout::grid(backup_sim::stash::Grid::Backpack);
    area.x >= left + f32::from(layout::LARGEST_PACK.wide) * layout::TILE
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum About {
    Thing(Subject, Against),
    /// A gun in its window, by itself.
    Gun(Id),
}

/// What is said is worked out from that, for lines so wide. The last is how everything would be with it
/// on the gun, if that is known already.
type Key = (About, f32, Stash, Option<Stash>);
/// And where it is, in a picture this wide.
type There = (Area, f32);

/// Works out what it says beside the game, as that takes longer than a frame has if the stash is full.
#[derive(Default)]
struct Asking {
    /// The last answer.
    known: Option<(Key, Option<Sheet>)>,
    /// What is worked out now. There is never more than one.
    now: Option<(Key, Receiver<Result<Option<Sheet>>>)>,
}

impl Asking {
    fn ask(&mut self, locker: &Locker, key: Key, in_raid: bool) -> Result<()> {
        if let Some((asked, answer)) = self.now.take() {
            match answer.try_recv() {
                Ok(sheet) => {
                    self.known = Some((asked, sheet?));
                }
                Err(TryRecvError::Empty) => self.now = Some((asked, answer)),
                Err(TryRecvError::Disconnected) => bail!("the details could not be worked out"),
            }
        }
        let is_known = self.known.as_ref().is_some_and(|(known, _)| *known == key);
        if is_known || self.now.is_some() {
            return Ok(());
        }
        let (tell, answer) = channel();
        let (locker, (about, room, _, then)) = (locker.clone(), key.clone());
        let work = Builder::new().name("details".into());
        work.spawn(move || {
            let sheet = match about {
                About::Thing(subject, against) => {
                    let then = then.as_ref();
                    Sheet::of(&locker, subject, (against, then), in_raid, room)
                }
                About::Gun(gun) => Sheet::of_gun(&locker, gun),
            };
            // Nobody may want it any more.
            let _ = tell.send(sheet);
        })?;
        self.now = Some((key, answer));
        Ok(())
    }

    fn sheet(&self) -> Option<&Sheet> {
        self.known.as_ref().and_then(|(_, sheet)| sheet.as_ref())
    }
}

pub struct Panel {
    canvas: Canvas,
    asking: Asking,
    /// The same for the gun in the window.
    gun: Asking,
    /// What is drawn there now, to make it only when that changes.
    drawn: Option<(Sketch, f32)>,
}

impl Panel {
    pub fn new(name: &str, scene: &Scene, stage: &Stage) -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(name, scene, stage)?,
            asking: Asking::default(),
            gun: Asking::default(),
            drawn: None,
        })
    }

    pub fn clear(&self) {
        self.canvas.show(false);
    }

    fn put(&mut self, sketch: Sketch, width: f32) -> Result<()> {
        let now = Some((sketch, width));
        if self.drawn != now {
            if let Some((sketch, width)) = &now {
                self.canvas.put(sketch, *width)?;
            }
            self.drawn = now;
        }
        self.canvas.show(true);
        Ok(())
    }

    /// Show it there. The words behind it go.
    pub fn show(
        &mut self,
        locker: &Locker,
        (subject, against): (Option<Subject>, Against),
        in_raid: bool,
        (area, width): There,
        words: &mut Vec<Words>,
    ) {
        words.retain(|words| !covers(area, words));
        let asked = subject.map_or(Ok(()), |subject| {
            let about = About::Thing(subject, against);
            let key = (about, WIDE - 2.0 * INSET, locker.stash.clone(), None);
            self.asking.ask(locker, key, in_raid)
        });
        // Until the first answer comes it is empty.
        let waits = Sheet::default();
        let sheet = subject.map(|_| self.asking.sheet().unwrap_or(&waits));
        let sketch = draw(sheet, area);
        warn(asked.and_then(|()| self.put(sketch, width)));
    }

    /// Only what somebody else has drawn.
    pub fn show_only(&mut self, sketch: Sketch, width: f32) {
        warn(self.put(sketch, width));
    }

    /// What is beside the gun in its window: its details, and what is chosen or pointed at.
    /// `sketch` is what there is in the middle. `then` is how everything would be with that on the gun.
    pub fn show_beside(
        &mut self,
        locker: &Locker,
        (parts, then): (&Parts, Option<&Stash>),
        in_raid: bool,
        width: f32,
        mut sketch: Sketch,
    ) {
        let told = parts.told();
        let right = parts.right();
        let left = parts.left();
        let gun = About::Gun(parts.gun);
        let key = |about, area: Area, then: Option<&Stash>| {
            let room = area.wide - 2.0 * INSET;
            (about, room, locker.stash.clone(), then.cloned())
        };
        warn(self.gun.ask(locker, key(gun, right, None), in_raid));
        if let Some(subject) = told {
            let about = About::Thing(subject, Some((parts.gun, parts.chosen_place())));
            let area = left.unwrap_or(right);
            warn(self.asking.ask(locker, key(about, area, then), in_raid));
        }
        // An answer about something else is not for this.
        let is_it =
            |(about, ..): &Key| matches!(about, About::Thing(subject, _) if Some(*subject) == told);
        let beside = self.asking.known.as_ref().filter(|(key, _)| is_it(key));
        let beside = beside.and_then(|(_, sheet)| sheet.as_ref());
        let inner = |area: Area| Area {
            y: area.y + UNDER_TITLE,
            high: area.high - UNDER_TITLE - 2.0,
            ..area
        };
        // Where there is no room for both, one takes the place of the other.
        let shared = beside.filter(|_| left.is_none() && !parts.is_wide());
        if let Some(sheet) = shared {
            write(&mut sketch, sheet, inner(right), Kind::Part);
        } else if let Some(sheet) = self.gun.sheet() {
            let then = beside.and_then(|sheet| sheet.then.clone());
            let sheet = Sheet {
                other: then
                    .filter(|then| sheet.shape.as_ref().is_some_and(|now| now.shares != *then)),
                ..sheet.clone()
            };
            write(&mut sketch, &sheet, inner(right), Kind::Gun);
        }
        let free = parts.free().filter(|_| !parts.is_on_the_bench());
        if let Some((sheet, area)) = self.gun.sheet().zip(free) {
            for (i, line) in small::lines(&sheet.about, area.wide - 2.0 * INSET)
                .iter()
                .enumerate()
            {
                let at = (area.x + INSET, area.y + i as f32 * LINE);
                small::write(&mut sketch, at, line, FAINT);
            }
        }
        if let Some((sheet, area)) = beside.zip(left) {
            write(&mut sketch, sheet, inner(area), Kind::Part);
        }
        warn(self.put(sketch, width));
    }
}

fn warn(done: Result<()>) {
    if let Err(error) = done {
        let error = format!("{error:#}");
        tracing::warn!(event = events::DETAILS_MISSING, error);
    }
}

fn color(tone: Tone) -> Color {
    match tone {
        Tone::Plain => PLAIN,
        Tone::Better => BETTER,
        Tone::Worse => WORSE,
    }
}

/// A line of the panel: words from the left, and others up to the right edge.
type Line = [Option<(String, Color)>; 2];

/// The lines that a row takes.
fn lines(row: &Row, room: f32) -> Vec<Line> {
    let plain = |words: &str, color| -> Vec<Line> {
        let lines = small::lines(words, room).into_iter();
        lines.map(move |line| [Some((line, color)), None]).collect()
    };
    match row {
        Row::Over(words) => plain(words, FAINT),
        Row::Waits(words) => plain(words, WAITS),
        Row::Words(words, tone) => plain(words, color(*tone)),
        Row::Number(what, value, tone) => {
            if small::width(what) + BETWEEN + small::width(value) <= room {
                let value = (value.clone(), color(*tone));
                return vec![[Some(((*what).into(), FAINT)), Some(value)]];
            }
            // A long one is below it.
            let values = small::lines(value, room).into_iter();
            let values = values.map(|value| [None, Some((value, color(*tone)))]);
            plain(what, FAINT).into_iter().chain(values).collect()
        }
    }
}

/// All of it. What there is no room for is left out, what matters least first.
fn draw(sheet: Option<&Sheet>, area: Area) -> Sketch {
    let mut on = Sketch::default();
    let grown = Area {
        x: area.x - 1.0,
        y: area.y - 1.0,
        wide: area.wide + 2.0,
        high: area.high + 2.0,
    };
    on.fill(grown, EDGE);
    on.fill(area, BACK);
    let (x, room) = (area.x + INSET, area.wide - 2.0 * INSET);
    let Some(sheet) = sheet else {
        for (i, line) in small::lines(NOTHING, room).iter().enumerate() {
            small::write(&mut on, (x, area.y + 4.0 + i as f32 * LINE), line, FAINT);
        }
        return on;
    };
    let foot = match sheet.has_picture {
        true => "Click: large    F: hide",
        false => "F: hide",
    };
    let end = area.y + area.high - LINE - 1.0;
    small::write(&mut on, (x, end), foot, FAINT);
    let inner = Area {
        y: area.y + 4.0,
        high: end - GAP - (area.y + 4.0),
        ..area
    };
    write(&mut on, sheet, inner, Kind::Whole);
    on
}

/// What of a sheet is wanted.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Whole,
    /// Beside a gun: without a diagram, as there is one of the gun.
    Part,
    /// Without its name, which is the title already.
    Gun,
}

/// Where the names of the axes begin: beside the diagram, but never out of the column.
fn names(radar: Radar, axes: &[&str], area: Area) -> Vec<(f32, f32)> {
    let places = axes.iter().zip(radar.names(axes.len(), 5.0));
    let places = places.map(|(name, (at, middle))| {
        let wide = small::width(name);
        let x = match at - radar.middle.0 {
            ..-5.0 => at - wide,
            5.0.. => at,
            _ => at - wide / 2.0,
        };
        let (first, last) = (area.x + INSET, area.x + area.wide - INSET - wide);
        (x.min(last).max(first), middle - 3.0)
    });
    places.collect()
}

fn write(on: &mut Sketch, sheet: &Sheet, area: Area, kind: Kind) {
    let (x, room) = (area.x + INSET, area.wide - 2.0 * INSET);
    let name = small::lines(&sheet.name, room).into_iter();
    let name = name.filter(|_| kind != Kind::Gun);
    let name = name.map(|line| [Some((line, NAME)), None]).collect();
    let mut left = area.high;
    // What is `kept` stays free for something else. Returns how much is left too.
    let mut fit = |rows: Vec<Vec<Line>>, kept: f32| {
        let mut lines = Vec::new();
        for row in rows {
            // Half of what a row says would be wrong.
            if (lines.len() + row.len()) as f32 * LINE + GAP + kept > left {
                break;
            }
            lines.extend(row);
        }
        if !lines.is_empty() {
            left -= lines.len() as f32 * LINE + GAP;
        }
        (lines, left)
    };
    let all = |rows: &[Row]| -> Vec<_> { rows.iter().map(|row| lines(row, room)).collect() };
    let (name, _) = fit(vec![name], 0.0);
    let (first, _) = fit(all(&sheet.first), 0.0);
    let (fits, free) = fit(all(&sheet.fits), 0.0);
    let rest = all(&sheet.rest);
    // The diagram, if only the last numbers have to go for it.
    let must = rest.len().saturating_sub(LEFT_OUT) as f32 * LINE + GAP;
    let shape = sheet.shape.as_ref().filter(|_| kind != Kind::Part);
    let has_shape = shape.is_some() && free >= must + DIAGRAM + GAP;
    let kept = if has_shape { DIAGRAM + GAP } else { 0.0 };
    let (rest, _) = fit(rest, kept);
    // That of the gun is below it.
    let about = if kind == Kind::Gun { "" } else { &sheet.about };
    let about = Row::Words(about.into(), Tone::Plain);
    let (about, _) = fit(vec![lines(&about, room)], kept);

    let mut y = area.y;
    let write = |on: &mut Sketch, y: &mut f32, lines: &[Line]| {
        for [from, to] in lines {
            if let Some((words, color)) = from {
                small::write(on, (x, *y), words, *color);
            }
            if let Some((words, color)) = to {
                small::write(on, (x + room - small::width(words), *y), words, *color);
            }
            *y += LINE;
        }
        if !lines.is_empty() {
            *y += GAP;
        }
    };
    write(on, &mut y, &name);
    write(on, &mut y, &first);
    write(on, &mut y, &fits);
    if let Some(shape) = shape.filter(|_| has_shape) {
        let radar = Radar {
            middle: ((area.x + area.wide / 2.0).round(), y + DIAGRAM / 2.0),
            radius: if room < NARROW - 2.0 * INSET {
                SMALL_RADIUS
            } else {
                RADIUS
            },
        };
        radar.draw(on, &shape.shares, COLORS);
        if let Some(shares) = &sheet.other {
            radar.outline(on, shares, OTHER);
            // Only where they differ both are seen.
            radar.outline(on, &shape.shares, COLORS.edge);
        }
        for (name, at) in shape.axes.iter().zip(names(radar, shape.axes, area)) {
            small::write(on, at, name, FAINT);
        }
        y += DIAGRAM + GAP;
    }
    write(on, &mut y, &rest);
    write(on, &mut y, &about);
}

#[cfg(test)]
mod tests;
