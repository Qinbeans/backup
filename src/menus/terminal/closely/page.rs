//! The details of a thing on the glass, beside those of the other one.

use super::compared::{Beside, Compared, Host, Rival, Row};
use crate::content::traders::{self, MONEY, Trader};
use crate::menus::letters::{cut, end, lines, width};
use crate::menus::pages::Pages;
use crate::menus::radar::{Colors, Radar};
use crate::menus::screens::{Screen, terminal};
use crate::menus::shop::Counter;
use crate::menus::stash::{Details, SPLINTERS};
use crate::menus::terminal::known::Known;
use crate::menus::terminal::layout::{
    Area, FIRST, HEADER, HEADER_END, HEADER_LEFT as LEFT, SECOND,
};
use crate::menus::terminal::pen::{
    AMBER, DARK, DIM, FAINT, GREEN, Pen, SHADE, of_number, of_words,
};

/// Beside the first picture: the name and the price of the thing, and what the other one is.
const NAME: (f32, f32) = (94.0, 51.0);
const PRICE: f32 = 63.0;
const OTHER: (f32, f32) = (227.0, 75.0);
const LINE: f32 = 12.0;
/// The end of all that is on the right.
const RIGHT: f32 = 298.0;
/// The numbers, and where they are if there is a diagram beside them.
const NUMBERS: Column = Column {
    top: 101.0,
    names: LEFT,
    values: 94.0,
    end: RIGHT,
};
const NARROW: Column = Column {
    top: 74.0,
    names: LEFT,
    values: 82.0,
    end: 204.0,
};
/// Side by side, for more than so many of something that is compared with nothing.
const HALVES: [Column; 2] = [
    Column {
        top: 104.0,
        names: LEFT,
        values: 96.0,
        end: 172.0,
    },
    Column {
        top: 104.0,
        names: 176.0,
        values: 249.0,
        end: RIGHT,
    },
];
const FEW: usize = 5;
/// Between a name and its number, at least.
const CLEAR: f32 = 3.0;
/// How far they are apart, if there is room, and if there is not.
const PITCH: (f32, f32) = (12.0, 7.5);
const RADAR: Radar = Radar {
    middle: (254.0, 137.0),
    radius: 23.0,
};
/// What is below ends here, above what the keys do.
const FOOT: f32 = 208.0;
const ABOUT: f32 = 9.0;
/// Around the line above it.
const APART: f32 = 5.0;
/// Between the names of what it goes on.
const HOSTS: f32 = 7.0;

#[derive(Clone, Copy)]
struct Column {
    top: f32,
    names: f32,
    values: f32,
    end: f32,
}

/// Where everything is, for so much of it.
struct Places {
    columns: Vec<Column>,
    /// So many rows are in the first of those.
    first: usize,
    pitch: f32,
    /// The names of what it goes on, each with its place.
    hosts: Vec<(&'static str, Host, (f32, f32))>,
    about: Vec<String>,
    /// Where those begin.
    below: f32,
    about_top: f32,
}

impl Places {
    fn new(details: &Details, compared: &Compared) -> Self {
        let has_diagram = details.shape.is_some();
        let columns = match has_diagram {
            true => vec![NARROW],
            false if in_halves(&compared.rows) => HALVES.to_vec(),
            false => vec![NUMBERS],
        };
        let top = columns[0].top;
        let first = match columns.len() {
            1 => compared.rows.len(),
            _ => in_first(&compared.rows),
        };
        let about = lines(&details.about, RIGHT - LEFT);
        let mut hosts = Vec::new();
        let start = LEFT + width(FITS) + HOSTS;
        let (mut x, mut y) = (start, 0.0);
        for (i, (name, host)) in compared.hosts.iter().enumerate() {
            let is_last = i + 1 == compared.hosts.len();
            // What goes on everything would take the whole glass.
            let more = if y > 0.0 && !is_last {
                HOSTS + width(MORE)
            } else {
                0.0
            };
            if x + width(name) + more > RIGHT {
                if y > 0.0 {
                    hosts.push((MORE, Host::NotYours, (x, y)));
                    break;
                }
                (x, y) = (start, y + ABOUT);
            }
            hosts.push((*name, *host, (x, y)));
            x += width(name) + HOSTS;
        }
        let high = if hosts.is_empty() { 0.0 } else { y + LINE };
        let high = high + about.len() as f32 * ABOUT;
        let rows = first.max(compared.rows.len() - first).max(1) as f32;
        let room = FOOT - high - APART - top;
        let pitch = (room / rows).floor().clamp(PITCH.1, PITCH.0);
        // Below the numbers and below the diagram.
        let mut below = top + rows * pitch + APART;
        if has_diagram {
            below = below.max(RADAR.middle.1 + RADAR.radius + 17.0);
        }
        let about_top = below + high - about.len() as f32 * ABOUT;
        Self {
            columns,
            first,
            pitch,
            hosts,
            about,
            below,
            about_top,
        }
    }

