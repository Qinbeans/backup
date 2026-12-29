//! Where everything on the glass is, for a picture 320 pixels wide.

pub use crate::menus::boxes::Area;
use crate::menus::letters::width as wide;
use crate::menus::screens::Tab;

/// The narrowest picture there is, and what these places are for.
pub const NARROWEST: f32 = 320.0;

/// The tabs, between the letters of the keys that change them, and the money at the end.
pub const TABS_TOP: f32 = 21.0;
const TABS: f32 = 37.0;
pub const BEFORE_TABS: f32 = 30.0;
pub const MONEY: f32 = 290.0;
/// Below them a line goes across, as far as there is glass.
pub const RULE: f32 = 33.0;
pub const LEFT: f32 = 20.0;
pub const WIDE: f32 = 280.0;
/// Whose list it is, whether they sell or buy, and for which gun.
pub const HEADER: f32 = 37.0;
pub const HEADER_LEFT: f32 = 22.0;
pub const HEADER_END: f32 = 300.0;
/// What the keys do, at the bottom.
pub const FOOT: f32 = 211.0;
pub const FOOT_LEFT: f32 = 36.0;

/// Where lists begin, how far their rows are apart, and how many there are at once.
pub const TOP: f32 = 50.0;
pub const PITCH: f32 = 12.0;
pub const WINDOW: usize = 12;
/// In a row: the small picture, the mark of what goes on the player's things, the name, and
/// where the price ends.
pub const PICTURE: f32 = 77.0;
pub const MARK: f32 = 101.0;
pub const LIT: (f32, f32) = (106.0, 128.0);
pub const NAME: f32 = 108.0;
pub const PRICE: f32 = 231.0;
/// Below a list: what was said last, or how much of it is seen.
pub const SAID: (f32, f32) = (84.0, 197.0);
pub const COUNT: f32 = 232.0;

/// The types beside a list.
const RAIL: f32 = 17.0;
const RAIL_WIDE: f32 = 57.0;
const RAIL_PITCH: f32 = 10.0;
/// So many of them have room below each other.
const RAIL_ROWS: usize = 16;

/// How far apart two pixels are where the pictures hang, in metres.
pub const METRES: f32 = 0.001_657;
/// Of the chosen thing. All pictures start and end between two strips.
pub const LARGE: Area = Area {
    x: 242.0,
    y: 50.0,
    wide: 66.0,
    high: 48.0,
};
/// On the page of its details: at the left, and at the right, where another one is that it is
/// compared with.
pub const FIRST: Area = Area { x: 22.0, ..LARGE };
pub const SECOND: Area = Area { x: 232.0, ..LARGE };
/// What is said about it, below: from the left to the right, and how far lines are apart.
pub const ABOUT: (f32, f32) = (242.0, 308.0);
pub const ABOUT_TOP: f32 = 101.0;
pub const ABOUT_PITCH: f32 = 11.0;
/// Of the chosen trader.
pub const FACE: Area = Area {
    x: 24.0,
    y: 150.0,
    wide: 52.0,
    high: 48.0,
};

/// What buys or sells the chosen thing.
pub const BUTTON: Area = Area {
    x: 242.0,
    y: 184.0,
    wide: 64.0,
    high: 13.0,
};
/// The same, when another one below it sells all that is alike.
pub const FIRST_BUTTON: Area = Area { y: 168.0, ..BUTTON };
/// Where the price is that one asks for on the market, with what makes it lower and higher at its ends.
pub const ASKED: Area = FIRST_BUTTON;
pub const CHEAPER: Area = Area {
    wide: 13.0,
    ..ASKED
};
pub const DEARER: Area = Area {
    x: ASKED.x + ASKED.wide - CHEAPER.wide,
    ..CHEAPER
};

/// On the pages about the player: from where to where there is room beside the names of the pages,
/// the player's own figure, and how far those names are apart, with a line after the first ones.
pub const PLACE: (f32, f32) = (77.0, 232.0);
pub const FIGURE: Area = Area {
    x: 240.0,
    y: 50.0,
    wide: 68.0,
    high: 130.0,
};
const SECTION_PITCH: f32 = 11.0;
const BEFORE_LOOKS: f32 = 7.0;

/// The name of a page about the player, by its place among them. The line is above the first one
/// that is about looks.
pub fn section(at: usize, is_look: bool) -> Area {
    Area {
        x: RAIL,
        y: TOP + at as f32 * SECTION_PITCH + if is_look { BEFORE_LOOKS } else { 0.0 },
        wide: RAIL_WIDE,
        high: SECTION_PITCH - 1.0,
    }
}

/// The bar beside a list with more rows than are seen at once, and the part of it that tells
/// which those are.
pub fn bar(rows: usize, seen: usize, first: usize) -> Option<[Area; 2]> {
    let last = rows.checked_sub(seen).filter(|last| *last > 0)?;
    let groove = Area {
        x: 236.0,
        y: TOP,
        wide: 3.0,
        high: seen as f32 * PITCH - 1.0,
    };
    // Long lists would leave too little of it to take hold of.
    let high = (groove.high * seen as f32 / rows as f32).round().max(8.0);
    let along = first.min(last) as f32 / last as f32;
    let knob = Area {
        y: groove.y + ((groove.high - high) * along).round(),
        high,
        ..groove
    };
    Some([groove, knob])
}

/// The small picture in a row of a list.
pub fn small(row_top: f32) -> Area {
    Area {
        x: PICTURE,
        y: row_top,
        wide: 22.0,
        high: 12.0,
    }
}

