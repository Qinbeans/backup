//! Where everything of the dialogue is, in pixels of the small picture. It opens upwards from the
//! button in the corner, and has room on the narrowest picture.

use super::lines::{Does, Line, Lines};
use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::boxes::Area;
use crate::menus::letters::width as wide;

/// What the button says.
pub const NAME: &str = "Messages";
const HIGH: f32 = PICTURE_HEIGHT as f32;
/// From the button to the right edge.
const BESIDE: f32 = 3.0;
/// Below the last line of a gun's parts in the stash, and all other screens end above it, too.
const STRIP: f32 = 10.0;

pub const PITCH: f32 = 12.0;
/// From the edge of the dialogue to what is written in it.
pub const PAD: f32 = 6.0;
const WIDE: f32 = 222.0;
const TOP: f32 = 30.0;
/// Between two buttons, and around the words of one.
const APART: f32 = 4.0;
const AROUND: f32 = 4.0;

/// The button in the corner of a picture this wide.
pub fn corner(width: f32) -> Area {
    let wide = wide(NAME) + 2.0 * AROUND;
    Area {
        x: width - BESIDE - wide,
        y: HIGH - STRIP,
        wide,
        high: STRIP,
    }
}

/// A note over the page, in the middle of its upper edge.
pub fn note(lines: &[String], width: f32) -> Area {
    let widest = lines.iter().map(|line| wide(line)).fold(0.0, f32::max);
    let wide = widest + 2.0 * PAD;
    Area {
        x: ((width - wide) / 2.0).round(),
        y: 3.0,
        wide,
        high: lines.len() as f32 * PITCH + 4.0,
    }
}

/// The dialogue above it.
pub fn dialogue(width: f32) -> Area {
    Area {
        x: width - BESIDE - WIDE,
        y: TOP,
        wide: WIDE,
        high: HIGH - STRIP - 2.0 - TOP,
    }
}

/// Where what is said last stands, above the foot.
pub fn said(width: f32) -> (f32, f32) {
    let dialogue = dialogue(width);
    let y = dialogue.y + dialogue.high - 2.0 * PITCH - 3.0;
    (dialogue.x + PAD, y)
}

/// The line between the party and the rest, and the one above the foot.
pub fn rules(lines: &Lines, width: f32) -> impl Iterator<Item = Area> {
    let Area { x, wide, y, high } = dialogue(width);
    let party = lines.party.len();
    let below = (party > 0).then_some(y + PAD + party as f32 * PITCH);
    let foot = lines.foot.is_some().then_some(y + high - PITCH - 4.0);
    below.into_iter().chain(foot).map(move |y| Area {
        x: x + PAD,
        y,
        wide: wide - 2.0 * PAD,
        high: 1.0,
    })
}

/// A line that is seen, where it is, and where its buttons are.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed<'a> {
    pub line: &'a Line,
    pub area: Area,
    pub buttons: Vec<Area>,
    /// Where the words at its end stop.
    pub end: f32,
}

fn place(line: &Line, y: f32, width: f32) -> Placed<'_> {
    let dialogue = dialogue(width);
    let area = Area {
        x: dialogue.x + PAD,
        y,
        wide: dialogue.wide - 2.0 * PAD,
        high: PITCH,
    };
    let mut x = area.x + area.wide;
    let mut buttons: Vec<Area> = Vec::new();
    for button in line.buttons.iter().rev() {
        let wide = wide(&button.words) + 2.0 * AROUND;
        x -= wide;
        buttons.push(Area {
            x,
            y,
            wide,
            high: PITCH - 1.0,
        });
        x -= APART;
    }
    buttons.reverse();
    let end = if buttons.is_empty() { x } else { x - 2.0 };
    Placed {
        line,
        area,
        buttons,
        end,
    }
}

/// How many lines of the rest are seen at once.
pub fn window(lines: &Lines, width: f32) -> usize {
    let first = first(lines, width);
    ((said(width).1 - first) / PITCH).floor() as usize
}

/// Where the rest begins.
fn first(lines: &Lines, width: f32) -> f32 {
    let party = lines.party.len() as f32 * PITCH;
    let rule = if lines.party.is_empty() { 0.0 } else { 4.0 };
    dialogue(width).y + PAD + party + rule
}

/// How far the rest can be rolled.
pub fn last(lines: &Lines, width: f32) -> usize {
    lines.rest.len().saturating_sub(window(lines, width))
}

/// Everything that is seen, with the rest rolled on by so many lines.
pub fn placed(lines: &Lines, scroll: usize, width: f32) -> Vec<Placed<'_>> {
    let down = |from: f32| move |at: usize| from + at as f32 * PITCH;
    let party = lines.party.iter().enumerate();
    let top = down(dialogue(width).y + PAD);
    let mut all: Vec<_> = party
        .map(|(at, line)| place(line, top(at), width))
        .collect();
    let seen = lines.rest.iter().skip(scroll).take(window(lines, width));
    let top = down(first(lines, width));
    all.extend((seen.enumerate()).map(|(at, line)| place(line, top(at), width)));
    let foot = dialogue(width);
    let foot = foot.y + foot.high - PITCH - 1.0;
    all.extend(lines.foot.iter().map(|line| place(line, foot, width)));
    all
}

