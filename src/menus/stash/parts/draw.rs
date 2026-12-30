//! Draws the window.

use anyhow::Result;
use backup_sim::stash::{Id, Item, Place};
use beam::{Color, Scene};

use super::super::details::Tone;
use super::super::drag::{Held, Target};
use super::super::inspect::{Closeup, EDGE, FAINT, NAME, PLAIN, frame};
use super::super::layout::Area;
use super::super::lines::{covers, lines};
use super::super::view::{WAITS, Words};
use super::compare::{self, Change};
use super::list::{self, From, Row};
use super::{LETTER, LINES, Parts, ROW, SEEN, TITLE};
use crate::menus::boxes::Boxes;
use crate::menus::{fits, needs};
use crate::storage::stash::Locker;

const CHOSEN: Color = Color::rgb(255, 176, 72);
const LIT: Color = Color::rgb(34, 44, 38);
const BETTER: Color = Color::rgb(96, 196, 104);
const WORSE: Color = Color::rgb(232, 96, 72);
const HOW: &str = "Click a part or a +";
const NOWHERE: &str = "It does not go on this";
const WAITS_FOR: &str = "Something else comes first";

/// What the changes were worked out from.
type Key = (Id, u8, String, Vec<Item>);

pub struct Drawn {
    boxes: Boxes,
    changes: Option<(Key, Vec<Change>)>,
}

/// As much of some words as there is room for.
fn cut(words: &str, wide: f32) -> String {
    let most = (wide / LETTER) as usize;
    if words.chars().count() <= most {
        return words.into();
    }
    let some: String = words.chars().take(most.saturating_sub(2)).collect();
    format!("{}..", some.trim_end_matches([' ', ',']))
}

/// The number before and after, without what stays the same behind both.
fn said(change: &Change) -> String {
    format!("{} {}", change.what, change.values())
}

fn color(tone: Tone) -> Color {
    match tone {
        Tone::Plain => PLAIN,
        Tone::Better => BETTER,
        Tone::Worse => WORSE,
    }
}

