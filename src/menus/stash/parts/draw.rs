//! Draws the window: its frame, the gun and the list below it. What is beside them are sheets.

use backup_sim::stash::{Id, Item, Place};
use beam::{Color, Scene};

use super::super::drag::{Held, Target};
use super::super::inspect::{BACK, Closeup, EDGE, FAINT, NAME, PLAIN};
use super::super::layout::Area;
use super::super::lines::covers;
use super::super::panel::{Sketch, small};
use super::super::view::{WAITS, Words};
use super::list::{self, From, Row};
use super::{INSET, Parts, ROW, TITLE};
use crate::menus::boxes::{Boxes, Fill};
use crate::menus::{fits, needs};
use crate::storage::stash::Locker;

const CHOSEN: Color = Color::rgb(255, 176, 72);
const LIT: Color = Color::rgb(34, 44, 38);
const BETTER: Color = Color::rgb(96, 196, 104);
const WORSE: Color = Color::rgb(232, 96, 72);
/// Behind what is wrong.
const WARNS: Color = Color::rgb(150, 44, 30);
const HOW: &str = "Click a part or a +";
const NOWHERE: &str = "It does not go on this";
const WAITS_FOR: &str = "Something else comes first";
/// Between a name and what is said behind it.
const GAP: f32 = 2.0;

pub struct Drawn {
    boxes: Boxes,
}

/// As much of some words as there is room for.
fn cut(words: &str, room: f32) -> String {
    if small::width(words) <= room {
        return words.into();
    }
    let ends = words.char_indices().map(|(at, _)| &words[..at]).rev();
    let some = ends.map(|some| format!("{}..", some.trim_end_matches([' ', ','])));
    let mut some = some.filter(|some| small::width(some) <= room);
    some.next().unwrap_or_default()
}

/// A name without what the place says already, if there is no room for all of it: a long barrel is
/// one as well without that word.
pub(super) fn short(name: &str, place: &str, room: f32) -> String {
    let less = name
        .replacen(&format!(" {}", place.to_lowercase()), "", 1)
        .replace(',', "");
    match small::width(name) > room {
        true => cut(&less, room),
        false => name.into(),
    }
}

/// What is said behind a part, in as many words as there is room for.
pub(super) fn note(locker: &Locker, row: &Row, place: &str, room: f32) -> String {
    // Magazines are told apart by that.
    let rounds = |id: Id| {
        let item = locker.stash.get(id).map(|packed| &packed.item);
        let item = item.filter(|item| locker.catalogue.most(item).is_some());
        item.map_or_else(String::new, |item| item.count.to_string())
    };
    let note = match &row.from {
        From::There(id) => format!("{} now", rounds(*id)),
        From::Yours(_, Some(on)) => match format!("on {on}") {
            on if small::width(&row.name) + GAP + small::width(&on) <= room => on,
            _ => "on a gun".into(),
        },
        From::Yours(id, None) => match (rounds(*id), row.many) {
            (rounds, many) if many > 1 && !rounds.is_empty() => format!("{rounds} x{many}"),
            (rounds, _) => rounds,
        },
        From::Trader(_, price, _) => {
            let whole = format!("{price} CR");
            match short(&row.name, place, room - small::width(&whole) - GAP).ends_with("..") {
                true => price.to_string(),
                false => whole,
            }
        }
        From::Folded(_) => ">".into(),
    };
    note.trim_start().into()
}

/// What can be done at a place as long as nothing in the list is chosen.
fn hint(locker: &Locker, parts: &Parts, at: u8) -> &'static str {
    let there = match parts.rows.first().map(|row| &row.from) {
        Some(From::There(id)) => locker.stash.get(*id),
        _ => None,
    };
    let all = &locker.catalogue;
    let folds = |item: &Item| all.kind(item).is_some_and(|kind| kind.folds);
    let is_yours = |row: &Row| matches!(row.from, From::Yours(..));
    match (parts.name_of(at), there) {
        _ if parts.shape.is_bench => "Click one to try it",
        // What is done with rounds is in the list that a right click opens.
        ("Magazine", Some(there)) if all.most(&there.item).is_some() => {
            "Right click it: its rounds"
        }
        ("Magazine" | "Barrel", _) => "Right click the gun: rounds",
        (_, Some(there)) if folds(&there.item) => "Right click it: fold it",
        _ if parts.rows.iter().any(is_yours) => "Click one twice to fit it",
        _ => "",
    }
}

