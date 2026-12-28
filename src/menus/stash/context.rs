//! What can be done with a thing, in a list at the pointer.

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Grid, Id, Place, Refusal, Slot, Stash};

use super::drag::has_places;
use super::layout::{self, Area};
use super::pictures::Shown;
use super::work;
use crate::content::placeholders;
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
        add(Choice::Details, "Details");
        if Shown::is_there(&packed.item.kind) {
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
            add(Choice::Fit(gun), &format!("Fit to the {name}"));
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
        if matches!(packed.place, Place::Fitted { .. }) {
            add(Choice::Others, "What else fits here");
        }
        if has_places(id, stash, catalogue) {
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
                    Choice::Details | Choice::Others | Choice::Inspect | Choice::Look
                )
            });
        }
        let high = choices.len() as f32 * ROW;
        Some(Self {
            id,
            at: (
                point.0.min(width.max(NARROWEST) - WIDE - 2.0),
                point.1.min(HIGH - high - 2.0),
            ),
            choices,
        })
    }

    /// Ask once more before something is thrown away.
    pub fn ask_again(&mut self) {
        for (choice, words) in &mut self.choices {
            if *choice == Choice::Discard {
                (*choice, *words) = (Choice::DiscardForGood, "Sure? Gone for good".into());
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

/// Do it, unless it is something that only the raid can do.
pub fn choose(
    choice: &Choice,
    id: Id,
    stash: &mut Stash,
    catalogue: &Catalogue,
) -> Result<(), Refusal> {
    match choice {
        Choice::Use
        | Choice::Look
        | Choice::Details
        | Choice::Others
        | Choice::Inspect
        | Choice::Load(_)
        | Choice::Unload
        | Choice::Discard => Ok(()),
        Choice::DiscardForGood => stash.throw_away(id, catalogue),
        Choice::Across => stash.quick_move(id, catalogue),
        Choice::Pack => stash.stow(id, catalogue),
        Choice::Flip => stash.flip(id, catalogue),
        Choice::Fit(gun) => stash.fit(id, *gun, catalogue),
    }
}
