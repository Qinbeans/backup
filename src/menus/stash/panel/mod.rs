//! The panel with the details of a thing, beside the stash and the window of a gun: always in the same
//! place, and there until it is no longer wanted.

mod canvas;
mod sheet;
mod small;

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::Builder;

use anyhow::{Result, bail};
use backup_sim::stash::Stash;
use beam::{Color, Scene};

use self::canvas::{Canvas, Sketch};
use self::sheet::{Against, Row, Sheet};
use self::small::LINE;
use super::details::Tone;
use super::drag::Subject;
use super::layout::{self, Area};
use super::lines::covers;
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
/// How high it is on the free wall, beside the window of a gun, where the slot for the hands stays
/// free below it, and over the stash, where a body is seen below that in a raid.
const HIGH: f32 = 190.0;
const HIGH_BESIDE: f32 = 153.0;
const HIGH_NARROW: f32 = 118.0;
/// From its edge to its words.
const INSET: f32 = 4.0;
/// Between what a number is of and the number.
const BETWEEN: f32 = 5.0;
/// Between two things that it says.
const GAP: f32 = 4.0;
/// The diagram with the names of its axes, and from its middle to an end of one.
const DIAGRAM: f32 = 46.0;
const RADIUS: f32 = 16.0;
/// So many of the last numbers may be left out for it.
const LEFT_OUT: usize = 3;
const NOTHING: &str = "Point at something to see its details";

/// Where it is in a picture this wide: at its right edge, or else beside the window of a gun, on its left
/// if there is room, as that is over what is worn and not over the stash.
pub fn area(width: f32, window: Option<Area>) -> Area {
    let stash = layout::window();
    let stash = stash.x + stash.wide;
    let (x, high) = match window {
        None => (width - WIDE - 2.0, HIGH),
        Some(window) => {
            let (left, right) = (window.x - WIDE - 2.0, window.x + window.wide + 2.0);
            if left > stash {
                (left, HIGH_BESIDE)
            } else if right + WIDE + 2.0 <= width {
                (right, HIGH_BESIDE)
            } else {
                (left.min(stash - WIDE).max(2.0), HIGH_NARROW)
            }
        }
    };
    Area {
        x: x.round(),
        y: TOP,
        wide: WIDE,
        high,
    }
}

/// Whether nothing that takes things is under it, however large the backpack is.
pub fn is_beside_all(area: Area) -> bool {
    let (left, _) = layout::grid(backup_sim::stash::Grid::Backpack);
    area.x >= left + f32::from(layout::LARGEST_PACK.wide) * layout::TILE
}

/// What it says is worked out from that.
type Key = (Subject, Against, Stash);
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
    /// Whether there is another answer than before.
    fn ask(&mut self, locker: &Locker, key: Key, in_raid: bool) -> Result<bool> {
        let mut is_new = false;
        if let Some((asked, answer)) = self.now.take() {
            match answer.try_recv() {
                Ok(sheet) => {
                    self.known = Some((asked, sheet?));
                    is_new = true;
                }
                Err(TryRecvError::Empty) => self.now = Some((asked, answer)),
                Err(TryRecvError::Disconnected) => bail!("the details could not be worked out"),
            }
        }
        let is_known = self.known.as_ref().is_some_and(|(known, _)| *known == key);
        if is_known || self.now.is_some() {
            return Ok(is_new);
        }
        let (tell, answer) = channel();
        let (locker, (subject, against, _)) = (locker.clone(), key.clone());
        let work = Builder::new().name("details".into());
        work.spawn(move || {
            let room = WIDE - 2.0 * INSET;
            // Nobody may want it any more.
            let _ = tell.send(Sheet::of(&locker, subject, against, in_raid, room));
        })?;
        self.now = Some((key, answer));
        Ok(is_new)
    }

    fn sheet(&self) -> Option<&Sheet> {
        self.known.as_ref().and_then(|(_, sheet)| sheet.as_ref())
    }
}

pub struct Panel {
    canvas: Canvas,
    asking: Asking,
    /// Where it was drawn last, and whether it was about something.
    drawn: Option<(There, bool)>,
}

impl Panel {
    pub fn new(name: &str, scene: &Scene, stage: &Stage) -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(name, scene, stage)?,
            asking: Asking::default(),
            drawn: None,
        })
    }

    pub fn clear(&self) {
        self.canvas.show(false);
    }

    /// Show it there. The words behind it go.
    pub fn show(
        &mut self,
        locker: &Locker,
        (subject, against): (Option<Subject>, Against),
        in_raid: bool,
        there: There,
        words: &mut Vec<Words>,
    ) {
        words.retain(|words| !covers(there.0, words));
        if let Err(error) = self.renew(locker, subject, against, in_raid, there) {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, error);
        }
        self.canvas.show(true);
    }

    fn renew(
        &mut self,
        locker: &Locker,
        subject: Option<Subject>,
        against: Against,
        in_raid: bool,
        there: There,
    ) -> Result<()> {
        let is_new = match subject {
            Some(subject) => {
                let key = (subject, against, locker.stash.clone());
                self.asking.ask(locker, key, in_raid)?
            }
            None => false,
        };
        let now = Some((there, subject.is_some()));
        if is_new || self.drawn != now {
            // Until the first answer comes it is empty.
            let waits = Sheet::default();
            let sheet = subject.map(|_| self.asking.sheet().unwrap_or(&waits));
            self.canvas.put(&draw(sheet, there.0), there.1)?;
            self.drawn = now;
        }
        Ok(())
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

    let name = small::lines(&sheet.name, room).into_iter();
    let name = name.map(|line| [Some((line, NAME)), None]).collect();
    let mut left = end - GAP - (area.y + 4.0);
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
    let has_shape = sheet.shape.is_some() && free >= must + DIAGRAM + GAP;
    let kept = if has_shape { DIAGRAM + GAP } else { 0.0 };
    let (rest, _) = fit(rest, kept);
    let about = Row::Words(sheet.about.clone(), Tone::Plain);
    let (about, _) = fit(vec![lines(&about, room)], kept);

    let mut y = area.y + 4.0;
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
    write(&mut on, &mut y, &name);
    write(&mut on, &mut y, &first);
    write(&mut on, &mut y, &fits);
    if let Some(shape) = sheet.shape.as_ref().filter(|_| has_shape) {
        let radar = Radar {
            middle: ((area.x + area.wide / 2.0).round(), y + DIAGRAM / 2.0),
            radius: RADIUS,
        };
        radar.draw(&mut on, &shape.shares, COLORS);
        if let Some(shares) = &sheet.other {
            radar.outline(&mut on, shares, OTHER);
        }
        for (name, (at, middle)) in shape.axes.iter().zip(radar.names(shape.axes.len(), 5.0)) {
            let wide = small::width(name);
            let x = match at - radar.middle.0 {
                ..-5.0 => at - wide,
                5.0.. => at,
                _ => at - wide / 2.0,
            };
            small::write(&mut on, (x, middle - 3.0), name, FAINT);
        }
        y += DIAGRAM + GAP;
    }
    write(&mut on, &mut y, &rest);
    write(&mut on, &mut y, &about);
    on
}

#[cfg(test)]
mod tests;
