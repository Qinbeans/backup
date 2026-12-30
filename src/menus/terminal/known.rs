//! What is known about the chosen thing of a list, worked out only when another one is chosen,
//! and the few lines of that for which there is room beside the list.

use backup_sim::stash::Id;

use super::layout::ABOUT;
use crate::content::placeholders::{self, looks};
use crate::content::traders::MONEY;
use crate::logging::events;
use crate::menus::fits::{self, There};
use crate::menus::letters::{cut, end, width};
use crate::menus::shop::{Counter, Offer};
use crate::menus::stash::{Details, Tone};
use crate::storage::stash::Locker;

/// So many lines have room above the buttons, and fewer above two of them.
const LINES: usize = 7;
const ABOVE_TWO: usize = 6;
/// Between what a number is of and the number.
const GAP: f32 = 4.0;
const ROOM: f32 = ABOUT.1 - ABOUT.0;

/// One line beside the list.
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    Number(&'static str, String, Tone),
    Words(String, Tone),
}

pub struct Known {
    pub offer: Offer,
    /// Which gun things are looked for, if any.
    pub gun: Option<Id>,
    /// Nothing if it could not be read.
    pub details: Option<Details>,
    pub facts: Vec<Fact>,
}

impl Known {
    pub fn new(offer: &Offer, counter: &Counter, locker: &Locker) -> Self {
        let details = offer.details(locker).unwrap_or_else(|error| {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, error);
            None
        });
        let gun = counter.gun().map(|(id, _)| id);
        Self {
            facts: facts(offer, details.as_ref(), gun, locker),
            offer: offer.clone(),
            gun,
            details,
        }
    }

    /// Whether this is still what there is to know.
    pub fn is_of(&self, offer: &Offer, counter: &Counter) -> bool {
        self.offer == *offer && self.gun == counter.gun().map(|(id, _)| id)
    }
}

/// The thing of the player's that a part is looked at for: the chosen gun, or else one that is
/// worn, or any.
pub fn taker(offer: &Offer, gun: Option<Id>, locker: &Locker) -> Option<Id> {
    let is_worn = |id: &&Id| {
        let packed = locker.stash.get(**id);
        packed.is_some_and(|p| matches!(p.place, backup_sim::stash::Place::Worn(_)))
    };
    let takers = &offer.takers;
    let chosen = gun.filter(|gun| takers.contains(gun));
    chosen.or_else(|| takers.iter().find(is_worn).or(takers.first()).copied())
}

/// What is chosen by comes first and what always matters last, and in between as many numbers as
/// there is room for.
fn facts(offer: &Offer, details: Option<&Details>, gun: Option<Id>, locker: &Locker) -> Vec<Fact> {
    let plain = |words: String| Fact::Words(words, Tone::Plain);
    let mut first = Vec::new();
    if !offer.holds.is_empty() {
        first.push(plain(offer.holds.clone()));
    }
    let notes = offer.notes.iter();
    first.extend(notes.map(|(what, value)| Fact::Number(what, value.clone(), Tone::Plain)));
    let size = placeholders::size(&offer.kind);
    let mut last = vec![plain(format!("{} x {} tiles", size.wide, size.high))];
    if let Some(fits) = &offer.fits {
        let tone = match offer.is_useless() {
            true => Tone::Worse,
            false => Tone::Better,
        };
        let refill = offer.refills.iter().find(|(id, _)| Some(*id) == gun);
        let refill = refill.or(offer.refills.first());
        if let Some((_, calibre)) = refill.filter(|_| offer.is_useless()) {
            last.push(Fact::Words("Refill with".into(), tone));
            last.push(Fact::Words(calibre.clone(), tone));
        } else {
            let words = match width(fits) <= ROOM {
                true => fits.clone(),
                false => "Fits yours".into(),
            };
            last.push(Fact::Words(words, tone));
        }
    }
    if offer.id.is_none() {
        // What is loaded or fired says nothing by what is in the gun now.
        let is_part = placeholders::loads(&offer.kind).is_none();
        let on = taker(offer, gun, locker).filter(|_| is_part);
        let item = locker.catalogue.new_item(&offer.kind);
        let there = on.and_then(|on| fits::there(locker, &item, on));
        last.extend(
            there
                .into_iter()
                .flat_map(|there| in_the_way(there, locker)),
        );
        if offer.owned > 0 {
            last.push(plain(format!("You have {}", offer.owned)));
        }
    } else if offer.many > 1 {
        last.push(plain(format!("{} {MONEY} each", offer.price)));
    }
    // The price that one asks for is where the first of two would be.
    let is_asked = offer.notes.iter().any(|(what, _)| *what == "You get");
    let lines = if offer.many > 1 || is_asked {
        ABOVE_TWO
    } else {
        LINES
    };
    let room = lines.saturating_sub(first.len() + last.len());
    let numbers = details.map_or(&[][..], |details| &details.numbers);
    let numbers = numbers.iter().filter_map(|number| {
        let short = match number.what {
            // It says so already.
            "Rounds" => return None,
            "Damage" => "Hits",
            "Penetration" => "Pierces",
            "Base speed" => "Speed",
            "Drop 100 m" => "Drop",
            what => what,
        };
        let value = match number.what {
            "Zooms" => number.value.replace("x to ", "-").replace(", always", ""),
            _ => number.value.clone(),
        };
        let has_room = |what: &&str| width(what) + GAP + width(&value) <= ROOM;
        let what = [number.what, short].into_iter().find(has_room)?;
        Some(Fact::Number(what, value, number.tone))
    });
    first.extend(numbers.take(room));
    first.extend(last);
    first
}