/// The middle of the glass, and how far its picture reaches from there.
const MIDDLE: (f32, f32) = (160.0, 120.0);
const REACH: (f32, f32) = (149.0, 106.0);

/// How far everything moves to the right in a picture this wide.
pub fn shift(width: f32) -> f32 {
    ((width - NARROWEST) / 2.0).floor()
}

/// Where a tab can be clicked. There is room for the brackets of the open one around its name,
/// some of it where those beside it have none.
pub fn tab(tab: Tab) -> Area {
    let room = |tab: Tab| wide(&open_tab(tab)) - 2.0;
    let before = Tab::ALL.into_iter().take_while(|other| *other != tab);
    Area {
        x: TABS + before.map(room).sum::<f32>(),
        y: TABS_TOP - 5.0,
        wide: room(tab),
        high: 18.0,
    }
}

pub fn open_tab(tab: Tab) -> String {
    format!("[ {} ]", tab.name())
}

/// Where the letter of the key is that goes to the next tab.
pub fn after_tabs() -> f32 {
    let last = tab(Tab::Character);
    last.x + last.wide + 5.0
}

/// One line of the types beside a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rung {
    /// The type that a click on it chooses.
    pub to: usize,
    /// How many more there are above or below, if that is what it says.
    pub more: Option<usize>,
    pub area: Area,
}

/// So many types, one below the other. If there is no room for all of them, the last line leads to
/// the others, and the first one there leads back.
pub fn rail(count: usize, chosen: usize) -> Vec<Rung> {
    let page = RAIL_ROWS - 1;
    let lines: Vec<(usize, Option<usize>)> = match () {
        () if count <= RAIL_ROWS => (0..count).map(|to| (to, None)).collect(),
        () if chosen < page => (0..page)
            .map(|to| (to, None))
            .chain([(page, Some(count - page))])
            .collect(),
        () => [(page - 1, Some(page))]
            .into_iter()
            .chain((page..count).map(|to| (to, None)))
            .collect(),
    };
    let rungs = (0u8..).zip(lines).map(|(line, (to, more))| Rung {
        to,
        more,
        area: Area {
            x: RAIL,
            y: TOP + f32::from(line) * RAIL_PITCH,
            wide: RAIL_WIDE,
            high: RAIL_PITCH,
        },
    });
    rungs.collect()
}

/// What is left of a strip beside these places, which do not overlap.
pub fn beside(strip: Area, places: &[Area]) -> Vec<Area> {
    let end = strip.x + strip.wide;
    let middle = strip.y + strip.high / 2.0;
    let mut places: Vec<_> = places
        .iter()
        .filter(|place| (place.y..place.y + place.high).contains(&middle))
        .collect();
    places.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut left = Vec::new();
    let mut x = strip.x;
    for place in places {
        let wide = place.x - x;
        left.push(Area { x, wide, ..strip });
        x = place.x + place.wide;
    }
    let wide = end - x;
    left.push(Area { x, wide, ..strip });
    left
}

/// The picture on the glass in strips `high` pixels high. They get shorter towards the
/// top and bottom, which makes the glass look curved.
pub fn strips(high: f32) -> impl Iterator<Item = Area> {
    let count = (REACH.1 * 2.0 / high) as usize;
    (0..count).map(move |i| {
        let y = MIDDLE.1 - REACH.1 + i as f32 * high;
        let away = ((y + high / 2.0 - MIDDLE.1) / REACH.1).abs();
        let half = (REACH.0 * (1.0 - away.powi(7)).powf(1.0 / 7.0)).round();
        Area {
            x: MIDDLE.0 - half,
            y,
            wide: half * 2.0,
            high,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_glass(area: Area) -> bool {
        let on = |x, y| strips(2.0).any(|strip| strip.holds((x, y)));
        let (right, bottom) = (area.x + area.wide - 1.0, area.y + area.high - 1.0);
        [area.x, right]
            .into_iter()
            .all(|x| on(x, area.y) && on(x, bottom))
    }

    #[test]
    fn all_text_is_on_the_glass() {
        let line = |x, end: f32, y| Area {
            x,
            y,
            wide: end - x,
            high: 10.0,
        };
        assert!(on_glass(line(BEFORE_TABS, MONEY, TABS_TOP)));
        assert!(on_glass(line(HEADER_LEFT, HEADER_END, HEADER)));
        assert!(on_glass(line(FOOT_LEFT, 285.0, FOOT)));
        assert!(on_glass(FIGURE));
        assert!(on_glass(BUTTON) && on_glass(FACE) && on_glass(LARGE));
        let names = rail(16, 0).into_iter().map(|rung| rung.area);
        let mut names = names.map(|area| line(area.x + 2.0, area.x + area.wide, area.y));
        assert!(names.all(on_glass));
        assert!(after_tabs() + wide("E") <= MONEY - wide("100000 CR"));
    }

    #[test]
    fn every_type_is_a_click_or_two_away() {
        for count in 1..=30 {
            for chosen in 0..count {
                let rungs = rail(count, chosen);
                assert!(rungs.len() <= RAIL_ROWS);
                let is_seen = |to| {
                    rungs
                        .iter()
                        .any(|rung| rung.to == to && rung.more.is_none())
                };
                assert!(is_seen(chosen), "{chosen} of {count}");
                for to in (0..count).filter(|to| !is_seen(*to)) {
                    let mut others = rungs.iter().filter(|rung| rung.more.is_some());
                    let other = others.next().unwrap();
                    let there = rail(count, other.to);
                    assert!(
                        there
                            .iter()
                            .any(|rung| rung.to == to && rung.more.is_none())
                    );
                }
            }
        }
    }
}
