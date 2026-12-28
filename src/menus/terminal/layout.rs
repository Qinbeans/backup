//! Where everything on the glass is, for a picture 320 pixels wide.

pub use crate::menus::boxes::Area;
use crate::menus::pages::LINE;
use crate::menus::screens::Tab;

/// The narrowest picture there is, and what these places are for.
pub const NARROWEST: f32 = 320.0;
pub const LEFT: f32 = 52.0;
/// The second column of a list.
pub const COLUMN: f32 = 158.0;
pub const TABS_TOP: f32 = 34.0;
pub const RULE: f32 = 49.0;
/// What is said about the chosen row.
pub const DETAILS: f32 = 140.0;
pub const PROMPT: f32 = 191.0;
pub const WIDE: f32 = 216.0;

/// How far apart two pixels are where the pictures hang, in metres.
pub const METRES: f32 = 0.001_87;
/// Of the chosen thing. All pictures start and end between two strips.
pub const LARGE: Area = Area {
    x: 202.0,
    y: 80.0,
    wide: 66.0,
    high: 48.0,
};
/// What is said about it, below.
pub const ABOUT: f32 = 131.0;
/// Whose list it is, and how much money there is.
pub const HEADER: f32 = 54.0;
/// The types of things on the list, to choose one.
pub const TYPES: f32 = 67.0;
/// What happened last, at the foot of a list.
pub const SAID: f32 = 177.0;
/// How wide a name of the list is lit.
pub const NAMES: f32 = 117.0;
/// Of the chosen trader.
pub const FACE: Area = Area {
    x: LEFT,
    y: 138.0,
    wide: 52.0,
    high: 48.0,
};
/// How wide the rows of a trader's page are.
pub const LIST: f32 = 68.0;

/// The bar beside a list with more rows than are seen at once, and the part of it that tells
/// which those are.
pub fn bar(rows: usize, seen: usize, first: usize, top: f32) -> Option<[Area; 2]> {
    let last = rows.checked_sub(seen).filter(|last| *last > 0)?;
    let groove = Area {
        x: 194.0,
        y: top,
        wide: 4.0,
        high: seen as f32 * LINE - 1.0,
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
        x: LEFT,
        y: row_top,
        wide: 22.0,
        high: 12.0,
    }
}

/// The middle of the glass, and how far its picture reaches from there.
const MIDDLE: (f32, f32) = (160.0, 120.0);
const REACH: (f32, f32) = (119.0, 94.0);

/// How far everything moves to the right in a picture this wide.
pub fn shift(width: f32) -> f32 {
    ((width - NARROWEST) / 2.0).floor()
}

/// Where a tab can be clicked. Its name starts at the left of it.
pub fn tab(tab: Tab) -> Area {
    let (x, wide) = match tab {
        Tab::Traders => (LEFT, 68.0),
        Tab::Market => (LEFT + 68.0, 62.0),
        Tab::Character => (LEFT + 130.0, 84.0),
    };
    Area {
        x,
        y: TABS_TOP - 4.0,
        wide,
        high: 18.0,
    }
}

/// How far types are apart, and how wide the arrows at both ends are.
pub const APART: f32 = 7.0;
const ARROW: f32 = 10.0;

/// How wide a word in capitals is, at most.
fn word(word: &str) -> f32 {
    let letter = |letter| match letter {
        'M' | 'W' => 9.0,
        _ => 6.5,
    };
    word.chars().map(letter).sum()
}

/// The types that are seen at once: as many as there is room for.
pub struct Types {
    /// Which, and where each can be clicked. Its name starts at the left of it.
    pub names: Vec<(usize, Area)>,
    /// Where arrows lead to those before and after.
    pub before: Option<Area>,
    pub next: Option<Area>,
}

/// Where the names of the types are while one is chosen. They stay where they are until that is
/// one out of sight.
pub fn types(names: &[&str], chosen: usize) -> Types {
    let area = |x, wide| Area {
        x,
        y: TYPES - 2.0,
        wide,
        high: 13.0,
    };
    let end = LEFT + WIDE - ARROW;
    let mut seen = Vec::new();
    let mut x = LEFT + ARROW;
    for (i, name) in names.iter().enumerate() {
        let wide = word(name) + APART;
        if x + wide > end {
            if i > chosen {
                break;
            }
            seen.clear();
            x = LEFT + ARROW;
        }
        seen.push((i, area(x, wide)));
        x += wide;
    }
    let first = seen.first().map_or(0, |(i, _)| *i);
    let after = seen.last().map_or(0, |(i, _)| i + 1);
    Types {
        before: (first > 0).then(|| area(LEFT - 4.0, ARROW + 2.0)),
        next: (after < names.len()).then(|| area(end, ARROW)),
        names: seen,
    }
}

/// The type at a point, or the nearest one out of sight if that is on an arrow.
pub fn type_at(names: &[&str], chosen: usize, point: (f32, f32)) -> Option<usize> {
    let types = types(names, chosen);
    let on = |area: Option<Area>| area.is_some_and(|area| area.holds(point));
    let first = types.names.first()?.0;
    let last = types.names.last()?.0;
    if on(types.before) {
        return first.checked_sub(1);
    }
    if on(types.next) {
        return Some(last + 1);
    }
    let mut names = types.names.into_iter();
    names.find(|(_, area)| area.holds(point)).map(|(i, _)| i)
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

    #[test]
    fn all_text_is_on_the_glass() {
        for (top, right) in [(TABS_TOP, LEFT + 212.0), (PROMPT, LEFT + 208.0)] {
            for y in [top, top + 10.0] {
                let on = |x| strips(2.0).any(|strip| strip.holds((x, y)));
                assert!(on(LEFT) && on(right), "at {y}");
            }
        }
    }
}
