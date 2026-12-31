//! What a trader sells or takes, all on one page: the types on the left, the list in the middle,
//! and beside it what is chosen.

use super::known::{Fact, Known};
use super::layout::{self, Area};
use super::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen, SHADE, of_number, of_words};
use crate::content::traders;
use crate::menus::input::Input;
use crate::menus::letters::{cut, width};
use crate::menus::pages::Pages;
use crate::menus::screens::{Screen, Trade, terminal};
use crate::menus::shop::{Counter, Offer};

/// Between the words in the header.
const GAP: f32 = 9.0;
/// Around those that are lit.
const EDGE: f32 = 4.0;
/// How large the mark of something that fits is.
const MARK: f32 = 4.0;

/// The lock before the charisma that something takes, piece by piece, and how much room it needs.
const SHUT: [(f32, f32, f32, f32); 4] = [
    (1.0, 0.0, 3.0, 1.0),
    (0.0, 1.0, 1.0, 2.0),
    (4.0, 1.0, 1.0, 2.0),
    (0.0, 3.0, 5.0, 4.0),
];
const LOCK: f32 = 7.0;

/// Where the words above the list are.
struct Header {
    who: &'static str,
    /// The lists, with which of them is open.
    lists: Vec<(&'static str, Area, bool)>,
    /// Whether one can go from one to the other.
    has_both: bool,
    /// For whom things are listed, if there is a gun to choose by.
    gun: Option<(String, Area)>,
}

fn header(pages: &Pages, counter: &Counter) -> Option<Header> {
    let screen = pages.screen();
    let (who, lists) = match screen {
        Screen::Buy(index) | Screen::Sell(index) => {
            let is_buying = screen == Screen::Buy(index);
            let who = traders::all().get(index).map_or("", |one| one.call_sign);
            (who, vec![("BUY", is_buying), ("SELL", !is_buying)])
        }
        Screen::Market(trade) => {
            let named = Trade::ALL.map(|one| (one.name(), one == trade));
            ("MARKET", named.into())
        }
        _ => return None,
    };
    let lit = |x, words: &str| Area {
        x,
        y: layout::HEADER - 1.0,
        wide: width(words) + 2.0 * EDGE,
        high: 11.0,
    };
    // The lists are at the same place for every trader, so that the pointer can stay there.
    let traders = traders::all().iter().map(|one| width(one.call_sign));
    let widest = traders.fold(0.0, f32::max);
    let named = match screen {
        Screen::Market(_) => width(who),
        _ => widest,
    };
    let mut end = layout::HEADER_LEFT + named + GAP;
    let lists: Vec<_> = lists
        .into_iter()
        .map(|(words, is_open)| {
            let area = lit(end, words);
            end = area.x + area.wide + 1.0;
            (words, area, is_open)
        })
        .collect();
    let has_both = screen.across().is_some();
    let gun = counter.has_guns().then(|| {
        let end = end - 1.0 + EDGE + width("TAB") + GAP;
        let room = layout::HEADER_END - end - width("G") - 6.0;
        let words = match counter.gun() {
            None => "FOR EVERYTHING".into(),
            Some((_, name)) => {
                let whole = format!("FOR {name}, WORN");
                match width(&whole) <= room {
                    true => whole,
                    false => cut(&format!("FOR {name}"), room).into(),
                }
            }
        };
        let wide = width(&words) + 6.0 + width("G");
        let area = Area {
            x: layout::HEADER_END - wide,
            y: layout::HEADER - 1.0,
            wide,
            high: 11.0,
        };
        (words, area)
    });
    Some(Header {
        who,
        lists,
        has_both,
        gun,
    })
}

/// The buttons beside the chosen thing: one of it, and all that is the same.
fn buttons(offer: &Offer) -> (Area, Option<Area>) {
    match offer.many {
        1 => (layout::BUTTON, None),
        _ => (layout::FIRST_BUTTON, Some(layout::BUTTON)),
    }
}

/// A click on what is not a row is as good as the key for it. Returns the type that was clicked.
pub fn click(pages: &Pages, counter: &Counter, at: (f32, f32), input: &mut Input) -> Option<usize> {
    let header = header(pages, counter).filter(|_| input.click)?;
    let is_open = |(_, _, is_open): &(_, _, bool)| *is_open;
    let now = header.lists.iter().position(is_open).unwrap_or(0);
    let mut lists = header.lists.iter();
    let other = lists.position(|(_, area, _)| area.holds(at));
    let other = other.filter(|other| header.has_both && *other != now);
    let (names, chosen) = counter.types();
    let mut rungs = layout::rail(names.len(), chosen).into_iter();
    let chosen = counter.offers().get(pages.selected()).map(buttons);
    if let Some(other) = other {
        // Of three, each is beside both others.
        let is_next = other == (now + 1) % header.lists.len();
        (input.across, input.before) = (is_next, !is_next);
    } else if header.gun.is_some_and(|(_, area)| area.holds(at)) {
        input.own = true;
    } else if pages.screen() == Screen::Market(Trade::Sell)
        && chosen.is_some()
        && layout::ASKED.holds(at)
    {
        // In its middle there is only the price, which is typed.
        input.dearer = i8::from(layout::DEARER.holds(at)) - i8::from(layout::CHEAPER.holds(at));
    } else if chosen.is_some_and(|(one, _)| one.holds(at)) {
        (input.choose, input.quick) = (true, false);
    } else if chosen.is_some_and(|(_, all)| all.is_some_and(|all| all.holds(at))) {
        (input.choose, input.quick) = (true, true);
    } else {
        return rungs.find(|rung| rung.area.holds(at)).map(|rung| rung.to);
    }
    input.click = false;
    None
}

pub fn show(pen: &mut Pen, pages: &Pages, counter: &Counter, known: Option<&Known>, money: u32) {
    let Some(header) = header(pages, counter) else {
        return;
    };
    let screen = pages.screen();
    let is_buying = matches!(screen, Screen::Buy(_) | Screen::Market(Trade::Buy));
    pen.type_out(header.who, layout::HEADER_LEFT, layout::HEADER, GREEN);
    let mut end = 0.0;
    for (words, area, is_open) in header.lists {
        end = area.x + area.wide;
        if is_open {
            pen.inverted(words, area);
        } else if header.has_both {
            pen.write(words, area.x + EDGE, layout::HEADER, FAINT);
        }
    }
    if header.has_both {
        pen.write("TAB", end + EDGE, layout::HEADER, DIM);
    }
    if let Some((words, area)) = header.gun {
        let color = if counter.gun().is_some() {
            AMBER
        } else {
            FAINT
        };
        pen.write("G", area.x, layout::HEADER, GREEN);
        pen.write_to(&words, layout::HEADER_END, layout::HEADER, color);
    }
    types(pen, counter);
    list(pen, pages, counter, is_buying);
    if let Some(why) = counter.nothing() {
        pen.type_out(why, layout::NAME, layout::TOP + 1.0, AMBER);
    }
    // What was said last, or else how much of the list this is.
    let (x, y) = layout::SAID;
    let (said, count) = (counter.said(), counter.offers().len());
    if !said.is_empty() {
        let color = if terminal::warns(said) { AMBER } else { GREEN };
        pen.write(cut(said, layout::COUNT - x), x, y, color);
    } else if count > 0 {
        let (first, last) = (pages.scroll() + 1, pages.scroll() + layout::WINDOW);
        let words = format!("{first}-{} of {count}", last.min(count));
        pen.write_to(&words, layout::COUNT, y, FAINT);
    }
    if let Some(known) = known {
        beside(pen, known, screen, money);
    }
}

fn types(pen: &mut Pen, counter: &Counter) {
    let (names, chosen) = counter.types();
    for rung in layout::rail(names.len(), chosen) {
        let Area { x, y, .. } = rung.area;
        if let Some(more) = rung.more {
            let arrow = if rung.to < chosen { "^" } else { "v" };
            pen.type_out(&format!("{arrow} {more} more"), x + 2.0, y, DIM);
        } else if rung.to == chosen {
            pen.fill(rung.area, GREEN);
            pen.write(names[rung.to], x + 2.0, y, DARK);
        } else {
            pen.type_out(names[rung.to], x + 2.0, y, FAINT);
        }
    }
}

fn list(pen: &mut Pen, pages: &Pages, counter: &Counter, is_buying: bool) {
    let bar = layout::bar(counter.offers().len(), layout::WINDOW, pages.scroll());
    for (area, color) in bar.into_iter().flatten().zip([SHADE, GREEN]) {
        pen.fill(area, color);
    }
    for (row, offer) in counter.offers().iter().enumerate() {
        if !pages.shows(row) {
            continue;
        }
        let y = pages.row_top(row);
        if offer.picture.is_none() {
            pen.tiles(&offer.kind, layout::small(y));
        }
        if !offer.takers.is_empty() {
            let mark = Area {
                x: layout::MARK,
                y: y + 4.0,
                wide: MARK,
                high: MARK,
            };
            if offer.on_worn {
                pen.fill(mark, GREEN);
            } else {
                pen.frame(mark, GREEN);
            }
        }
        // What is closed or fits nothing that the player has is there, but does not call out.
        let is_dim = offer.closed.is_some() || is_buying && offer.is_useless();
        let (mut name, mut price) = match is_dim {
            true => (DIM, DIM),
            false => (GREEN, AMBER),
        };
        if row == pages.selected() {
            let lit = Area {
                x: layout::LIT.0,
                y,
                wide: layout::LIT.1,
                high: layout::PITCH - 1.0,
            };
            pen.fill(lit, GREEN);
            (name, price) = (DARK, DARK);
        }
        pen.type_out(&offer.label(room(offer)), layout::NAME, y + 1.0, name);
        let cost = offer.cost();
        pen.write_to(&cost, layout::PRICE, y + 1.0, price);
        if offer.closed.is_some() {
            let x = layout::PRICE - width(&cost) - LOCK;
            for (at_x, at_y, wide, high) in SHUT {
                let (x, y) = (x + at_x, y + 2.0 + at_y);
                pen.fill(Area { x, y, wide, high }, price);
            }
        }
    }
}

/// How wide a name can be beside its price.
pub fn room(offer: &Offer) -> f32 {
    let lock = if offer.closed.is_some() { LOCK } else { 0.0 };
    layout::PRICE - layout::NAME - width(&offer.cost()) - lock - 3.0
}

fn beside(pen: &mut Pen, known: &Known, screen: Screen, money: u32) {
    let offer = &known.offer;
    if offer.picture.is_none() {
        pen.tiles(&offer.kind, layout::LARGE);
    }
    let (left, right) = layout::ABOUT;
    let mut y = layout::ABOUT_TOP;
    for fact in &known.facts {
        match fact {
            Fact::Number(what, value, tone) => {
                pen.write(what, left, y, FAINT);
                pen.write_to(value, right, y, of_number(*tone));
            }
            Fact::Words(words, tone) => pen.write(words, left, y, of_words(*tone)),
        }
        y += layout::ABOUT_PITCH;
    }
    let (one, all) = buttons(offer);
    let price = offer.price;
    let (words, can) = match screen {
        Screen::Buy(_) | Screen::Market(Trade::Buy) => (format!("BUY {price}"), price <= money),
        Screen::Market(Trade::Sell) => ("OFFER IT".into(), true),
        Screen::Market(Trade::Own) => ("TAKE BACK".into(), !offer.is_sold()),
        _ => (format!("SELL {price}"), true),
    };
    let (words, can) = match offer.closed {
        Some(takes) => (format!("CHA {takes}"), false),
        None => (words, can),
    };
    if screen == Screen::Market(Trade::Sell) {
        pen.frame(layout::ASKED, FAINT);
        pen.button("-", layout::CHEAPER, false);
        pen.button("+", layout::DEARER, false);
        let area = layout::ASKED;
        let words = price.to_string();
        let x = area.x + ((area.wide - width(&words)) / 2.0).floor();
        pen.write(&words, x, area.y + 2.0, GREEN);
    }
    pen.button(&words, one, can);
    if let Some(area) = all {
        let many = offer.many;
        let words = format!("ALL {many}: {}", price.saturating_mul(many.into()));
        pen.button(cut(&words, area.wide - 4.0), area, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::looks::Looks;
    use crate::menus::screens::Tab;
    use crate::menus::terminal::{Closely, Mirror, Points, Seen, Session, foot};
    use crate::storage::stash::Locker;

    /// What a click there does, and the type that it chooses.
    fn at(pages: &Pages, counter: &Counter, area: Area) -> (Input, Option<usize>) {
        let mut input = Input {
            click: true,
            ..Input::default()
        };
        let point = (area.x + 3.0, area.y + 3.0);
        let seen = Seen {
            pages,
            session: &Session::default(),
            counter,
            closely: &Closely::default(),
            points: &Points::default(),
            mirror: &Mirror::default(),
            looks: Looks::default(),
        };
        foot::click(&foot::hints(seen), point, &mut input);
        let type_ = click(pages, counter, point, &mut input);
        (input, type_)
    }

    #[test]
    fn all_that_a_key_does_can_be_clicked() {
        let locker = Locker::with_everything().unwrap();
        for index in 0..traders::all().len() {
            for screen in [Screen::Buy(index), Screen::Sell(index)] {
                let mut pages = Pages::new(&[Screen::Terminal(Tab::Traders), screen]);
                let mut counter = Counter::default();
                counter.look(screen, &locker);
                pages.list(counter.offers().len());
                let header = header(&pages, &counter).unwrap();
                let goes = [0, 1].map(|list: usize| header.lists[list].1);
                let goes = goes.map(|area| at(&pages, &counter, area).0.across);
                let is_buying = screen == Screen::Buy(index);
                let both = header.has_both;
                assert_eq!(goes, [both && !is_buying, both && is_buying]);
                if let Some((_, area)) = header.gun {
                    let sell = header.lists[1].1;
                    assert!(area.x > sell.x + sell.wide + width("TAB") + EDGE);
                    assert!(at(&pages, &counter, area).0.own);
                }
                let (names, chosen) = counter.types();
                for rung in layout::rail(names.len(), chosen) {
                    assert_eq!(at(&pages, &counter, rung.area).1, Some(rung.to));
                }
                // One that is there once, and one that is there several times.
                for many in [1, 3] {
                    let mut offers = counter.offers().iter();
                    let Some(row) = offers.position(|offer| (offer.many > 1) == (many > 1)) else {
                        continue;
                    };
                    pages.select(row);
                    let (one, all) = buttons(&counter.offers()[row]);
                    let (input, _) = at(&pages, &counter, one);
                    assert_eq!(
                        (input.click, input.choose, input.quick),
                        (false, true, false)
                    );
                    assert_eq!(all.is_some(), many > 1);
                    if let Some(all) = all {
                        let (input, _) = at(&pages, &counter, all);
                        assert_eq!((input.choose, input.quick), (true, true));
                    }
                }
            }
        }
    }
}
