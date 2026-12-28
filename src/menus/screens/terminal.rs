//! What the booth's old computer shows. Its places are for a picture 320 pixels wide, and
//! move along with the middle of a wider one.

use backup_sim::character::Stat;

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
/// Where the stats start.
const STATS: (f32, f32) = (22.0, 53.0);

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
            let lines = [
                "ATDT 0451",
                "NO CARRIER",
                "",
                "Nobody else is on the line yet.",
            ];
            Page {
                lines: lines.map(String::from).into(),
                body: (WHO, TOP),
                ..Page::default()
            }
        }
        Tab::Character => {
            let spend = |stat| Row::Choice(stat_name(stat), Act::Spend(stat));
            Page {
                rows: Stat::ALL.into_iter().map(spend).collect(),
                body: STATS,
                // Beside the diagram.
                reach: 164.0,
                ..Page::default()
            }
        }
    }
}

pub fn stat_name(stat: Stat) -> &'static str {
    match stat {
        Stat::Strength => "STRENGTH",
        Stat::Dexterity => "DEXTERITY",
        Stat::Agility => "AGILITY",
        Stat::Stamina => "STAMINA",
        Stat::Intelligence => "INTELLIGENCE",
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
    let refused = ["NOT ", "NO ROOM", "AGAIN", "NOTHING"];
    line == "NO CARRIER"
        || line.starts_with("WIP")
        || refused.iter().any(|start| line.starts_with(start))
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
