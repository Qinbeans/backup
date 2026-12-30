//! What there is on the market, and how it works.

use super::layout::{self, Area};
use super::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen};
use crate::menus::pages::Pages;
use crate::menus::screens::Trade;
use crate::menus::screens::terminal::WHO;
use crate::menus::shop::{Counter, NO_RADIO, NOBODY};
use crate::menus::workbench::Need;
use crate::trade::market::{DAYS, KEEPS, OFFERS};

/// How wide a chosen row is lit.
const LIT: (f32, f32) = (22.0, 274.0);
const COUNT: f32 = 292.0;
/// Where it ends how much there is of what a radio takes.
const NEEDS: f32 = 200.0;
const RULE: f32 = 98.0;
const SAYS: f32 = 104.0;
const LINE: f32 = 12.0;

pub fn show(pen: &mut Pen, pages: &Pages, counter: &Counter) {
    pen.write("FROM PLAYER TO PLAYER", WHO, layout::HEADER, DIM);
    let counts = counter.stall().counts();
    for (row, trade) in Trade::ALL.into_iter().enumerate() {
        let y = pages.row_top(row);
        // What takes a radio is grey without one.
        let is_shut = pages.why_shut(row).is_some();
        let (mut name, mut other) = (if is_shut { FAINT } else { GREEN }, FAINT);
        if row == pages.selected() {
            let (x, wide) = LIT;
            let high = layout::PITCH - 1.0;
            pen.fill(Area { x, y, wide, high }, GREEN);
            (name, other) = (DARK, DARK);
        }
        pen.type_out(trade.name(), WHO, y + 1.0, name);
        let count = match (trade, counts) {
            _ if is_shut => "needs a radio".into(),
            (Trade::Buy, Some([all, _])) => format!("{all} on sale"),
            (Trade::Own, Some([_, own])) => format!("{own} of {OFFERS}"),
            _ => continue,
        };
        pen.write_to(&count, COUNT, y + 1.0, other);
    }
    pen.rule(RULE, FAINT);
    if let Some(needs) = counter.stall().lacks() {
        return radio(pen, needs);
    }
    if !counter.stall().is_on_the_line() {
        pen.type_out(NOBODY, WHO, SAYS, AMBER);
        pen.write("One has to be online for that.", WHO, SAYS + LINE, FAINT);
        return;
    }
    let lines = [
        format!("{KEEPS}% of each sale stays with the market."),
        format!("What nobody buys in {DAYS} days waits in MY OFFERS."),
        "What was sold is paid when you look here.".into(),
    ];
    for (line, y) in lines.iter().zip(0u8..) {
        pen.write(line, WHO, SAYS + LINE * f32::from(y), FAINT);
    }
}

/// What has to be made first, and how much of what it takes is there.
fn radio(pen: &mut Pen, needs: &[Need]) {
    pen.type_out(NO_RADIO, WHO, SAYS, AMBER);
    for (line, down) in [
        "Nobody hears you without one. It is made at the",
        "workbench in the Workshop. It takes:",
    ]
    .into_iter()
    .zip(1u8..)
    {
        pen.write(line, WHO, SAYS + LINE * f32::from(down), FAINT);
    }
    for (need, down) in needs.iter().zip(3u8..) {
        let y = SAYS + LINE * f32::from(down) + 2.0;
        let ink = if need.enough { GREEN } else { DIM };
        pen.write(&need.what, WHO + 8.0, y, ink);
        pen.write_to(&need.is, NEEDS, y, ink);
    }
}