    /// The column of a row, and how far down that is.
    fn row(&self, i: usize) -> (Column, f32) {
        let (column, down) = match i < self.first {
            true => (self.columns[0], i),
            false => (self.columns[self.columns.len() - 1], i - self.first),
        };
        (column, column.top + down as f32 * self.pitch)
    }

    #[cfg(test)]
    fn end(&self) -> f32 {
        self.about_top + self.about.len() as f32 * ABOUT
    }
}

/// How many go into the first half: all before the splinters, which stay together, or one half.
fn in_first(rows: &[Row]) -> usize {
    let splinters = rows.iter().position(|row| row.what == SPLINTERS);
    splinters.unwrap_or(rows.len().div_ceil(HALVES.len()))
}

/// Whether there are many, and there is room for each in half of the glass.
fn in_halves(rows: &[Row]) -> bool {
    let first = in_first(rows);
    let fits = |(i, row): (usize, &Row)| {
        let half = HALVES[usize::from(i >= first)];
        row.other.is_none()
            && half.names + width(row.what) + CLEAR <= half.values
            && half.values + width(&row.value) <= half.end
    };
    rows.len() > FEW && rows.iter().enumerate().all(fits)
}

const FITS: &str = "Fits";
/// Instead of those that there is no room for.
const MORE: &str = "and more";

/// Which list this is of, and where in it, or what was said last.
pub fn header(pen: &mut Pen, pages: &Pages, counter: &Counter) {
    let named = |index| {
        traders::all()
            .get(index)
            .map_or("", |one: &Trader| one.call_sign)
    };
    let (who, does) = match pages.screen() {
        Screen::Buy(index) => (named(index), "BUY"),
        Screen::Sell(index) => (named(index), "SELL"),
        Screen::Market(trade) => ("MARKET", trade.name()),
        _ => return,
    };
    let (names, chosen) = counter.types();
    let type_ = names.get(chosen).copied().unwrap_or_default();
    let words = format!("{who}  {does}  {type_}");
    pen.write(&words, LEFT, HEADER, FAINT);
    let said = counter.said();
    if said.is_empty() {
        let at = format!("{} of {}", pages.selected() + 1, counter.offers().len());
        pen.write_to(&at, HEADER_END, HEADER, FAINT);
    } else {
        let color = if terminal::warns(said) { AMBER } else { GREEN };
        let room = HEADER_END - LEFT - width(&words) - HOSTS;
        // What it was is right below.
        let said = match said.split_once(':') {
            Some((done, _)) if width(said) > room => done,
            _ => cut(said, room),
        };
        pen.write_to(said, HEADER_END, HEADER, color);
    }
}

pub fn show(pen: &mut Pen, known: &Known, compared: Option<&Compared>) {
    let Known { offer, details, .. } = known;
    let (Some(details), Some(compared)) = (details, compared) else {
        pen.write("NOTHING IS KNOWN ABOUT IT", LEFT, NAME.1, AMBER);
        return;
    };
    let price = match offer.closed {
        Some(takes) => format!("CHARISMA {takes}"),
        None => format!("{} {MONEY}", offer.price),
    };
    let places = Places::new(details, compared);
    if let Some(shape) = &details.shape {
        let top = NAME.1;
        let room = NARROW.end - LEFT - width(&price) - 6.0;
        pen.write(&offer.label(room), LEFT, top, GREEN);
        pen.write_to(&price, NARROW.end, top, AMBER);
        let shares = match &compared.beside {
            Beside::Rival(Rival {
                at, name, shares, ..
            }) => {
                pen.write(at, LEFT, PRICE, FAINT);
                let room = NARROW.end - LEFT - width(at) - 6.0;
                pen.write_to(end(name, room), NARROW.end, PRICE, AMBER);
                shares.as_ref()
            }
            Beside::Words(words, tone) => {
                let words = cut(words, NARROW.end - LEFT);
                pen.write(words, LEFT, PRICE, of_words(*tone));
                None
            }
            Beside::Nothing => None,
        };
        diagram(pen, shape.axes, &shape.shares, shares);
        if offer.picture.is_none() {
            pen.tiles(&offer.kind, SECOND);
        }
    } else {
        let (x, y) = NAME;
        let has_other = matches!(compared.beside, Beside::Rival(_));
        let right = if has_other { OTHER.0 } else { RIGHT };
        pen.write(&offer.label(right - x), x, y, GREEN);
        pen.write(&price, x, PRICE, AMBER);
        if offer.picture.is_none() {
            pen.tiles(&offer.kind, FIRST);
        }
        beside(pen, &compared.beside);
    }
    numbers(pen, &places, &compared.rows);
    if details.shape.is_none() {
        pen.rule(places.below - 3.0, DIM);
    }
    if !places.hosts.is_empty() {
        pen.write(FITS, LEFT, places.below, FAINT);
    }
    for (name, host, (x, y)) in &places.hosts {
        let y = places.below + y;
        let color = match host {
            Host::Chosen => {
                let lit = Area {
                    x: x - 3.0,
                    y: y - 1.0,
                    wide: width(name) + 6.0,
                    high: 11.0,
                };
                pen.fill(lit, GREEN);
                DARK
            }
            Host::Yours => GREEN,
            Host::NotYours => DIM,
        };
        pen.write(name, *x, y, color);
    }
    for (i, line) in places.about.iter().enumerate() {
        pen.write(line, LEFT, places.about_top + i as f32 * ABOUT, FAINT);
    }
}

/// What the other thing is, or why there is none, between the pictures.
fn beside(pen: &mut Pen, beside: &Beside) {
    let (right, y) = OTHER;
    match beside {
        Beside::Rival(Rival {
            at,
            name,
            kind,
            picture,
            ..
        }) => {
            pen.write_to(at, right, y, FAINT);
            pen.write_to(end(name, right - NAME.0), right, y + LINE, AMBER);
            if picture.is_none() {
                pen.tiles(kind, SECOND);
            }
        }
        Beside::Words(words, tone) => {
            for (i, line) in lines(words, RIGHT - NAME.0).iter().take(2).enumerate() {
                pen.write(line, NAME.0, y + i as f32 * LINE, of_words(*tone));
            }
        }
        Beside::Nothing => {}
    }
}

fn numbers(pen: &mut Pen, places: &Places, rows: &[Row]) {
    for (i, row) in rows.iter().enumerate() {
        let (column, y) = places.row(i);
        let Column {
            names, values, end, ..
        } = column;
        pen.write(row.what, names, y, FAINT);
        pen.write(&row.value, values, y, of_number(row.tone));
        let Some(other) = &row.other else { continue };
        let other = other_beside(&row.value, other, end - values);
        pen.write_to(other, end, y, AMBER);
    }
}

/// What the other one has, or less of it where there is no room for both: how much it holds is said without the calibre.
fn other_beside<'a>(value: &str, other: &'a str, room: f32) -> &'a str {
    if width(value) + width(other) + 4.0 <= room {
        other
    } else if other == value {
        "same"
    } else {
        other.split_once(", ").map_or(other, |(number, _)| number)
    }
}