/// What is said behind a part.
fn note(locker: &Locker, row: &Row) -> String {
    // Magazines are told apart by that.
    let rounds = |id: Id| {
        let item = locker.stash.get(id).map(|packed| &packed.item);
        let item = item.filter(|item| locker.catalogue.most(item).is_some());
        item.map_or_else(String::new, |item| item.count.to_string())
    };
    let note = match &row.from {
        From::There(id) => format!("{}  now", rounds(*id)),
        From::Yours(_, Some(on)) => format!("on {on}"),
        From::Yours(id, None) => match (rounds(*id), row.many) {
            (rounds, many) if many > 1 && !rounds.is_empty() => format!("{rounds}  x{many}"),
            (rounds, _) => rounds,
        },
        From::Trader(_, price, _) => format!("costs {price}"),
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
    match (parts.name_of(at), there) {
        // What is done with rounds is in the list that a right click opens.
        ("Magazine", Some(there)) if all.most(&there.item).is_some() => {
            "Right click it: its rounds"
        }
        ("Magazine" | "Barrel", _) => "Right click the gun: rounds",
        (_, Some(there)) if folds(&there.item) => "Right click it: fold it",
        _ if parts
            .rows
            .iter()
            .any(|row| matches!(row.from, From::Yours(..))) =>
        {
            "Click one twice to fit it"
        }
        _ => "",
    }
}

impl Drawn {
    pub fn new(scene: &Scene) -> Self {
        Self {
            boxes: Boxes::new(scene, 10),
            changes: None,
        }
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
    }

    fn changes(&mut self, locker: &Locker, gun: Id, at: u8, row: &Row) -> Result<&[Change]> {
        let things = locker.stash.things().map(|(_, packed)| packed.item.clone());
        let item = match row.from {
            From::There(_) => None,
            From::Yours(id, _) => locker.stash.get(id).map(|packed| packed.item.clone()),
            From::Trader(..) => Some(locker.catalogue.new_item(&row.kind)),
            From::Folded(_) => None,
        };
        let what = item.as_ref().map(|item| format!("{item:?}"));
        let key = (gun, at, what.unwrap_or_default(), things.collect());
        if self.changes.as_ref().is_none_or(|(seen, _)| *seen != key) {
            let changes = compare::changes(locker, gun, at, item.as_ref())?;
            self.changes = Some((key, changes));
        }
        Ok(self.changes.as_ref().map_or(&[], |(_, changes)| changes))
    }

    /// The window over the tiles. `words` are all that there are, and those behind it go. `off` are the
    /// parts that have to come off first for what is held, pointed at or was refused, and `why` is
    /// what stands below the tiles when something was refused, and moves up here if it is short.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        locker: &Locker,
        parts: &Parts,
        held: Option<&Held>,
        off: &[Id],
        why: Option<&str>,
        pointer: (f32, f32),
        closeup: &mut Closeup,
        words: &mut Vec<Words>,
    ) {
        self.clear();
        let area = parts.area();
        words.retain(|words| !covers(area, words));
        let is_short = |why: &&str| why.len() as f32 * LETTER <= area.wide - 10.0;
        let here = why.filter(is_short);
        words.retain(|words| here != Some(words.words.as_str()));
        let mut write = |text: &str, x: f32, y: f32, color| {
            words.push(Words {
                words: text.into(),
                at: (x.round(), y.round()),
                color,
            });
        };
        frame(&mut self.boxes, area);
        let title = Area {
            high: TITLE,
            ..area
        };
        self.boxes.fill(title, LIT);
        let x = area.x + 5.0;
        let room = parts.room();
        let cross = parts.cross();
        let is_on_it = cross.holds(pointer);
        let ink = if is_on_it { CHOSEN } else { EDGE };
        write("x", cross.x + 3.0, cross.y, ink);

        let is_inside = area.holds(pointer);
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
        let pointed = pointed.filter(|_| is_inside);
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
        let name = closeup.show_in(locker, parts.gun, &parts.turning, room, parts.width, shown);
        write(&name, x, area.y + 1.0, NAME);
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
        let below = room.y + room.high;
        let at = match held.and_then(|(held, _)| held.over) {
            Some((Target::Place(Place::Fitted { at, .. }), _)) => Some(at),
            _ if held.is_some() => None,
            _ => pointed.or(parts.at),
        };
        let (line, color) = match at {
            _ if why.is_some() => (here.unwrap_or_default().into(), WORSE),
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
                    Some(first) if held.is_none() => {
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
        write(&cut(&line, area.wide - 10.0), x, below, color);
        if parts.has_list() {
            self.list(locker, parts, pointer, words);
        }
    }

    fn list(
        &mut self,
        locker: &Locker,
        parts: &Parts,
        pointer: (f32, f32),
        words: &mut Vec<Words>,
    ) {
        let Some(at) = parts.at else { return };
        let area = parts.area();
        let (x, right) = (area.x + 5.0, area.x + area.wide - 5.0);
        let mut write = |text: &str, x: f32, y: f32, color| {
            words.push(Words {
                words: text.into(),
                at: (x.round(), y.round()),
                color,
            });
        };
        let rows = &parts.rows;
        if rows.is_empty() && parts.known.is_some() {
            write("You have nothing for it", x, parts.line(0).y, FAINT);
        }
        if rows.len() > SEEN {
            let last = (parts.top + SEEN).min(rows.len());
            let many = format!("{}-{last} of {}", parts.top + 1, rows.len());
            let wide = many.len() as f32 * LETTER;
            write(&many, right - wide, parts.line(0).y - ROW, FAINT);
        }
        let bar = parts.bar();
        let end = right;
        // The notes end before the bar.
        let right = bar.map_or(right, |[groove, _]| groove.x - 3.0);
        for (down, i) in (parts.top..rows.len()).take(SEEN).enumerate() {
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
                    wide: right - x,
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
            let note = note(locker, row);
            let from = right - note.len() as f32 * LETTER;
            write(&cut(&row.name, from - x - 3.0), x, line.y, ink);
            write(&note, from, line.y, if is_chosen { CHOSEN } else { FAINT });
        }
        for (area, color) in bar.into_iter().flatten().zip([LIT, EDGE]) {
            self.boxes.fill(area, color);
        }
        let right = end;
        let first = parts.line(SEEN).y + 2.0;
        let Some(row) = parts.chosen() else {
            if let Some(id) = parts.taken_off() {
                let button = parts.button();
                let is_on_it = button.holds(pointer);
                self.boxes.fill(button, if is_on_it { EDGE } else { LIT });
                write("Take it off", x, button.y, CHOSEN);
                let off = locker.stash.comes_off_with(id, &locker.catalogue);
                let off = needs::comes_off(locker, &off).unwrap_or_default();
                let off = lines(&off, right - x);
                for (i, line) in off.iter().take(LINES - 1).enumerate() {
                    write(line, x, first + (i + 1) as f32 * ROW, WORSE);
                }
            }
            let spot = parts.places.iter().find(|spot| spot.at == at);
            if let Some(waits) = spot.and_then(|spot| spot.waits.as_ref()) {
                let words = lines(&format!("First put on {waits}"), right - x);
                for (i, line) in words.iter().take(LINES).enumerate() {
                    write(line, x, first + i as f32 * ROW, WAITS);
                }
                return;
            }
            write(
                hint(locker, parts, at),
                x,
                first + LINES as f32 * ROW,
                FAINT,
            );
            return;
        };
        let mut below: Vec<(String, Color)> = Vec::new();
        let wide = right - x;
        if let From::Folded(_) = row.from {
        } else if let Some(why) = &row.why {
            below.extend(lines(why, wide).into_iter().map(|line| (line, WORSE)));
        } else {
            let off = list::comes_off(locker, row, parts.gun, at);
            let off = needs::comes_off(locker, &off).unwrap_or_default();
            below.extend(lines(&off, wide).into_iter().map(|line| (line, WORSE)));
            let changes = match parts.is_told_beside {
                true => Ok(&[][..]),
                false => self.changes(locker, parts.gun, at, row),
            };
            let mut changes: Vec<_> = changes.unwrap_or_default().iter().collect();
            // What is better or worse matters more than what is only different.
            changes.sort_by_key(|change| change.tone == Tone::Plain);
            below.extend(
                changes
                    .iter()
                    .map(|change| (said(change), color(change.tone))),
            );
            if below.is_empty() && !parts.is_told_beside {
                below.push(("Changes no number".into(), PLAIN));
            }
        }
        for (i, (line, color)) in below.iter().take(LINES).enumerate() {
            write(&cut(line, wide), x, first + i as f32 * ROW, *color);
        }
        let key = match parts.is_told_beside {
            true => "",
            false => "   F: details",
        };
        let foot = match &row.from {
            // What is not theirs says so before anything else.
            From::Trader(trader, ..) => format!("Sold in Terminal: {trader}"),
            From::Folded(_) => "Enter: show them".into(),
            _ if row.why.is_some() => key.trim_start().into(),
            From::There(_) => format!("Again: take it off{key}"),
            From::Yours(..) => format!("Again: fit it{key}"),
        };
        write(&foot, x, first + LINES as f32 * ROW, EDGE);
    }
}
