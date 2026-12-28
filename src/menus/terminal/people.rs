//! The traders: what each deals in, how much there is, and what the chosen one says.

use super::layout::{self, Area};
use super::pen::{AMBER, DARK, DIM, FAINT, GREEN, Pen};
use crate::content::traders;
use crate::menus::pages::Pages;
use crate::menus::screens::terminal::WHO;

const DEALS_IN: f32 = 110.0;
/// Where these end.
const SELLS: f32 = 248.0;
const PAYS: f32 = 292.0;
/// How wide a chosen row is lit.
const LIT: (f32, f32) = (22.0, 274.0);
/// Above what the chosen one says.
const RULE: f32 = 146.0;
const SAYS: (f32, f32) = (84.0, 152.0);
const HELPS: f32 = 176.0;
const LINE: f32 = 12.0;

/// `help` says how much of what the chosen one sells goes on the player's guns.
pub fn show(pen: &mut Pen, pages: &Pages, help: &[String]) {
    let y = layout::HEADER;
    pen.write("WHO", WHO, y, DIM);
    pen.write("DEALS IN", DEALS_IN, y, DIM);
    pen.write_to("SELLS", SELLS, y, DIM);
    pen.write_to("PAYS", PAYS, y, DIM);
    for (row, trader) in traders::all().iter().enumerate() {
        if !pages.shows(row) {
            continue;
        }
        let y = pages.row_top(row);
        let (mut name, mut other, mut warns) = (GREEN, FAINT, AMBER);
        if row == pages.selected() {
            let lit = Area {
                x: LIT.0,
                y,
                wide: LIT.1,
                high: layout::PITCH - 1.0,
            };
            pen.fill(lit, GREEN);
            (name, other, warns) = (DARK, DARK, DARK);
        }
        let y = y + 1.0;
        pen.type_out(trader.call_sign, WHO, y, name);
        pen.type_out(trader.deals_in, DEALS_IN, y, other);
        if trader.sells.is_empty() && trader.takes.is_empty() {
            pen.write_to("WIP", SELLS, y, warns);
            continue;
        }
        pen.write_to(&trader.sells.len().to_string(), SELLS, y, other);
        pen.write_to(&format!("{}%", trader.pays), PAYS, y, other);
    }
    let [above, below] = pages.more();
    if above + below > 0 {
        let count = pages.page().rows.len();
        let words = format!("{}-{} of {count}", above + 1, count - below);
        pen.write_to(&words, PAYS, RULE - LINE, FAINT);
    }
    pen.rule(RULE, FAINT);
    let Some(trader) = traders::all().get(pages.selected()) else {
        return;
    };
    let (x, mut y) = SAYS;
    for line in trader.says {
        pen.type_out(line, x, y, FAINT);
        y += LINE;
    }
    for (line, y) in help.iter().zip([HELPS, HELPS + LINE]) {
        pen.type_out(line, x, y, AMBER);
    }
}