/// The bar beside the rest if not all of it is seen, and the part that is.
pub fn bar(lines: &Lines, scroll: usize, width: f32) -> Option<[Area; 2]> {
    let last = last(lines, width);
    if last == 0 {
        return None;
    }
    let (seen, dialogue) = (window(lines, width) as f32, dialogue(width));
    let groove = Area {
        x: dialogue.x + dialogue.wide - 4.0,
        y: first(lines, width),
        wide: 2.0,
        high: seen * PITCH - 1.0,
    };
    let high = (groove.high * seen / lines.rest.len() as f32).round();
    let along = scroll.min(last) as f32 / last as f32;
    let knob = Area {
        y: groove.y + ((groove.high - high) * along).round(),
        high: high.max(4.0),
        ..groove
    };
    Some([groove, knob])
}

/// Everything that can be clicked, from the top to the bottom. The buttons of a line come before
/// it, as they are on it.
pub fn targets(placed: &[Placed]) -> Vec<(Area, Does)> {
    let of = |one: &Placed| {
        let buttons = one.buttons.iter().copied();
        let does = one.line.buttons.iter().map(|button| button.does.clone());
        let own = one.line.does.clone().map(|does| (one.area, does));
        buttons.zip(does).chain(own).collect::<Vec<_>>()
    };
    placed.iter().flat_map(of).collect()
}

/// The rows of a list of choices that is asked for at this point, wholly within the picture.
pub fn choices(count: usize, widest: f32, (x, y): (f32, f32), width: f32) -> Vec<Area> {
    let (wide, high) = (widest + 2.0 * PAD, count as f32 * PITCH);
    let x = x.min(width - BESIDE - wide - 1.0).max(1.0).floor();
    let y = y.min(HIGH - high - 2.0).max(1.0).floor();
    let row = |at: usize| Area {
        x,
        y: y + at as f32 * PITCH,
        wide,
        high: PITCH,
    };
    (0..count).map(row).collect()
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Slot};

    use super::super::lines::tests::full;
    use super::super::lines::{Folder, Place, alone, lines, nameless};
    use super::*;
    use crate::menus::stash::layout as stash;

    const WIDTHS: [f32; 4] = [320.0, 373.0, 427.0, 560.0];

    fn is_apart(one: Area, other: Area) -> bool {
        one.x + one.wide <= other.x
            || other.x + other.wide <= one.x
            || one.y + one.high <= other.y
            || other.y + other.high <= one.y
    }

    #[test]
    fn the_button_covers_nothing_of_the_stash() {
        for width in WIDTHS {
            let corner = corner(width);
            assert!(corner.x + corner.wide <= width && corner.y + corner.high <= HIGH);
            for slot in Slot::ALL {
                assert!(is_apart(corner, stash::slot(slot).0), "{slot:?}");
            }
            for (grid, size) in [
                (Grid::Backpack, stash::LARGEST_PACK),
                (Grid::Vest, stash::LARGEST_POCKETS),
                (Grid::Container, stash::LARGEST_BOX),
            ] {
                let (x, y) = stash::grid(grid);
                let area = Area {
                    x,
                    y,
                    wide: f32::from(size.wide) * stash::TILE,
                    high: f32::from(size.high) * stash::TILE,
                };
                assert!(is_apart(corner, area), "{grid:?}");
            }
        }
    }

    #[test]
    fn everything_has_room_beside_each_other() {
        let state = full();
        let open = [Folder::Friends, Folder::Notifications, Folder::Blocked];
        let folders = lines(&state, &open, &Place::Folders, None);
        let adding = lines(&state, &open, &Place::Adding("W".repeat(16)), None);
        let all = [folders, adding, nameless(&"W".repeat(16)), alone("Nobody")];
        for (lines, width) in all.iter().flat_map(|one| WIDTHS.map(|width| (one, width))) {
            let dialogue = dialogue(width);
            assert!(dialogue.x >= 0.0);
            assert!(window(lines, width) >= 5, "{}", window(lines, width));
            for scroll in 0..=last(lines, width) {
                for one in placed(lines, scroll, width) {
                    let Placed { line, area, .. } = &one;
                    let words = area.x + line.inward + wide(&line.words);
                    let end = one.end - wide(&line.end);
                    assert!(words + 3.0 <= end, "{:?} and {:?}", line.words, line.end);
                    assert!(area.y + area.high <= dialogue.y + dialogue.high);
                }
            }
            // The last one can be seen.
            let placed = placed(lines, last(lines, width), width);
            assert!(
                placed
                    .iter()
                    .any(|one| one.line == lines.rest.last().unwrap())
            );
        }
    }

    #[test]
    fn choices_stay_in_the_picture() {
        for point in [(0.0, 0.0), (319.0, 239.0), (200.0, 100.0)] {
            for row in choices(2, 80.0, point, 320.0) {
                assert!(row.x >= 0.0 && row.x + row.wide <= 320.0);
                assert!(row.y >= 0.0 && row.y + row.high <= HIGH);
            }
        }
    }
}