fn diagram(pen: &mut Pen, axes: &[&str], shares: &[f32], other: Option<&Vec<f32>>) {
    let (x, y) = RADAR.middle;
    let radar = Radar {
        middle: (x + pen.shift, y),
        ..RADAR
    };
    let colors = Colors {
        grid: FAINT,
        fill: SHADE,
        edge: GREEN,
    };
    radar.draw(pen.boxes, shares, colors);
    if let Some(shares) = other {
        radar.outline(pen.boxes, shares, AMBER);
    }
    for (name, (at, middle)) in axes.iter().zip(RADAR.names(axes.len(), 9.0)) {
        let wide = width(name);
        let x = match at - x {
            ..-5.0 => at + 6.0 - wide,
            5.0.. => at - 6.0,
            _ => at - wide / 2.0,
        };
        pen.write(name, x.round(), middle - 5.0, FAINT);
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Place, Slot};

    use super::*;
    use crate::content::placeholders;
    use crate::menus::shop::Offer;
    use crate::storage::stash::Locker;

    /// Whoever starts, but with another gun.
    fn with(gun: &str) -> Locker {
        let mut locker = Locker::unsaved().unwrap();
        let all = locker.catalogue.clone();
        let stash = &mut locker.stash;
        let worn = Place::Worn(Slot::FirstWeapon);
        let (old, _) = stash.things().find(|(_, it)| it.place == worn).unwrap();
        stash.throw_away(old, &all).unwrap();
        let new = stash
            .add_anywhere(&all.new_item(gun), Grid::Stash, &all)
            .unwrap();
        placeholders::fit_usual(stash, new, &all).unwrap();
        stash.put(new, worn, &all).unwrap();
        locker
    }

    /// Whatever is for sale or can be sold, beside whatever is worn: known, and with room for all
    /// that is said about it.
    #[test]
    fn everything_fits_on_the_glass() {
        let lockers = placeholders::weapons().map(with);
        for locker in lockers.chain([Locker::with_everything().unwrap()]) {
            for index in 0..traders::all().len() {
                for screen in [Screen::Buy(index), Screen::Sell(index)] {
                    let mut counter = Counter::default();
                    counter.look(screen, &locker);
                    for offer in counter.offers() {
                        fits(offer, &Known::new(offer, &counter, &locker), &locker);
                    }
                }
            }
        }
    }

    fn fits(offer: &Offer, known: &Known, locker: &Locker) {
        let kind = &offer.kind;
        let details = known.details.as_ref().unwrap();
        let compared = Compared::new(offer, details, None, locker).unwrap();
        let places = Places::new(details, &compared);
        assert!(places.end() <= FOOT, "{kind}: {}", places.end());
        assert!(places.pitch >= ABOUT, "{kind}: {}", places.pitch);
        for (i, row) in compared.rows.iter().enumerate() {
            let (column, y) = places.row(i);
            let Column {
                names, values, end, ..
            } = column;
            assert!(y < places.below, "{kind}: {row:?}");
            assert!(names + width(row.what) + CLEAR <= values, "{kind}: {row:?}");
            let other = row.other.as_deref().unwrap_or_default();
            let other = other_beside(&row.value, other, end - values);
            let apart = if other.is_empty() { 0.0 } else { CLEAR };
            let both = width(&row.value) + apart + width(other);
            assert!(both <= end - values, "{kind}: {row:?}");
        }
        if let Beside::Words(words, _) = &compared.beside {
            let is_there = match details.shape {
                Some(_) => width(words) <= NARROW.end - LEFT,
                None => lines(words, RIGHT - NAME.0).len() <= 2,
            };
            assert!(is_there, "{kind}: {words}");
        }
    }
}
