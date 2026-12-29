//! What can be done with a thing, in a list at the pointer.

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Grid, Id, Place, Slot, Stash};

use super::bag;
use super::drag::{has_parts, has_places};
use super::layout::{self, Area};
use super::pictures::Shown;
use super::work;
use crate::content::placeholders;
use crate::loot::Deed;
use crate::menus::fits::has_place;

const ROW: f32 = 12.0;
const WIDE: f32 = 142.0;
/// The size of the narrowest picture.
const NARROWEST: f32 = 320.0;
const HIGH: f32 = 240.0;
/// More guns than this are not offered.
const GUNS: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Use it up, to get better.
    Use,
    /// To the other side.
    Across,
    /// Into the backpack or a pocket, though it could be worn.
    Pack,
    /// Onto this gun.
    Fit(Id),
    /// Fold its stock, or open it.
    Flip,
    /// Show what is on it.
    Look,
    /// Show all that there is to know about it.
    Details,
    /// Show what else goes where this is.
    Others,
    /// See what is in it, where it lies.
    Open,
    /// Look at its model closely.
    Inspect,
    /// Put loose rounds of this kind into it.
    Load(String),
    /// Take the rounds out of it.
    Unload,
    /// Ask whether to get rid of it, as it does not come back.
    Discard,
    /// Get rid of it.
    DiscardForGood,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Context {
    pub id: Id,
    at: (f32, f32),
    /// How many things are in it.
    holds: usize,
    pub choices: Vec<(Choice, String)>,
}

impl Context {
    /// For a thing that lies under `point`, in a picture this wide. `fixed` stays as it is.
    pub fn new(
        id: Id,
        point: (f32, f32),
        width: f32,
        stash: &Stash,
        catalogue: &Catalogue,
        fixed: &BTreeSet<Id>,
        in_raid: bool,
    ) -> Option<Self> {
        let packed = stash.get(id)?;
        let kind = catalogue.kind(&packed.item)?;
        let mut choices = Vec::new();
        let mut add = |choice, words: &str| choices.push((choice, words.to_owned()));
        if in_raid && placeholders::medicine(&packed.item.kind).is_some() {
            add(Choice::Use, "Use");
        }
        let holds = stash.held_in(id).count();
        if bag::can_open(id, stash, catalogue) {
            let words = match holds {
                _ if stash.is_closed(id) => "Look inside (?)".into(),
                0 => "Look inside: empty".into(),
                many => format!("Look inside ({many})"),
            };
            add(Choice::Open, &words);
        }
        let has_window = has_parts(id, stash, catalogue);
        if !has_window {
            add(Choice::Details, "Details");
        }
        if has_window || Shown::is_there(&packed.item.kind) {
            add(Choice::Inspect, "Inspect");
        }
        for (kind, count) in stash.rounds_for(id, fixed, catalogue) {
            // It is loaded from their side, and not they from it.
            if work::is_magazine(id, stash, catalogue) {
                let name = placeholders::looks(&kind).name;
                add(Choice::Load(kind), &format!("Load {name} ({count})"));
            }
        }
        if work::is_magazine(id, stash, catalogue) && packed.item.count > 0 {
            add(Choice::Unload, "Unload");
        }
        let packs = stash.clone().stow(id, catalogue).is_ok();
        match packed.place {
            Place::Tiles {
                grid: Grid::Stash, ..
            } => {
                let is_free = |slot: &Slot| Some(slot.takes()) == kind.worn;
                let mut slots = Slot::ALL.into_iter().filter(is_free);
                let wears = slots.any(|slot| stash.worn(slot).is_none());
                if wears {
                    add(Choice::Across, "Put on");
                }
                let words = if in_raid { "Take" } else { "Pack it" };
                if packs {
                    add(Choice::Pack, words);
                } else if !wears {
                    // It says why not.
                    add(Choice::Across, words);
                }
            }
            Place::Tiles { .. } => {
                add(
                    Choice::Across,
                    if in_raid {
                        "Put down"
                    } else {
                        "Put in the stash"
                    },
                );
            }
            Place::Worn(_) | Place::Fitted { .. } => {
                // Which ones those are is said below the stash.
                let words = match stash.comes_off_with(id, catalogue).len() {
                    0 => "Take off".into(),
                    1 => "Take off with 1 more".into(),
                    more => format!("Take off with {more} more"),
                };
                add(Choice::Across, &words);
            }
        }
        let guns = stash.things().filter(|(gun, _)| !fixed.contains(gun));
        let takes = |gun| has_place(stash.takes(gun, &packed.item, Some(id), catalogue));
        let guns = guns.filter(|(gun, _)| takes(*gun));
        let on = |gun| matches!(packed.place, Place::Fitted { to, .. } if to == gun);
        for (gun, host) in guns.filter(|(gun, _)| !on(*gun)).take(GUNS) {
            let name = placeholders::looks(&host.item.kind).name;
            let words = match host.place {
                Place::Worn(_) => format!("Fit to {name}, worn"),
                _ => format!("Fit to the {name}"),
            };
            add(Choice::Fit(gun), &words);
        }
        if stash.can_flip(id, catalogue) {
            let is_open = stash.is_open(id, catalogue);
            let words = if is_open {
                "Fold the stock"
            } else {
                "Open the stock"
            };
            add(Choice::Flip, words);
        }
        // On a gun that is seen in its window.
        if matches!(packed.place, Place::Fitted { to, .. } if !has_parts(to, stash, catalogue)) {
            add(Choice::Others, "What else fits here");
        }
        if has_places(id, stash, catalogue) && !has_window {
            add(Choice::Look, "See what is on it");
        }
        if !in_raid {
            add(Choice::Discard, "Throw away");
        }
        if fixed.contains(&id) {
            // It can still be looked at.
            choices.retain(|(choice, _)| {
                matches!(
                    choice,
                    Choice::Details
                        | Choice::Others
                        | Choice::Inspect
                        | Choice::Look
                        | Choice::Open
                )
            });
        }
        let at = beside(point, width.max(NARROWEST), choices.len() as f32 * ROW);
        Some(Self {
            id,
            at,
            choices,
            holds,
        })
    }

