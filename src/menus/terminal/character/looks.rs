//! What the player can look like, of one kind. The chosen one is seen on the figure beside it.

use crate::content::looks::{Kind, Looks, all};
use crate::menus::letters::width;
use crate::menus::pages::Pages;
use crate::menus::terminal::layout::{Area, PLACE};
use crate::menus::terminal::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen, SHADE};

/// In a row: its colours, and the name.
const SAMPLE: (f32, f32) = (22.0, 11.0);
const NAME: f32 = 106.0;
const HIGH: f32 = 13.0;
/// Below them, what everybody wants to know.
const SAYS: [(&str, f32); 2] = [
    ("Changes no numbers.", 184.0),
    ("Stays when you die.", 195.0),
];
const WORN: &str = "WORN";

pub fn show(pen: &mut Pen, pages: &Pages, kind: Kind, worn: &Looks) {
    for (row, look) in all(kind).iter().enumerate() {
        if !pages.shows(row) {
            continue;
        }
        let (y, x) = (pages.row_top(row), NAME - 3.0);
        let is_chosen = row == pages.selected();
        if is_chosen {
            let (wide, high) = (PLACE.1 - x, HIGH);
            pen.fill(Area { x, y, wide, high }, GREEN);
        }
        samples(pen, kind, row, y + 1.0);
        let (name, mark) = if is_chosen {
            (DARK, DARK)
        } else {
            (GREEN, AMBER)
        };
        pen.type_out(&look.name, NAME, y + 2.0, name);
        if row == worn.number(kind) {
            pen.write_to(WORN, PLACE.1 - 2.0, y + 2.0, mark);
        }
    }
    let more = pages.more();
    if more != [0, 0] {
        let words = format!("{} more", more[0] + more[1]);
        pen.write(&words, PLACE.1 - width(&words) - 2.0, SAYS[0].1, FAINT);
    }
    for (words, y) in SAYS {
        pen.write(words, PLACE.0 + 2.0, y, DIM);
    }
}

/// The two colours that there is most of. Nothing is there of hair that is not.
fn samples(pen: &mut Pen, kind: Kind, row: usize, y: f32) {
    let ((wide, high), x) = (SAMPLE, PLACE.0);
    let Some(look) = all(kind).get(row) else {
        return;
    };
    if kind == Kind::Hair && look.shows.is_empty() {
        return pen.frame(Area { x, y, wide, high }, SHADE);
    }
    let half = wide / 2.0;
    for (at, shade) in kind.samples().into_iter().enumerate() {
        let [r, g, b] = look.of(shade);
        let area = Area {
            x: x + at as f32 * half,
            y,
            wide: half,
            high,
        };
        pen.fill(area, beam::Color::rgb(r, g, b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::screens::Section;
    use crate::menus::screens::character::LOOKS_AT_ONCE;

    #[test]
    fn names_and_what_is_said_have_room() {
        for kind in Kind::ALL {
            for look in all(kind) {
                let end = NAME + width(&look.name) + 4.0;
                assert!(end + width(WORN) <= PLACE.1 - 2.0, "{}", look.name);
            }
            let page = Section::Looks(kind).page();
            let end = page.body.1 + LOOKS_AT_ONCE as f32 * page.pitch;
            assert!(end <= SAYS[0].1);
        }
    }
}
