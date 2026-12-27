//! What the booth's old computer shows. Its places are for a picture 320 pixels wide, and
//! move along with the middle of a wider one.

use super::{Act, Page, Row, Screen};
use crate::content::traders::{Good, TRADERS, Trader};

/// Longer lines would run off the glass.
#[cfg(test)]
pub const LONGEST: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Traders,
    Market,
}

impl Tab {
    pub const ALL: [Self; 2] = [Self::Traders, Self::Market];

    pub fn name(self) -> &'static str {
        match self {
            Self::Traders => "TRADERS",
            Self::Market => "MARKET",
        }
    }
}

fn on_the_glass(lines: Vec<String>, rows: Vec<Row>) -> Page {
    Page {
        lines,
        rows,
        body: (62.0, 58.0),
        ..Page::default()
    }
}

pub fn page(tab: Tab) -> Page {
    let back = Row::Choice("Back", Act::Back);
    match tab {
        Tab::Traders => {
            let open = |(i, trader): (usize, &Trader)| {
                Row::Choice(trader.call_sign, Act::Open(Screen::Trader(i)))
            };
            let mut rows: Vec<Row> = TRADERS.iter().enumerate().map(open).collect();
            rows.push(back);
            on_the_glass(Vec::new(), rows)
        }
        Tab::Market => {
            let lines = [
                "ATDT 0451",
                "NO CARRIER",
                "",
                "Nobody else is on the line yet.",
            ];
            on_the_glass(lines.map(String::from).into(), vec![back])
        }
    }
}

/// One of the traders, by its place in the list, and what it sells.
pub fn trader(index: usize) -> Page {
    let trader = &TRADERS[index];
    let mut lines = vec![format!("{}: {}", trader.call_sign, trader.deals_in)];
    let order =
        |(i, good): (usize, &Good)| Row::Choice(good.name, Act::Open(Screen::Order(index, i)));
    let mut rows: Vec<Row> = trader.sells.iter().enumerate().map(order).collect();
    rows.push(Row::Choice("Back", Act::Back));
    if trader.sells.is_empty() {
        lines.extend([String::new(), "WIP: NOTHING FOR SALE YET".into()]);
        return on_the_glass(lines, rows);
    }
    Page {
        // The large picture is not part of the list.
        reach: 100.0,
        ..on_the_glass(lines, rows)
    }
}

/// What a trader says when one wants to buy.
pub fn order(trader: usize, good: usize) -> Page {
    let good = &TRADERS[trader].sells[good];
    let lines = vec![good.name.into(), "WIP: NO BUYING".into()];
    on_the_glass(lines, vec![Row::Choice("Back", Act::Back)])
}

/// Whether a line is written in amber.
pub fn warns(line: &str) -> bool {
    line == "NO CARRIER" || line.starts_with("WIP")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_fits_on_the_glass() {
        let traders = (0..TRADERS.len()).map(trader);
        for page in Tab::ALL.map(page).into_iter().chain(traders) {
            for line in page.lines {
                assert!(line.len() <= LONGEST, "{line}");
            }
        }
        for trader in TRADERS {
            // They stand in two columns.
            assert!(trader.call_sign.len() <= 12, "{trader:?}");
            assert!(trader.deals_in.len() <= 15, "{trader:?}");
        }
    }
}