impl Drawn {
    pub fn new(scene: &Scene) -> Self {
        Self {
            boxes: Boxes::new(scene, 20),
        }
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
    }

    /// One frame around all columns, and a title over them.
    fn frame(&mut self, parts: &Parts) {
        let areas = parts.areas();
        for area in &areas {
            let grown = Area {
                x: area.x - 1.0,
                y: area.y - 1.0,
                wide: area.wide + 2.0,
                high: area.high + 2.0,
            };
            self.boxes.fill(grown, EDGE);
        }
        for area in &areas {
            self.boxes.fill(*area, BACK);
        }
        for area in &areas {
            self.boxes.fill(
                Area {
                    high: TITLE,
                    ..*area
                },
                LIT,
            );
        }
        // A thin line between two of them.
        for pair in areas.windows(2) {
            let line = Area {
                x: pair[1].x,
                y: pair[1].y + TITLE,
                wide: 1.0,
                high: pair[0].high.min(pair[1].high) - TITLE,
            };
            self.boxes.fill(line, LIT);
        }
    }

    /// The window over the tiles. `words` are all that there are, and those behind it go. `off` are the
    /// parts that have to come off first for what is held, pointed at or was refused. Returns the
    /// small words in the middle, and whether the gun is seen already.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        locker: &Locker,
        parts: &Parts,
        held: Option<&Held>,
        off: &[Id],
        pointer: (f32, f32),
        closeup: &mut Closeup,
        words: &mut Vec<Words>,
    ) -> (Sketch, bool) {
        self.clear();
        for area in parts.areas() {
            words.retain(|words| !covers(area, words));
        }
        let mut on = Sketch::default();
        let mut write = |text: &str, x: f32, y: f32, color| {
            words.push(Words {
                words: text.into(),
                at: (x.round(), y.round()),
                color,
            });
        };
        self.frame(parts);
        let area = parts.middle();
        let x = area.x + INSET;
        let room = parts.room();
        let cross = parts.cross();
        let is_on_it = cross.holds(pointer);
        let ink = if is_on_it { CHOSEN } else { EDGE };
        if !parts.shape.is_bench {
            write("x", cross.x + 3.0, cross.y, ink);
        }

        let is_inside = parts.holds(pointer);
        let held = held.and_then(|held| Some((held, &locker.stash.get(held.id)?.item)));
        let takes = |at: u8| {
            let (held, item) = held?;
            let (stash, all) = (&locker.stash, &locker.catalogue);
            let answer = stash.takes_at(parts.gun, at, item, Some(held.id), all);
            fits::goes_now(answer.map(|()| at))
        };
        let pointed = match held {
            Some(_) => parts.dropped_on(pointer, |at| takes(at).is_some()),
            None => parts.pointed(pointer),
        };
        let pointed = pointed.filter(|_| is_inside && !parts.is_closely);
        // The colour of a place: of what is pointed at or chosen, or of those that what is held
        // goes to, now or once something else was done. Others have none.
        let color_of = |at: u8| {
            let is_pointed = pointed == Some(at);
            match held {
                Some(_) => takes(at).map(|goes| match goes {
                    _ if is_pointed => CHOSEN,
                    true => BETTER,
                    false => WAITS,
                }),
                None if is_pointed => Some(NAME),
                None => (parts.at == Some(at)).then_some(CHOSEN),
            }
        };
        // Whether there is a place for it, and whether it can go there now.
        let goes = parts.places.iter().filter_map(|spot| takes(spot.at)).max();
        let is_off = |spot: &list::Spot| spot.part.is_some_and(|part| off.contains(&part));
        let lit = parts.places.iter().filter(|spot| spot.part.is_some());
        let lit = lit.filter_map(|spot| {
            let color = if is_off(spot) {
                Some(WAITS)
            } else {
                color_of(spot.at)
            };
            Some((spot.place.clone(), color?))
        });
        let lit: Vec<_> = lit.collect();
        let shown = (parts.whose.as_ref(), lit.as_slice());
        let (name, is_seen) =
            closeup.show_in(locker, parts.gun, &parts.turning, room, parts.width, shown);
        write(&name, x, area.y + 1.0, NAME);
        if parts.is_closely {
            return (on, is_seen);
        }
        // Words are over the model, and boxes are not.
        for (at, (x, y)) in parts.marks() {
            let Some(spot) = parts.places.iter().find(|spot| spot.at == at) else {
                continue;
            };
            let is_there = match held {
                _ if is_off(spot) => true,
                Some(_) => takes(at).is_some(),
                None => parts.is_shown(at, pointer),
            };
            if !is_there {
                continue;
            }
            let color = match color_of(at) {
                _ if is_off(spot) => WAITS,
                Some(color) if held.is_some() || spot.part.is_some() => color,
                Some(_) => CHOSEN,
                None if spot.waits.is_some() => FAINT,
                None => NAME,
            };
            match spot.part {
                // One alone is too small to be seen.
                Some(_) => {
                    for (right, down) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        write(".", x - 2.0 + right, y - 8.0 + down, color);
                    }
                }
                None => write("+", x - 3.0, y - 5.0, color),
            }
        }
        let at = match held.and_then(|(held, _)| held.over) {
            Some((Target::Place(Place::Fitted { at, .. }), _)) => Some(at),
            _ if held.is_some() => None,
            _ => pointed.or(parts.at),
        };
        let (line, color) = match at {
            Some(at) => {
                let spot = parts.places.iter().find(|spot| spot.at == at);
                let part = spot.and_then(|spot| locker.stash.get(spot.part?));
                let part = part.map_or("nothing on it".into(), |part| locker.named(&part.item));
                // Which one it is stands in the list already.
                let line = match parts.has_list() && parts.at == Some(at) {
                    true => parts.name_of(at).into(),
                    false => format!("{}: {part}", parts.name_of(at)),
                };
                match spot.and_then(|spot| spot.waits.as_ref()) {
                    Some(first) if held.is_none() && !parts.shape.is_bench => {
                        (format!("{}: needs {first}", parts.name_of(at)), WAITS)
                    }
                    _ => (line, CHOSEN),
                }
            }
            None if held.is_some() => match goes {
                None => (NOWHERE.into(), WORSE),
                Some(true) => ("Let go on it to fit it".into(), BETTER),
                Some(false) => (WAITS_FOR.into(), WAITS),
            },
            None => (HOW.into(), FAINT),
        };
        let below = parts.line(0).y - ROW + 1.0;
        let mut room = area.wide - 2.0 * INSET;
        if parts.has_list() && parts.rows.len() > parts.shape.seen {
            let last = (parts.top + parts.shape.seen).min(parts.rows.len());
            let many = format!("{}-{last} of {}", parts.top + 1, parts.rows.len());
            let wide = small::width(&many);
            small::write(&mut on, (x + room - wide, below), &many, FAINT);
            room -= wide + GAP;
        }
        small::write(&mut on, (x, below), &cut(&line, room), color);
        if let Some(warns) = parts.warns.as_ref().filter(|_| held.is_none()) {
            // Between the gun and the words under it.
            let plate = Area {
                x,
                y: below - small::LINE - 4.0,
                wide: small::width(warns) + 4.0,
                high: small::LINE + 1.0,
            };
            on.fill(plate, WARNS);
            small::write(&mut on, (x + 2.0, plate.y + 1.0), warns, NAME);
        }
        if parts.has_list() {
            self.list(locker, parts, pointer, &mut on);
        }
        (on, is_seen)
    }

    fn list(&mut self, locker: &Locker, parts: &Parts, pointer: (f32, f32), on: &mut Sketch) {
        let Some(at) = parts.at else { return };
        let area = parts.middle();
        let (x, right) = (area.x + INSET, area.x + area.wide - INSET);
        let rows = &parts.rows;
        if rows.is_empty() && parts.known.is_some() {
            let at = (x, parts.line(0).y + 1.0);
            small::write(on, at, "You have nothing for it", FAINT);
        }
        let bar = parts.bar();
        let end = parts.end();
        for (down, i) in (parts.top..rows.len()).take(parts.shape.seen).enumerate() {
            let (row, line) = (&rows[i], parts.line(down));
            let line = Area {
                wide: bar.map_or(line.wide, |[groove, _]| groove.x - 1.0 - line.x),
                ..line
            };
            let is_chosen = parts.row == Some(i);
            if is_chosen {
                self.boxes.fill(line, LIT);
            }
            let is_sold = |row: &Row| matches!(row.from, From::Trader(..) | From::Folded(_));
            if is_sold(row) && (i == 0 || !is_sold(&rows[i - 1])) {
                // What is not theirs yet is apart from what is.
                let between = Area {
                    x,
                    wide: end - x,
                    high: 1.0,
                    ..line
                };
                self.boxes.fill(between, FAINT);
            }
            let ink = match row.from {
                _ if is_chosen => CHOSEN,
                _ if row.why.is_some() => FAINT,
                From::Folded(_) => PLAIN,
                From::Trader(..) => PLAIN,
                _ => NAME,
            };
            let place = parts.name_of(at);
            let note = note(locker, row, place, end - x);
            let from = end - small::width(&note);
            let name = short(&row.name, place, from - x - GAP);
            small::write(on, (x, line.y + 2.0), &name, ink);
            let ink = if is_chosen { CHOSEN } else { FAINT };
            small::write(on, (from, line.y + 2.0), &note, ink);
        }
        for (area, color) in bar.into_iter().flatten().zip([LIT, EDGE]) {
            self.boxes.fill(area, color);
        }
        let mut y = parts.line(parts.shape.seen).y + 3.0;
        let mut below = |on: &mut Sketch, words: &str, color, most: usize| {
            for line in small::lines(words, right - x).iter().take(most) {
                small::write(on, (x, y), line, color);
                y += small::LINE;
            }
        };
        let under = (0..parts.shape.seen).find(|down| parts.line(*down).holds(pointer));
        let under = under.and_then(|down| rows.get(down + parts.top));
        let under = under.filter(|row| parts.shape.is_bench && !matches!(row.from, From::There(_)));
        let chosen = under.or(parts.chosen().filter(|_| !parts.shape.is_bench));
        let Some(row) = chosen else {
            let spot = parts.places.iter().find(|spot| spot.at == at);
            let waits = spot.and_then(|spot| spot.waits.as_ref());
            if parts.shape.is_bench && waits.is_some() {
                return below(on, "Click one: what it needs goes on with it", FAINT, 2);
            }
            if let Some(waits) = waits {
                return below(on, &format!("First put on {waits}"), WAITS, 3);
            }
            let mut off = String::new();
            if let Some(id) = parts.taken_off() {
                let button = parts.button();
                let is_on_it = button.holds(pointer);
                self.boxes.fill(button, if is_on_it { EDGE } else { LIT });
                below(on, "Take it off", if is_on_it { BACK } else { CHOSEN }, 1);
                let with = locker.stash.comes_off_with(id, &locker.catalogue);
                off = needs::comes_off(locker, &with).unwrap_or_default();
            }
            return match off.is_empty() {
                true => below(on, hint(locker, parts, at), FAINT, 2),
                false => below(on, &off, WORSE, 2),
            };
        };
        if let Some(why) = &row.why {
            below(on, why, WORSE, 2);
        } else if let Some(also) = &row.also {
            below(on, also, WAITS, 3);
        } else {
            let off = list::comes_off(locker, row, parts.gun, at);
            let off = needs::comes_off(locker, &off).unwrap_or_default();
            below(on, &off, WORSE, 2);
        }
        let foot = match &row.from {
            _ if parts.shape.is_bench => String::new(),
            // What is not theirs says so before anything else.
            From::Trader(trader, ..) => format!("Sold in Terminal: {trader}"),
            From::Folded(_) => "Enter: show them".into(),
            _ if row.why.is_some() => String::new(),
            From::There(_) => "Again: take it off".into(),
            From::Yours(..) => "Again: fit it".into(),
        };
        below(on, &foot, EDGE, if row.why.is_some() { 1 } else { 2 });
    }
}
