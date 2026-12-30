//! What the booth's old computer shows. Its places are for a picture 320 pixels wide, and
//! move along with the middle of a wider one.

use super::character::Section;
use super::{Act, Page, Row, Screen};
use crate::content::traders::{self, Trader};
use crate::menus::terminal::layout::{LIT, NAME, PITCH, TOP, WINDOW};

/// Longer lines would run off the glass.
#[cfg(test)]
pub const LONGEST: usize = 32;
/// More traders than this scroll, so that there is room below them.
const TRADERS_AT_ONCE: usize = 7;
/// Where the names of the traders start.
pub const WHO: f32 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Traders,
    Market,
    Character,
}

impl Tab {
    pub const ALL: [Self; 3] = [Self::Traders, Self::Market, Self::Character];

    pub fn name(self) -> &'static str {
        match self {
            Self::Traders => "TRADERS",
            Self::Market => "MARKET",
            Self::Character => "CHARACTER",
        }
    }

    /// The one beside it, if there is one on that side.
    pub fn beside(self, right: bool) -> Option<Self> {
        let at = self as usize;
        let next = if right {
            Some(at + 1)
        } else {
            at.checked_sub(1)
        };
        Self::ALL.get(next?).copied()
    }
}

/// The lists of the market.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trade {
    Buy,
    Sell,
    Own,
}

impl Trade {
    pub const ALL: [Self; 3] = [Self::Buy, Self::Sell, Self::Own];

    pub fn name(self) -> &'static str {
        match self {
            Self::Buy => "BUY",
            Self::Sell => "SELL",
            Self::Own => "MY OFFERS",
        }
    }

    /// The one after it or before it, around.
    pub fn beside(self, after: bool) -> Self {
        let by = if after { 1 } else { Self::ALL.len() - 1 };
        Self::ALL[(self as usize + by) % Self::ALL.len()]
    }
}

pub fn page(tab: Tab) -> Page {
    match tab {
        Tab::Traders => {
            let open = |(i, trader): (usize, &Trader)| {
                // Who only buys has nothing else to show.
                let screen = match trader.sells.is_empty() && !trader.takes.is_empty() {
                    true => Screen::Sell(i),
                    false => Screen::Buy(i),
                };
                Row::Choice(trader.call_sign, Act::Open(screen))
            };
            let rows: Vec<Row> = traders::all().iter().enumerate().map(open).collect();
            let window = if rows.len() > TRADERS_AT_ONCE {
                TRADERS_AT_ONCE
            } else {
                0
            };
            Page {
                rows,
                window,
                body: (WHO, TOP),
                pitch: PITCH,
                reach: 270.0,
                ..Page::default()
            }
        }
        Tab::Market => {
            let open = |trade: Trade| Row::Choice(trade.name(), Act::Open(Screen::Market(trade)));
            Page {
                rows: Trade::ALL.map(open).into(),
                body: (WHO, TOP),
                pitch: PITCH,
                reach: 270.0,
                ..Page::default()
            }
        }
        Tab::Character => Section::Stats.page(),
    }
}

/// The list of what can be bought or sold. Its rows are given to it when it is open.
pub fn deals() -> Page {
    Page {
        body: (NAME, TOP),
        // As far as the price.
        reach: LIT.0 + LIT.1 - NAME,
        pitch: PITCH,
        window: WINDOW,
        ..Page::default()
    }
}

/// Whether a line is written in amber.
pub fn warns(line: &str) -> bool {
    let refused = ["NOT ", "NO ", "AGAIN", "NOTHING", "THE PRICE", "TAKES"];
    line.starts_with("WIP") || refused.iter().any(|start| line.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_are_beside_each_other() {
        assert_eq!(Tab::Traders.beside(false), None);
        assert_eq!(Tab::Traders.beside(true), Some(Tab::Market));
        assert_eq!(Tab::Character.beside(false), Some(Tab::Market));
        assert_eq!(Tab::Character.beside(true), None);
    }

    #[test]
    fn every_line_fits_on_the_glass() {
        for page in Tab::ALL.map(page) {
            for line in page.lines {
                assert!(line.len() <= LONGEST, "{line}");
            }
        }
    }
}