    /// Without what would only frighten somebody who has a copy of their things in front of them.
    pub fn harmless(mut self) -> Self {
        self.choices
            .retain(|(choice, _)| *choice != Choice::Discard);
        self
    }

    /// Ask once more before something is thrown away.
    pub fn ask_again(&mut self) {
        let sure = match self.holds {
            0 => "Sure? Gone for good".into(),
            1 => "Sure? With 1 thing in it".into(),
            many => format!("Sure? With {many} things in it"),
        };
        for (choice, words) in &mut self.choices {
            if *choice == Choice::Discard {
                (*choice, *words) = (Choice::DiscardForGood, sure.clone());
            }
        }
    }

    /// Around all of it.
    pub fn area(&self) -> Area {
        Area {
            x: self.at.0,
            y: self.at.1,
            wide: WIDE,
            high: self.choices.len() as f32 * ROW,
        }
    }

    pub fn row(&self, row: usize) -> Area {
        let y = self.at.1 + row as f32 * ROW;
        let high = ROW;
        Area {
            y,
            high,
            ..self.area()
        }
    }

    pub fn under(&self, point: (f32, f32)) -> Option<Choice> {
        let mut rows = (0..).zip(&self.choices);
        let (_, (choice, _)) = rows.find(|(row, _)| self.row(*row).holds(point))?;
        Some(choice.clone())
    }

    /// Whether words that start there would show through it.
    pub fn covers(&self, (x, y): (f32, f32)) -> bool {
        let Area { wide, high, .. } = self.area();
        let across = x < self.at.0 + wide && x + layout::TILE * 4.0 > self.at.0;
        across && y < self.at.1 + high && y + ROW > self.at.1
    }
}

/// Where a list this high goes that is opened at `point`, in a picture this wide. If there is no
/// room below, it goes beside it, so that a second click does not choose whatever comes to lie
/// there.
fn beside(point: (f32, f32), width: f32, high: f32) -> (f32, f32) {
    let (x, y) = point;
    let (furthest, lowest) = (width - WIDE - 2.0, HIGH - high - 2.0);
    if y <= lowest {
        return (x.min(furthest), y);
    }
    let right = x + 2.0;
    let left = (x - WIDE - 2.0).max(0.0);
    (if right <= furthest { right } else { left }, lowest)
}

impl Choice {
    /// Whether it is about the rounds in something, and not about where that is.
    pub fn is_about_rounds(&self) -> bool {
        matches!(self, Self::Load(_) | Self::Unload)
    }

    /// What it does with a thing, if it does anything.
    pub fn deed(&self, id: Id) -> Option<Deed> {
        let most = u16::MAX;
        Some(match self {
            Self::Use
            | Self::Look
            | Self::Details
            | Self::Others
            | Self::Inspect
            | Self::Open
            | Self::Discard => return None,
            Self::Load(kind) => Deed::Load {
                kind: kind.clone(),
                to: id,
                most,
            },
            Self::Unload => Deed::Unload { id, most },
            Self::DiscardForGood => Deed::ThrowAway(id),
            Self::Across => Deed::Across(id),
            Self::Pack => Deed::Pack(id),
            Self::Flip => Deed::Flip(id),
            Self::Fit(gun) => Deed::Fit { id, on: *gun },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_down_nothing_comes_to_lie_under_the_pointer() {
        let high = 9.0 * ROW;
        for width in [320.0, 427.0, 560.0] {
            for (x, y) in (0..width as i32).flat_map(|x| (0..240).map(move |y| (x, y))) {
                let point = (x as f32, y as f32);
                let (left, top) = beside(point, width, high);
                assert!(left >= 0.0 && left + WIDE <= width, "{point:?}");
                assert!(top >= 0.0 && top + high <= HIGH, "{point:?}");
                let area = Area {
                    x: left,
                    y: top,
                    wide: WIDE,
                    high,
                };
                // Or else the first one, which only shows something.
                assert!(!area.holds(point) || top == point.1, "{point:?}");
            }
        }
    }
}
