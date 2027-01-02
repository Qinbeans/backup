//! What fits what, in words: on which guns a part goes, whether the player has one of those, and
//! what there is for a place on a gun.

use backup_sim::stash::{Catalogue, Id, Item, Kind, Packed, Place, Refusal, asked};

use crate::content::pack::calibre_name;
use crate::content::placeholders::{self, looks};
use crate::content::traders::{self, MONEY};
use crate::menus::needs::{Needs, one_of};
use crate::menus::places;
use crate::menus::refill;
use crate::menus::stash::Tone;
use crate::storage::stash::Locker;
use crate::trade::price_of;

/// So many things of one trader are listed for a place, the cheapest ones.
const LISTED: usize = 6;

/// As long as a line under the stash can be on the narrowest screen.
pub(super) const LONGEST: usize = 52;

/// Below everything that something goes on.
pub const NONE_YOURS: &str = "None is yours";

pub type Line = (String, Tone);

/// Where something goes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fits {
    /// The names of what it goes on, by the place that it has there.
    places: Vec<(String, Vec<&'static str>)>,
    /// Those that the player has and that take it.
    yours: Vec<&'static str>,
    takers: Vec<Id>,
    /// Those that would take it if they had another calibre, and the one that they have.
    others: Vec<(&'static str, String)>,
    /// What it takes to have it on one of those that the player has, if it cannot go on any yet.
    needs: Option<Needs>,
    /// Those that would take it with other rounds in it, with the calibre of those.
    refills: Vec<(Id, String)>,
    /// What to do for that.
    refill: Option<String>,
}

/// What a place is called. A plate goes to either side.
fn place(name: &str) -> String {
    match name {
        "front" | "back" => "front or back plate".into(),
        _ => places::called(name),
    }
}

/// What the rails are called together that have these places, if some of them are for nothing else.
fn rails<'a>(places: impl Iterator<Item = &'a str>) -> Option<String> {
    let places: Vec<&str> = places.collect();
    let sides = [
        ("top", "top_2"),
        ("left", "left_2"),
        ("right", "right_2"),
        ("lower", "under_2"),
    ];
    let is_there = |second: &str| {
        let first = second.trim_end_matches("_2");
        places
            .iter()
            .any(|place| *place == second || *place == first)
    };
    let there = sides.iter().filter(|(_, second)| is_there(second));
    let there: Vec<&str> = there.map(|(name, _)| *name).collect();
    match there.as_slice() {
        [] => None,
        [one] => Some(format!("{one} rail")),
        all if all.len() == sides.len() => Some("any rail".into()),
        [most @ .., last] => Some(format!("{} or {last} rail", most.join(", "))),
    }
}

/// Whether a thing has a place for another one, though something may have to come off first.
pub fn has_place(answer: Result<u8, Refusal>) -> bool {
    !matches!(
        answer,
        Err(Refusal::DoesNotFit | Refusal::OtherCalibre | Refusal::Unknown)
    )
}

/// Whether it goes there as it is now. None if there is no place for it at all.
pub fn goes_now(answer: Result<u8, Refusal>) -> Option<bool> {
    has_place(answer).then_some(answer.is_ok())
}

fn is_loose(kind: &str, catalogue: &Catalogue) -> bool {
    catalogue.fired_by(kind).next().is_some()
        && !matches!(
            placeholders::loads(kind),
            Some(placeholders::Loads::Magazine(..))
        )
}

