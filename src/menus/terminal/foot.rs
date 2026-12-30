//! What the keys do, at the foot of the glass. Each can be clicked instead.

use super::character;
use super::layout::{self, Area};
use super::pen::{FAINT, GREEN, Pen};
use super::view::Seen;
use crate::menus::input::Input;
use crate::menus::letters::width;
use crate::menus::screens::{Screen, Tab, Trade};

/// Between a key and what it does, and between that and the next one.
const GAP: f32 = 5.0;
const APART: f32 = 7.0;

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    Back,
    Choose,
    /// To all that is the same.
    ChooseAll,
    Details,
    /// To the next row.
    Next,
    /// It is not one key.
    Nothing,
    /// Take the gear off the figure, or put it on again.
    Gear,
}

pub struct Hint {
    key: &'static str,
    words: &'static str,
    does: Does,
}

/// What can be done now.
pub fn hints(seen: Seen) -> Vec<Hint> {
    let Seen { pages, counter, .. } = seen;
    let hint = |key, words, does| Hint { key, words, does };
    let mut hints = vec![hint("ESC", "back", Does::Back)];
    let more = match seen.closely.is_open() {
        true => hint("W S", "next one", Does::Next),
        false => hint("F", "details", Does::Details),
    };
    let chosen = counter.offers().get(pages.selected());
    match (pages.screen(), chosen) {
        (Screen::Terminal(Tab::Traders | Tab::Market), _) => {
            if pages.why_shut(pages.selected()).is_none() {
                hints.push(hint("ENTER", "open", Does::Choose));
            }
        }
        (screen, _) if screen.section().is_some() => {
            let does = match screen {
                Screen::Looks(_) => "wear",
                _ => "spend",
            };
            if character::can(seen) {
                hints.push(hint("ENTER", does, Does::Choose));
            }
            hints.push(hint("F", "inspect", Does::Details));
            let gear = match seen.mirror.is_bare() {
                true => "gear on",
                false => "gear off",
            };
            hints.push(hint("G", gear, Does::Gear));
        }
        (Screen::Buy(_), Some(_)) => {
            hints.push(hint("ENTER", "buy", Does::Choose));
            hints.push(more);
        }
        (Screen::Market(trade), Some(_)) => {
            let does = match trade {
                Trade::Buy => "buy",
                Trade::Sell => "offer",
                Trade::Own => "take back",
            };
            hints.push(hint("ENTER", does, Does::Choose));
            if trade == Trade::Sell && !seen.closely.is_open() {
                hints.push(hint("0-9", "type a price", Does::Nothing));
            }
            hints.push(more);
        }
        (Screen::Sell(_), Some(offer)) => {
            hints.push(hint("ENTER", "sell", Does::Choose));
            if offer.many > 1 {
                hints.push(hint("SHIFT", "all of it", Does::ChooseAll));
            }
            hints.push(more);
        }
        _ => {}
    }
    hints
}

/// Where each of them is.
fn places(hints: &[Hint]) -> impl Iterator<Item = (&Hint, Area)> {
    let mut x = layout::FOOT_LEFT;
    hints.iter().map(move |hint| {
        let wide = width(hint.key) + GAP + width(hint.words);
        let area = Area {
            x,
            y: layout::FOOT,
            wide,
            high: 11.0,
        };
        x += wide + APART;
        (hint, area)
    })
}

/// Write them down. Returns where they end.
pub fn show(pen: &mut Pen, hints: &[Hint]) -> f32 {
    let mut end = layout::FOOT_LEFT;
    for (hint, area) in places(hints) {
        pen.write(hint.key, area.x, area.y, GREEN);
        pen.write(hint.words, area.x + width(hint.key) + GAP, area.y, FAINT);
        end = area.x + area.wide;
    }
    end
}

/// A click on one of them is as good as its key.
pub fn click(hints: &[Hint], at: (f32, f32), input: &mut Input) {
    let under = places(hints).find(|(_, area)| area.holds(at));
    let Some((hint, _)) = under.filter(|_| input.click) else {
        return;
    };
    input.click = false;
    match hint.does {
        Does::Nothing => {}
        Does::Back => input.back = true,
        Does::Choose => input.choose = true,
        Does::ChooseAll => (input.choose, input.quick) = (true, true),
        Does::Details => input.details = true,
        Does::Next => input.down = true,
        Does::Gear => input.own = true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_stay_on_the_glass_and_do_what_they_say() {
        let hint = |key, words, does| Hint { key, words, does };
        // As many as there ever are.
        let hints = [
            hint("ESC", "back", Does::Back),
            hint("ENTER", "sell", Does::Choose),
            hint("SHIFT", "all of it", Does::ChooseAll),
            hint("F", "details", Does::Details),
        ];
        let mut done = Vec::new();
        for (_, area) in places(&hints) {
            assert!(area.x + area.wide <= 281.0, "with room for the cursor");
            let mut input = Input {
                click: true,
                ..Input::default()
            };
            click(&hints, (area.x + 2.0, area.y + 2.0), &mut input);
            assert!(!input.click);
            done.push((input.back, input.choose, input.quick, input.details));
        }
        assert_eq!(
            done,
            [
                (true, false, false, false),
                (false, true, false, false),
                (false, true, true, false),
                (false, false, false, true)
            ]
        );
        let mut input = Input {
            click: true,
            ..Input::default()
        };
        click(&hints, (150.0, 100.0), &mut input);
        assert!(input.click && !input.choose);
    }
}
