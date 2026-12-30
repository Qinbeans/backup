//! What a part needs first on a gun, what is in its way, and what comes off with it: for the pages of
//! the stash and of the traders, which only have to ask.

use backup_sim::stash::{Id, Item, Kind, Place};

use super::fits::LONGEST;
use super::places;
use crate::content::placeholders::looks;
use crate::storage::stash::Locker;

/// A part that has to go on first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct First {
    pub kind: String,
    pub name: &'static str,
    /// Whether the player has one that is on nothing, and does not have to buy it.
    pub is_there: bool,
}

/// What it takes to have a part on a gun of the player's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// What has to go on before it, in the order in which to buy and fit it.
    pub first: Vec<First>,
    /// What would do instead of the last of those, for each thing that it needs itself.
    any: Vec<String>,
    /// How many others would do instead of the first one.
    pub others: usize,
    /// What has to come off before, since it cannot be together with it, or is for another calibre.
    pub off: Vec<&'static str>,
}

/// The parts of a list, one of which is needed, as short as it can be said.
pub fn one_of(kinds: &[String], gun: &Kind) -> String {
    let mut mounts = gun.mounts.iter();
    let whole = mounts.find(|mount| kinds.len() > 1 && mount.takes == kinds);
    if let Some(mount) = whole {
        return format!("any {}", places::called(&mount.name));
    }
    // Something to aim with is at two places.
    let scopes = gun.mounts.iter().find(|mount| mount.name == "scope");
    let scopes = scopes.map_or(&[][..], |mount| &mount.takes);
    if !scopes.is_empty()
        && kinds.len() > scopes.len()
        && scopes.iter().all(|kind| kinds.contains(kind))
    {
        return "any sight or scope".into();
    }
    let names: Vec<_> = kinds.iter().map(|kind| looks(kind).name).collect();
    match names.as_slice() {
        [] => "what nobody has".into(),
        [one] => (*one).into(),
        [one, other] => format!("{one} or {other}"),
        // All of them, as long as that is short.
        [one, two, three] if one.len() + two.len() + three.len() < 32 => {
            format!("{one}, {two} or {three}")
        }
        [one, more @ ..] => format!("{one} or {} others", more.len()),
    }
}

/// What has to go on before this place of a gun is there. None if it is there already.
pub fn waits_for(locker: &Locker, gun: Id, at: u8) -> Option<String> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    if stash.has_place(gun, at, all) {
        return None;
    }
    let kind = all.kind(&stash.get(gun)?.item)?;
    let needs = &kind.mounts.get(usize::from(at))?.terms.needs;
    let is_on = |first: &[String]| {
        stash
            .fitted(gun)
            .any(|(.., on)| first.contains(&on.item.kind))
    };
    let missing = needs.iter().filter(|first| !is_on(first));
    let missing: Vec<_> = missing.map(|first| one_of(first, kind)).collect();
    Some(missing.join(" and "))
}

/// As many of these names as there is room for after the first words.
fn listed(words: &str, names: &[&str]) -> String {
    let mut line = words.to_owned();
    for (i, name) in names.iter().enumerate() {
        let left = names.len() - i;
        if i > 0 && line.len() + 2 + name.len() + 4 > LONGEST {
            return format!("{line} +{left}");
        }
        line += if i > 0 { ", " } else { " " };
        line += name;
    }
    line
}

impl Needs {
    /// For something of this kind on that gun. `itself` is that thing, if the player has it. None if
    /// it does not go there at all, or never can.
    pub fn of(locker: &Locker, gun: Id, item: &Item, itself: Option<Id>) -> Option<Self> {
        let (stash, catalogue) = (&locker.stash, &locker.catalogue);
        let kind = catalogue.kind(&stash.get(gun)?.item)?;
        let mut mounts = (0..).zip(&kind.mounts);
        let (at, _) = mounts.find(|(_, mount)| mount.takes(&item.kind))?;
        let steps = stash.steps(gun, at, &item.kind, catalogue)?;
        let first = steps.first.into_iter().map(|(_, kind)| {
            let mut things = stash.things();
            let is_there = things.any(|(id, packed)| {
                let is_on = matches!(packed.place, Place::Fitted { .. });
                packed.item.kind == kind && !is_on && !locker.unknown.contains(&id)
            });
            let name = looks(&kind).name;
            First {
                kind,
                name,
                is_there,
            }
        });
        let first: Vec<_> = first.collect();
        let any = stash.needs_first(gun, at, item, itself, catalogue);
        // A place that comes with several parts, of which it says itself that only some will do.
        let is_narrower =
            |a: &[String], b: &[String]| a.len() < b.len() && a.iter().all(|kind| b.contains(kind));
        let widest = |kinds: &&&[String]| !any.iter().any(|other| is_narrower(other, kinds));
        let any: Vec<_> = any.iter().filter(widest).copied().collect();
        // Those for another calibre would do as well, but not with the barrel that is on it.
        let calibre = stash.calibre(gun, catalogue);
        let suits = |other: &&String| {
            let suits = catalogue.kind(&catalogue.new_item(other)).map(|k| &k.suits);
            suits.is_none_or(|all| all.is_empty() || all.iter().any(|one| Some(&**one) == calibre))
        };
        let now = |kinds: &[String]| -> Vec<String> {
            let now: Vec<_> = kinds.iter().filter(suits).cloned().collect();
            if now.is_empty() { kinds.into() } else { now }
        };
        let any: Vec<_> = any.into_iter().map(now).collect();
        let is_first = |kinds: &&Vec<String>| {
            (first.first()).is_some_and(|first: &First| kinds.contains(&first.kind))
        };
        let others = any.iter().find(is_first).map_or(0, |all| all.len() - 1);
        let mut off: Vec<_> = steps.off.iter().map(|(_, kind)| looks(kind).name).collect();
        let now = stash.in_the_way(gun, at, item, itself, catalogue);
        let now = now.into_iter().filter_map(|id| stash.get(id));
        off.extend(now.map(|packed| looks(&packed.item.kind).name));
        off.sort_unstable();
        off.dedup();
        Some(Self {
            first,
            others,
            any: any.iter().map(|kinds| one_of(kinds, kind)).collect(),
            off,
        })
    }