impl Fits {
    /// Nothing for what does not belong on or into anything.
    pub fn of(locker: &Locker, item: &Item) -> Option<Self> {
        let catalogue = &locker.catalogue;
        let mut fits = Self::default();
        let is_loose = is_loose(&item.kind, catalogue);
        if is_loose {
            for gun in catalogue.fired_by(&item.kind) {
                fits.add(String::new(), looks(gun).name);
            }
        } else {
            for (host, mount) in catalogue.hosts(item) {
                let all = catalogue.kind(&catalogue.new_item(host));
                let all = all.map_or(&[][..], |kind| &kind.mounts).iter();
                let takes = all.filter(|mount| mount.takes(&item.kind));
                let place = rails(takes.map(|mount| mount.name.as_str()));
                let place = place.unwrap_or_else(|| self::place(&mount.name));
                fits.add(place, looks(host).name);
            }
        }
        if fits.places.is_empty() {
            return None;
        }
        let (mut is_ready, mut needs) = (false, Vec::new());
        for (id, packed) in locker.stash.things() {
            if locker.unknown.contains(&id) {
                continue;
            }
            let answer = answer(locker, id, item, is_loose);
            let name = looks(&packed.item.kind).name;
            if has_place(answer) {
                fits.yours.push(name);
                fits.takers.push(id);
                match answer {
                    Ok(_) | Err(Refusal::LoadedWithOther) => is_ready = true,
                    Err(_) => needs.extend(Needs::of(locker, id, item, None)),
                }
            } else if let Some(calibre) = refill::with(locker, item, id) {
                let how = refill::how(item, &calibre);
                fits.refills.push((id, calibre));
                fits.refill.get_or_insert(format!("{name}: {how}"));
            } else if answer == Err(Refusal::OtherCalibre) {
                let calibre = locker.stash.calibre(id, catalogue).unwrap_or_default();
                fits.others.push((name, calibre_name(calibre).into()));
            }
        }
        needs.retain(|_| !is_ready);
        fits.needs = needs.into_iter().min_by_key(Needs::effort);
        fits.yours.sort_unstable();
        fits.yours.dedup();
        fits.others.sort_unstable();
        fits.others.dedup();
        Some(fits)
    }

    fn add(&mut self, place: String, host: &'static str) {
        match self.places.iter_mut().find(|(name, _)| *name == place) {
            Some((_, hosts)) if hosts.contains(&host) => {}
            Some((_, hosts)) => hosts.push(host),
            None => self.places.push((place, vec![host])),
        }
    }

    /// Whether something that the player has takes it as it is.
    pub fn goes_on_yours(&self) -> bool {
        !self.yours.is_empty()
    }

    /// The guns that take it with other rounds in it, and the calibre of those.
    pub fn refills(&self) -> &[(Id, String)] {
        &self.refills
    }

