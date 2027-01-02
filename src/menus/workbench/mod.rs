//! The workbench: what a recipe takes, how much of that there is, and making it. Only the view
//! draws.

mod view;

use backup_sim::stash::{Gives, Unmade};

use super::shop::Heard;
use crate::content::placeholders::{STASH_SIZE, looks};
use crate::content::recipes::{self, Entry};
use crate::logging::events;
use crate::storage::stash::Locker;
use crate::trade::Deal;
pub use view::View;

/// One of the things that have to be there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub what: String,
    /// How much of it there is.
    pub is: String,
    pub enough: bool,
    /// What is used up of it, if it is a thing.
    pub kind: Option<&'static str>,
}

/// How far somebody is with a recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Made,
    Ready,
    Blocked,
}

/// All that is said about a recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub name: &'static str,
    pub says: &'static str,
    /// First the things, and then what else has to be.
    pub needs: Vec<Need>,
    pub gives: String,
    pub state: State,
    /// What can be done now, or why nothing can.
    pub said: String,
}

/// The row that has been chosen once, and waits to be chosen again.
#[derive(Debug, Default)]
pub struct Bench {
    asked: Option<usize>,
    /// What was made, until somebody asks.
    made: Option<Deal>,
    /// Why nothing can be, if that has just been tried.
    refused: Option<&'static str>,
}

impl Bench {
    /// Which row is chosen now, if the workbench is open. Going elsewhere takes back the first of
    /// two choices.
    pub fn at(&mut self, row: Option<usize>) {
        self.asked = self.asked.filter(|asked| Some(*asked) == row);
        self.refused = self.refused.filter(|_| row.is_some());
    }

    /// What was made since the last time.
    pub fn made(&mut self) -> Option<Deal> {
        self.made.take()
    }

    /// Nothing can be made now, and this is why.
    pub fn refuse(&mut self, why: &'static str) -> Heard {
        (self.asked, self.refused) = (None, Some(why));
        Heard::Refusal
    }

    /// Make what is on a row: what it takes is gone then, so it has to be chosen twice. Returns
    /// what is heard.
    pub fn choose(&mut self, row: usize, locker: &mut Locker, level: u8) -> Option<Heard> {
        let recipe = &recipes::all().get(row)?.recipe;
        if locker.can_make(recipe, level).is_ok() && self.asked != Some(row) {
            self.asked = Some(row);
            return None;
        }
        (self.asked, self.refused) = (None, None);
        Some(match locker.make(recipe, level) {
            Ok(()) => {
                let (recipe, rows) = (recipe.id.as_str(), locker.rows());
                tracing::info!(event = events::RECIPE_MADE, recipe, rows);
                self.made = Some(Deal::Make {
                    recipe: recipe.into(),
                });
                Heard::Deal
            }
            Err(_) => Heard::Refusal,
        })
    }

    /// What a radio takes, as long as there is none.
    pub fn for_a_radio(&self, locker: &Locker, level: u8) -> Option<Vec<Need>> {
        let is_it = |entry: &Entry| entry.recipe.gives == Gives::Radio;
        let row = recipes::all().iter().position(is_it)?;
        let sheet = self.sheet(row, locker, level)?;
        (sheet.state != State::Made).then_some(sheet.needs)
    }

    /// What is said about the recipe on a row to somebody with this crafting level.
    pub fn sheet(&self, row: usize, locker: &Locker, level: u8) -> Option<Sheet> {
        let Entry { recipe, name, says } = recipes::all().get(row)?;
        let can = locker.can_make(recipe, level);
        let is_made = can == Err(Unmade::Done);
        let mut needs: Vec<Need> = recipe
            .needs
            .iter()
            .map(|(kind, count)| {
                let has = locker.stash.to_use(kind);
                Need {
                    what: looks(kind).name.into(),
                    is: match is_made {
                        true => count.to_string(),
                        false => format!("{has} of {count}"),
                    },
                    enough: is_made || has >= usize::from(*count),
                    kind: Some(known(kind)),
                }
            })
            .collect();
        let missing: Vec<_> = needs.iter().filter(|need| !need.enough).collect();
        let missing = match missing[..] {
            [one] => format!("Missing: {}", one.what.to_lowercase()),
            _ => "Not enough materials".into(),
        };
        needs.push(Need {
            what: format!("Crafting level {}", recipe.level),
            is: format!("yours {level}"),
            enough: is_made || level >= recipe.level,
            kind: None,
        });
        let before = recipe.after.as_deref().and_then(recipes::named);
        needs.extend(before.map(|before| {
            let is_there = locker.made.contains(&before.recipe.id);
            Need {
                what: before.name.into(),
                is: if is_there { "made" } else { "not made" }.into(),
                enough: is_made || is_there,
                kind: None,
            }
        }));
        let said = match can {
            _ if self.refused.is_some() => self.refused.unwrap_or_default().into(),
            Ok(()) if self.asked == Some(row) => "Choose again to make it".into(),
            Ok(()) => "Choose it to make it".into(),
            Err(Unmade::Done) => "Made".into(),
            Err(Unmade::TooEarly) => {
                format!("{} comes first", before.map_or("Another", |one| one.name))
            }
            Err(Unmade::TooHard) => "It takes more Intelligence".into(),
            Err(Unmade::Missing) => missing,
        };
        Some(Sheet {
            name,
            says,
            needs,
            gives: gives(recipe.gives, before.map(|before| before.recipe.gives)),
            state: state(can),
            said,
        })
    }
}