    /// How much there is to do.
    pub fn effort(&self) -> usize {
        self.first.len() + self.off.len()
    }

    /// For the details of a part.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if !self.off.is_empty() {
            lines.push(listed("Take off first:", &self.off));
        }
        if let [first] = self.any.as_slice() {
            lines.push(format!("Needs first: {first}"));
        }
        // One after the other, if that is more than one step.
        let names: Vec<_> = self.first.iter().map(|first| first.name).collect();
        if names.len() > 1 {
            lines.push(listed("In this order:", &names));
        } else if lines.len() == usize::from(!self.off.is_empty()) && !names.is_empty() {
            lines.push(listed("Needs first:", &names));
        }
        lines
    }

    /// All that has to be done before it goes on, in the order in which that works.
    pub fn refusal(&self) -> Option<String> {
        let on = match (self.first.as_slice(), self.any.as_slice()) {
            // Whatever would do instead is said as well.
            ([] | [_], [any]) => any.clone(),
            ([], any) => any.join(" and "),
            (first, _) => {
                let names: Vec<_> = first.iter().map(|first| first.name).collect();
                names.join(", then ")
            }
        };
        match (self.off.join(" and "), on) {
            (off, on) if off.is_empty() && on.is_empty() => None,
            (off, on) if on.is_empty() => Some(format!("First take off {off}")),
            (off, on) if off.is_empty() => Some(format!("First put on {on}")),
            (off, on) => Some(format!("First take off {off}, then put on {on}")),
        }
    }
}

/// What is said of things that come off with another one.
pub fn comes_off(locker: &Locker, off: &[Id]) -> Option<String> {
    let things = off.iter().filter_map(|id| locker.stash.get(*id));
    let names: Vec<_> = things.map(|on| looks(&on.item.kind).name).collect();
    (!names.is_empty()).then(|| listed("Comes off with it:", &names))
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::Grid;

    use super::*;
    use crate::content::placeholders;

    /// A new gun in the stash, and what it takes to have a part on it.
    fn says(gun: &str, part: &str) -> (Vec<String>, Option<String>) {
        let mut locker = Locker::unsaved().unwrap();
        let all = locker.catalogue.clone();
        let item = |kind: &str| all.new_item(placeholders::kind(kind).unwrap());
        let gun = locker.stash.add_anywhere(&item(gun), Grid::Stash, &all);
        let gun = gun.unwrap();
        placeholders::fit_usual(&mut locker.stash, gun, &all).unwrap();
        let needs = Needs::of(&locker, gun, &item(part), None).unwrap();
        (needs.lines(), needs.refusal())
    }

    #[test]
    fn it_says_what_is_missing_and_what_is_in_the_way() {
        for (gun, part, lines, refusal) in [
            ("core:mk4", "core:red_dot", vec![], None),
            (
                "core:hyna",
                "core:dtt_hyna",
                vec!["Needs first: Second cut bolt"],
                Some("First put on Second cut bolt"),
            ),
            // The one for the other calibre would not help.
            (
                "core:hyna",
                "core:sandbag_can",
                vec!["Needs first: Jaymack brake"],
                Some("First put on Jaymack brake"),
            ),
            (
                "core:smg9",
                "core:cheeky_stock",
                vec!["Take off first: SMG9 stock", "Needs first: Rear rail"],
                Some("First take off SMG9 stock, then put on Rear rail"),
            ),
            (
                "core:smg9",
                "core:rear_rail",
                vec!["Take off first: SMG9 stock"],
                Some("First take off SMG9 stock"),
            ),
        ] {
            let (now, why) = says(gun, part);
            assert_eq!(now, lines, "{part} on {gun}");
            assert_eq!(why.as_deref(), refusal, "{part} on {gun}");
        }
        // Something to aim with first, whichever.
        let mut locker = Locker::unsaved().unwrap();
        let all = locker.catalogue.clone();
        let item = |kind: &str| all.new_item(placeholders::kind(kind).unwrap());
        let gun = locker
            .stash
            .add_anywhere(&item("core:mk4"), Grid::Stash, &all);
        let bare = Needs::of(&locker, gun.unwrap(), &item("core:side_eye"), None).unwrap();
        assert_eq!(bare.refusal().unwrap(), "First put on any sight or scope");
        // A scope on a Saba: first a rail, and then a mount on that.
        let (lines, _) = says("core:saba", "core:maelstrom_rasor");
        assert!(
            lines.iter().any(|line| line.starts_with("In this order: ")),
            "{lines:?}"
        );
        assert!(lines.iter().all(|line| line.len() <= LONGEST));
    }
}