    /// The places that it goes to, each with the names of what has them. Rounds have no place.
    pub fn places(&self) -> &[(String, Vec<&'static str>)] {
        &self.places
    }

    /// Those of the player's things.
    pub fn takers(&self) -> &[Id] {
        &self.takers
    }

    /// The names of everything that it goes on, and whether the player has one that takes it.
    pub fn named(&self) -> Vec<(&'static str, bool)> {
        let mut names: Vec<_> = self.places.iter().flat_map(|(_, hosts)| hosts).collect();
        names.sort_unstable();
        names.dedup();
        let named = names.into_iter();
        named
            .map(|name| (*name, self.yours.contains(name)))
            .collect()
    }

    /// Everything that it goes on.
    pub fn hosts(&self) -> String {
        let guns = placeholders::weapons().count();
        let places = self.places.iter().map(|(place, hosts)| {
            let hosts = match hosts.len() {
                all if all == guns => "every gun".into(),
                _ => hosts.join(", "),
            };
            match place.as_str() {
                // Rounds have none.
                "" => hosts,
                place => format!("{hosts} ({place})"),
            }
        });
        places.collect::<Vec<_>>().join("; ")
    }

    /// For the details of a thing.
    pub fn lines(&self) -> Vec<Line> {
        let mut lines = vec![(format!("Fits {}", self.hosts()), Tone::Plain)];
        if self.goes_on_yours() {
            // A long list is not said twice.
            let named = self.named();
            let words = match named.len() > 3 && named.iter().all(|(_, is_yours)| *is_yours) {
                true => "You have all of them".into(),
                false => format!("You have: {}", self.yours.join(", ")),
            };
            lines.push((words, Tone::Better));
            let needs = self.needs.iter().flat_map(Needs::lines);
            lines.extend(needs.map(|words| (words, Tone::Worse)));
        } else if let Some(refill) = &self.refill {
            lines.push((refill.clone(), Tone::Worse));
        } else if let Some((gun, calibre)) = self.others.first() {
            let words = format!("Your {gun} is {calibre} now");
            lines.push((words, Tone::Worse));
        } else {
            lines.push((NONE_YOURS.into(), Tone::Worse));
        }
        lines
    }

    /// In a few letters, for the list of a trader.
    pub fn short(&self) -> String {
        match (self.yours.as_slice(), self.others.is_empty()) {
            _ if self.needs.is_some() => "Needs first".into(),
            ([one], _) if one.len() <= 8 => format!("Fits {one}"),
            ([_], _) => "Fits yours".into(),
            ([], _) if self.refill.is_some() => "Refill it".into(),
            ([], true) => "Fits none".into(),
            ([], false) => "Other cal.".into(),
            (many, _) => format!("Fits {}", many.len()),
        }
    }
}

/// Where on a thing of the player's something goes, or why it does not.
fn answer(locker: &Locker, on: Id, item: &Item, is_loose: bool) -> Result<u8, Refusal> {
    match is_loose {
        true => fires(locker, on, item),
        false => locker.stash.takes(on, item, None, &locker.catalogue),
    }
}

/// Whether something goes on this thing of the player's, though something may have to go on or come
/// off first.
pub fn goes_on(locker: &Locker, item: &Item, on: Id) -> bool {
    let is_loose = is_loose(&item.kind, &locker.catalogue);
    has_place(answer(locker, on, item, is_loose))
}

/// What is in the way of something on a thing that takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    /// The same is on it already.
    Same(Id),
    /// This would make room for it.
    Other(Id),
    /// This cannot be together with it, and has to come off first.
    Rival(Id),
    /// One of so many others or this has to go on first.
    Needs(&'static str, usize),
}

/// What is where a part would go, if there is no other place for it on that thing.
pub fn there(locker: &Locker, item: &Item, on: Id) -> Option<There> {
    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
    let mounts = &catalogue.kind(&stash.get(on)?.item)?.mounts;
    let takes = (0..).zip(mounts).filter(|(_, m)| m.takes(&item.kind));
    let mut found = None;
    for (at, _) in takes {
        let mut fitted = stash.fitted(on);
        let there = fitted.find(|(taken, ..)| *taken == at);
        if let Some((_, id, _)) = there.filter(|(.., other)| other.item.kind == item.kind) {
            return Some(There::Same(id));
        }
        if !stash.needs_first(on, at, item, None, catalogue).is_empty() {
            let needs = Needs::of(locker, on, item, None)?;
            let first = needs.first.first()?;
            found = found.or(Some(There::Needs(first.name, needs.others)));
            continue;
        }
        let rivals = stash.in_the_way(on, at, item, None, catalogue);
        if let Some(rival) = rivals.first() {
            found = found.or(Some(There::Rival(*rival)));
            continue;
        }
        let (_, id, _) = there?;
        if !matches!(found, Some(There::Other(_))) {
            found = Some(There::Other(id));
        }
    }
    found
}

/// Whether a gun fires these rounds as it is now.
fn fires(locker: &Locker, gun: Id, rounds: &Item) -> Result<u8, Refusal> {
    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
    let is_of = |kind: &&str| catalogue.is_of(kind, &rounds.kind);
    if stash.fed_by(gun, catalogue).iter().any(is_of) {
        return Ok(0);
    }
    let item = &stash.get(gun).ok_or(Refusal::Unknown)?.item;
    let mut all = catalogue.fired_by(&rounds.kind);
    let could = all.any(|kind| kind == item.kind);
    Err(if could {
        Refusal::OtherCalibre
    } else {
        Refusal::DoesNotFit
    })
}

/// Why something of this kind does not go on that, in a line. `itself` is that thing.
pub fn refusal(
    locker: &Locker,
    item: &Item,
    itself: Option<Id>,
    on: Id,
    why: Refusal,
) -> Option<String> {
    let host = looks(&locker.stash.get(on)?.item.kind).name;
    let catalogue = &locker.catalogue;
    if matches!(
        why,
        Refusal::NothingToBeOn | Refusal::NotTogether | Refusal::HoldsOther
    ) {
        let first = Needs::of(locker, on, item, itself)?.refusal()?;
        // There may be other guns on the screen that would take it.
        return Some(format!("{host}: {}", first.replacen("First", "first", 1)));
    }
    if let Some(calibre) = refill::with(locker, item, on) {
        return Some(format!("{host}: {}", refill::how(item, &calibre)));
    }
    if why == Refusal::OtherCalibre {
        let suits = |kind: &Kind| {
            let suits: Vec<_> = kind.suits.iter().map(|c| calibre_name(c)).collect();
            suits.join(" or ")
        };
        let suits = catalogue.kind(item).map(suits)?;
        let has = calibre_name(locker.stash.calibre(on, catalogue)?);
        return Some(format!("It is for {suits}, and the {host} is {has}"));
    }
    let fits = Fits::of(locker, item)?;
    let names: Vec<_> = fits.places.iter().flat_map(|(_, hosts)| hosts).collect();
    let mut words = format!("Not for the {host}, but for {}", names.first()?);
    for (i, name) in names.iter().enumerate().skip(1) {
        // With room for how many more there are.
        if words.len() + 2 + name.len() + 4 > LONGEST {
            words += &format!(" +{}", names.len() - i);
            break;
        }
        words += &format!(", {name}");
    }
    Some(words)
}

/// Whether something is a magazine that would go to this place with other rounds in it.
pub fn refills_at(locker: &Locker, gun: Id, at: u8, item: &Item) -> bool {
    let host = locker.stash.get(gun);
    let host = host.and_then(|host| locker.catalogue.kind(&host.item));
    let mount = host.and_then(|host| host.mounts.get(usize::from(at)));
    let is_magazine = mount.is_some_and(|mount| mount.name == placeholders::MAGAZINE);
    is_magazine && refill::with(locker, item, gun).is_some()
}

/// What the player has for a place on a gun: what goes there now, and what is for another calibre.
/// What is there already is not among them.
pub fn owned(locker: &Locker, gun: Id, at: u8) -> (Vec<Id>, Vec<Id>) {
    let (mut fits, mut others) = (Vec::new(), Vec::new());
    for (id, packed) in locker.stash.things() {
        let there = Place::Fitted { to: gun, at };
        if locker.unknown.contains(&id) || packed.place == there {
            continue;
        }
        let (stash, all) = (&locker.stash, &locker.catalogue);
        let answer = stash.takes_at(gun, at, &packed.item, Some(id), all);
        if has_place(answer.map(|()| at)) {
            fits.push(id);
        } else if answer == Err(Refusal::OtherCalibre) || refills_at(locker, gun, at, &packed.item)
        {
            others.push(id);
        }
    }
    (fits, others)
}

/// What there is for a place on a gun: what the player has, and, unless they are in a raid, what
/// the traders have.
pub fn for_place(locker: &Locker, gun: Id, at: u8, in_raid: bool) -> Option<(String, Vec<Line>)> {
    let catalogue = &locker.catalogue;
    let host = &locker.stash.get(gun)?.item;
    let mount = catalogue.kind(host)?.mounts.get(usize::from(at))?;
    let name = places::title(&mount.name);
    let name = format!("{name} of the {}", looks(&host.kind).name);

    let named = |ids: Vec<Id>| {
        let things = ids.into_iter().filter_map(|id| locker.stash.get(id));
        let named = |packed: &Packed| {
            let name = looks(&packed.item.kind).name;
            let on = match packed.place {
                Place::Fitted { to, .. } => locker.stash.get(to),
                _ => None,
            };
            match on.map(|on| looks(&on.item.kind).name) {
                Some(on) => format!("{name} (on the {on})"),
                None => name.into(),
            }
        };
        let mut names: Vec<_> = things.map(named).collect();
        names.sort_unstable();
        names.dedup();
        listed(names)
    };
    let (fits, others) = owned(locker, gun, at);
    let mut lines = vec![if fits.is_empty() {
        ("You have nothing else for it".into(), Tone::Plain)
    } else {
        (format!("You have: {}", named(fits)), Tone::Better)
    }];
    if !locker.stash.has_place(gun, at, catalogue) {
        let kind = catalogue.kind(host)?;
        for first in &mount.terms.needs {
            let words = format!("Needs first: {}", one_of(first, kind));
            lines.push((words, Tone::Worse));
        }
    }
    if !others.is_empty() {
        let words = format!("Other calibre: {}", named(others));
        lines.push((words, Tone::Worse));
    }
    if in_raid {
        return Some((name, lines));
    }
    for trader in traders::all() {
        let fits = trader.sells.iter().filter(|kind| {
            let item = catalogue.new_item(kind);
            let answer = locker.stash.takes_at(gun, at, &item, None, catalogue);
            has_place(answer.map(|()| at))
        });
        let priced = fits.filter_map(|kind| Some((price_of(kind, trader, locker).ok()?, *kind)));
        let mut priced: Vec<_> = priced.collect();
        priced.sort_unstable();
        if priced.is_empty() {
            continue;
        }
        let words = priced
            .into_iter()
            .map(|(price, kind)| format!("{} {price}", looks(kind).name));
        let words = listed(words.collect());
        lines.push((
            format!("{} ({MONEY}): {words}", trader.call_sign),
            Tone::Plain,
        ));
    }
    Some((name, lines))
}

fn listed(mut names: Vec<String>) -> String {
    let more = names.len().saturating_sub(LISTED);
    names.truncate(LISTED);
    let names = names.join(", ");
    match more {
        0 => names,
        more => format!("{names} and {more} more"),
    }
}

/// What a trader asks for something new, with what it comes with.
pub fn price(locker: &Locker, kind: &str, trader: &traders::Trader) -> u32 {
    let with = placeholders::comes_with(kind).unwrap_or_default();
    let value = locker.catalogue.value_new(kind, with.values().copied());
    asked(value, trader.asks)
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::Grid;

    use super::*;

    fn fits(locker: &Locker, kind: &str) -> Option<Fits> {
        let kind = placeholders::kind(kind).unwrap();
        Fits::of(locker, &locker.catalogue.new_item(kind))
    }

    /// Whoever starts has a G9 and nothing else.
    #[test]
    fn it_says_whether_the_players_guns_take_it() {
        let locker = Locker::unsaved().unwrap();
        let of = |kind| fits(&locker, kind).unwrap();
        assert!(of("core:g9_magazine").goes_on_yours());
        assert_eq!(of("core:g9_magazine").short(), "Fits G9");
        let can = of("core:sandbag_can");
        assert!(!can.goes_on_yours());
        assert_eq!(can.short(), "Fits none");
        assert!(can.hosts().contains("Canis"), "{}", can.hosts());
        assert!(!can.hosts().contains("G9"), "{}", can.hosts());
        assert_eq!(can.lines()[1].1, Tone::Worse);
        // Neither guns nor medicine go on anything.
        assert_eq!(fits(&locker, "core:g9"), None);
        assert_eq!(fits(&locker, "core:bandage"), None);
    }

    /// Nobody can find out what a part is for if its details do not say it.
    #[test]
    fn every_part_magazine_and_round_goes_on_something() {
        let locker = Locker::unsaved().unwrap();
        for (kind, tags) in placeholders::tagged().unwrap() {
            let belongs = ["attachment", "magazine", "ammo"];
            if tags.iter().any(|tag| belongs.contains(&tag.as_str())) {
                let item = locker.catalogue.new_item(kind);
                let fits = Fits::of(&locker, &item).unwrap_or_else(|| panic!("{kind}"));
                assert!(fits.short().len() <= 13, "{kind}: {}", fits.short());
            }
        }
    }

    /// What is said to fit does, and nothing else does.
    #[test]
    fn what_a_trader_has_for_a_place_can_be_put_there() {
        let mut locker = Locker::unsaved().unwrap();
        let (gun, _) = locker
            .stash
            .things()
            .find(|(_, p)| p.item.kind.ends_with(":g9"))
            .unwrap();
        let all = locker.catalogue.clone();
        let mounts = all
            .kind(&locker.stash.get(gun).unwrap().item)
            .unwrap()
            .mounts
            .clone();
        let mut listed = 0;
        for (at, mount) in (0u8..).zip(&mounts) {
            let (name, lines) = for_place(&locker, gun, at, false).unwrap();
            assert!(name.ends_with("of the G9"), "{name}");
            let words: String = lines.iter().map(|(words, _)| words.as_str()).collect();
            for kind in traders::all().iter().flat_map(|trader| &trader.sells) {
                let item = all.new_item(kind);
                let mut with = locker.stash.clone();
                let id = with.add_anywhere(&item, Grid::Stash, &all);
                let Ok(id) = id else { continue };
                let place = Place::Fitted { to: gun, at };
                let went = with.fit_at(id, place, &all);
                let says = locker.stash.takes_at(gun, at, &item, None, &all);
                // Some only once something else is there, which it says as well.
                let later = [Refusal::NothingToBeOn, Refusal::NotTogether].map(Err);
                assert_eq!(
                    went.is_ok() || later.contains(&went),
                    has_place(says.map(|()| at)),
                    "{kind} {}: {went:?}",
                    mount.name
                );
                listed += usize::from(words.contains(looks(kind).name));
            }
            let (_, in_raid) = for_place(&locker, gun, at, true).unwrap();
            assert!(in_raid.len() <= 2, "no trader is there");
        }
        assert!(listed > 5, "{listed}");
        // What one gets is there at once.
        let before = owned(&locker, gun, 0).0.len();
        let magazine = all.new_item(placeholders::usual_magazine("placeholder:g9").unwrap());
        locker
            .stash
            .add_anywhere(&magazine, Grid::Stash, &all)
            .unwrap();
        assert_eq!(owned(&locker, gun, 0).0.len(), before + 1);
    }

    /// A scope goes on a mount, and a gun without one still takes it once that is there.
    #[test]
    fn a_part_says_what_has_to_go_on_first() {
        let mut locker = Locker::unsaved().unwrap();
        let all = locker.catalogue.clone();
        let mk4 = all.new_item(placeholders::kind("core:mk4").unwrap());
        let mk4 = locker.stash.add_anywhere(&mk4, Grid::Stash, &all).unwrap();
        let mounts = &all
            .kind(&locker.stash.get(mk4).unwrap().item)
            .unwrap()
            .mounts;
        let place = |name: &str| mounts.iter().position(|mount| mount.name == name);
        let at = place("scope").unwrap() as u8;
        let says = |locker: &Locker| {
            let lines = fits(locker, "core:maelstrom_hit_eagle").unwrap().lines();
            let place = for_place(locker, mk4, at, true).unwrap().1;
            let is_said = |lines: &[Line]| {
                let mut lines = lines.iter();
                lines.any(|(words, _)| words.starts_with("Needs first: "))
            };
            (is_said(&lines), is_said(&place))
        };
        assert!(
            fits(&locker, "core:maelstrom_hit_eagle")
                .unwrap()
                .goes_on_yours()
        );
        assert_eq!(says(&locker), (true, true));
        let mount = all.new_item(placeholders::kind("core:scalawag_leap").unwrap());
        let mount = locker
            .stash
            .add_anywhere(&mount, Grid::Stash, &all)
            .unwrap();
        locker.stash.fit(mount, mk4, &all).unwrap();
        assert_eq!(says(&locker), (false, false));
    }

    #[test]
    fn a_refusal_says_what_it_is_for() {
        let mut locker = Locker::with_a_pistol().unwrap();
        let all = locker.catalogue.clone();
        let gun = locker.stash.things().next().unwrap().0;
        let can = all.new_item(placeholders::kind("core:sandbag_can").unwrap());
        let why = refusal(&locker, &can, None, gun, Refusal::DoesNotFit).unwrap();
        assert!(why.starts_with("Not for the G9, but for "), "{why}");
        for (kind, _) in placeholders::tagged().unwrap() {
            let item = all.new_item(kind);
            let why = refusal(&locker, &item, None, gun, Refusal::DoesNotFit).unwrap_or_default();
            assert!(why.len() <= LONGEST, "{why}");
        }
        let mk4 = all.new_item(placeholders::kind("core:mk4").unwrap());
        let mk4 = locker.stash.add_anywhere(&mk4, Grid::Stash, &all).unwrap();
        let round = all
            .new_item(placeholders::kind("core:300_blk").unwrap_or("placeholder:300_blk_subsonic"));
        let fits = Fits::of(&locker, &round).unwrap();
        assert!(!fits.goes_on_yours(), "{fits:?}");
        assert!(all.kind(&locker.stash.get(mk4).unwrap().item).is_some());
    }
}