fn state(can: Result<(), Unmade>) -> State {
    match can {
        Ok(()) => State::Ready,
        Err(Unmade::Done) => State::Made,
        Err(_) => State::Blocked,
    }
}

/// How far somebody is with each recipe.
fn states(locker: &Locker, level: u8) -> impl Iterator<Item = State> {
    let all = recipes::all().iter();
    all.map(move |entry| state(locker.can_make(&entry.recipe, level)))
}

/// The name of a kind for as long as the game runs.
fn known(kind: &str) -> &'static str {
    crate::content::placeholders::kind(kind.trim_start_matches("placeholder:")).unwrap_or_default()
}

/// What a recipe gives, after what the one before it gave.
fn gives(gives: Gives, before: Option<Gives>) -> String {
    let tiles = |rows: u8| u16::from(rows) * u16::from(STASH_SIZE.wide);
    let rows = match gives {
        Gives::Rows(rows) => rows,
        Gives::Range => return "Opens the range".into(),
        Gives::Gunbench => return "Opens the gunbench".into(),
        Gives::Radio => return "Opens the market".into(),
    };
    let before = match before {
        Some(Gives::Rows(rows)) => rows,
        Some(Gives::Range | Gives::Gunbench | Gives::Radio) | None => STASH_SIZE.high,
    };
    let more = tiles(rows.saturating_sub(before));
    format!("Stash: {} tiles, {more} more", tiles(rows))
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::Grid;

    use super::*;

    fn lay_out(locker: &mut Locker, kind: &str, count: u16) {
        for _ in 0..count {
            let item = locker.catalogue.new_item(&format!("placeholder:{kind}"));
            let (stash, all) = (&mut locker.stash, &locker.catalogue);
            stash.add_anywhere(&item, Grid::Stash, all).unwrap();
        }
    }

    #[test]
    fn it_says_why_not_until_it_can_be_made_and_asks_once() {
        let mut locker = Locker::unsaved().unwrap();
        let mut bench = Bench::default();
        let said = |bench: &Bench, locker: &Locker, row, level| {
            let sheet = bench.sheet(row, locker, level).unwrap();
            (sheet.state, sheet.said)
        };
        let blocked = |why: &str| (State::Blocked, why.to_owned());
        let hard = blocked("It takes more Intelligence");
        assert_eq!(said(&bench, &locker, 0, 3), hard);
        let missing = blocked("Not enough materials");
        assert_eq!(said(&bench, &locker, 0, 4), missing);
        let early = blocked("Extra shelf comes first");
        assert_eq!(said(&bench, &locker, 1, 10), early);
        assert_eq!(bench.choose(0, &mut locker, 4), Some(Heard::Refusal));

        lay_out(&mut locker, "scrap", 5);
        lay_out(&mut locker, "nuts_and_bolts", 4);
        let one = blocked("Missing: wrench");
        assert_eq!(said(&bench, &locker, 0, 4), one);
        lay_out(&mut locker, "wrench", 1);
        let sheet = bench.sheet(0, &locker, 4).unwrap();
        let needs: Vec<_> = sheet.needs.iter().map(|n| (&*n.what, &*n.is)).collect();
        let expected = [
            ("Scrap", "5 of 5"),
            ("Nuts and bolts", "4 of 3"),
            ("Wrench", "1 of 1"),
            ("Crafting level 4", "yours 4"),
        ];
        assert_eq!(needs, expected);
        assert_eq!(sheet.gives, "Stash: 160 tiles, 30 more");
        assert_eq!(sheet.state, State::Ready);

        assert_eq!(bench.choose(0, &mut locker, 4), None, "it asks first");
        assert!(said(&bench, &locker, 0, 4).1.starts_with("Choose again"));
        bench.at(Some(1));
        bench.at(Some(0));
        assert_eq!(bench.choose(0, &mut locker, 4), None, "and again");
        bench.at(Some(0));
        assert_eq!(bench.choose(0, &mut locker, 4), Some(Heard::Deal));
        assert_eq!(locker.rows(), 16);
        assert_eq!(said(&bench, &locker, 0, 4), (State::Made, "Made".into()));
        assert_eq!(said(&bench, &locker, 1, 4), hard, "that one is next");
        assert_eq!(bench.choose(0, &mut locker, 4), Some(Heard::Refusal));
        assert_eq!(locker.stash.to_use("placeholder:nuts_and_bolts"), 1);
        assert_eq!(bench.choose(99, &mut locker, 4), None);
    }
}