fn in_the_way(there: There, locker: &Locker) -> Vec<Fact> {
    let warns = |words: String| Fact::Words(words, Tone::Worse);
    match there {
        There::Same(_) => vec![warns("It is on it".into())],
        There::Other(id) => {
            let other = locker.stash.get(id);
            let name = other.map_or("", |other| looks(&other.item.kind).name);
            let now = "Now: ";
            let name = end(name, ROOM - width(now) - 1.0);
            vec![warns(format!("{now}{name}"))]
        }
        There::Rival(id) => {
            let other = locker.stash.get(id);
            let name = other.map_or("", |other| looks(&other.item.kind).name);
            let not = "Not with: ";
            let name = end(name, ROOM - width(not) - 1.0);
            vec![warns(format!("{not}{name}"))]
        }
        There::Needs(name, others) => {
            let more = match others {
                0 => String::new(),
                others => format!(" +{others}"),
            };
            // The first word tells mounts and rails apart.
            let name = name.split(' ').next().unwrap_or(name);
            let name = cut(name, ROOM - width(&more) - 1.0);
            vec![
                warns("Needs first:".into()),
                Fact::Words(format!("{name}{more}"), Tone::Worse),
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Stash};

    use super::*;
    use crate::content::traders;
    use crate::menus::screens::Screen;

    fn wide(fact: &Fact) -> f32 {
        match fact {
            Fact::Number(what, value, _) => width(what) + GAP + width(value),
            Fact::Words(words, _) => width(words),
        }
    }

    #[test]
    fn everything_says_the_most_that_there_is_room_for() {
        let locker = Locker::with_everything().unwrap();
        for index in 0..traders::all().len() {
            for screen in [Screen::Buy(index), Screen::Sell(index)] {
                let mut counter = Counter::default();
                counter.look(screen, &locker);
                for offer in counter.offers() {
                    let known = Known::new(offer, &counter, &locker);
                    assert!(known.is_of(offer, &counter));
                    let most = if offer.many > 1 { ABOVE_TWO } else { LINES };
                    let facts = &known.facts;
                    assert!((2..=most).contains(&facts.len()), "{facts:?}");
                    for fact in facts {
                        assert!(wide(fact) <= ROOM, "{} {fact:?}", offer.kind);
                    }
                    let says = |words: &str| {
                        let mut facts = facts.iter();
                        facts.any(|fact| matches!(fact, Fact::Words(w, _) if w.contains(words)))
                    };
                    assert!(says("tiles"));
                    if known.details.as_ref().is_some_and(|d| {
                        d.shape.is_none() && d.numbers.iter().any(|n| n.what == "Zooms")
                    }) {
                        let is_said = |fact: &Fact| matches!(fact, Fact::Number("Zooms", ..));
                        assert!(facts.iter().any(is_said), "{} {facts:?}", offer.kind);
                    }
                    assert_eq!(says(" each"), offer.many > 1);
                }
            }
        }
    }

    #[test]
    fn a_magazine_with_other_rounds_says_what_it_has_to_be_refilled_with() {
        let mut locker = Locker::unsaved().unwrap();
        let all = locker.catalogue.clone();
        locker.stash = Stash::new(placeholders::STASH_SIZE);
        let gun = all.new_item("placeholder:xrc");
        let gun = locker.stash.add_anywhere(&gun, Grid::Stash, &all).unwrap();
        placeholders::fit_usual(&mut locker.stash, gun, &all).unwrap();
        let mut seen = 0;
        for index in 0..traders::all().len() {
            let mut counter = Counter::default();
            counter.look(Screen::Buy(index), &locker);
            for offer in counter.offers().iter().filter(|o| !o.refills.is_empty()) {
                let facts = Known::new(offer, &counter, &locker).facts;
                let words = ["Refill with", "8.6 BLK"];
                let words = words.map(|words| Fact::Words(words.into(), Tone::Worse));
                assert!(facts.windows(2).any(|two| two == words), "{facts:?}");
                assert!(facts.iter().all(|fact| wide(fact) <= ROOM), "{facts:?}");
                assert!(facts.len() <= LINES, "{facts:?}");
                seen += 1;
            }
        }
        // Those of the Mk7 with 6.8, and that of the XRC with 7.62 NATO.
        assert_eq!(seen, 5);
    }
}
