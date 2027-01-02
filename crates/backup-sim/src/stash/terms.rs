//! What has to be on a gun before something else goes there, and what cannot be on it together.
//! There is one rule for all of it: a scope needs a mount, a muzzle a barrel, a trigger a bolt.

use std::collections::BTreeSet;

use super::{Catalogue, Id, Item, Mount, Place, Refusal, Stash};

/// What something asks of the rest that is on the same thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terms {
    /// Of each of these lists at least one kind has to be there.
    pub needs: Vec<Vec<String>>,
    /// The names of the places that count for that. Without any, they all do.
    pub at: Vec<String>,
    /// None of these can be there.
    pub not_with: Vec<String>,
}

/// Something that is on a thing, or would be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct On<'a> {
    /// None for what is only asked about.
    pub(super) id: Option<Id>,
    pub(super) at: u8,
    pub(super) kind: &'a str,
}

/// Some kinds of which one is missing, and the names of the places where it would do. Without any, all
/// would.
pub(super) type Lack<'a> = (&'a [String], &'a [String]);

/// All that is on one thing, and the places that it has.
#[derive(Clone)]
pub(super) struct Whole<'a> {
    pub(super) mounts: &'a [Mount],
    pub(super) on: Vec<On<'a>>,
}

impl<'a> Whole<'a> {
    fn terms(&self, one: On<'_>) -> impl Iterator<Item = &'a Terms> + use<'a> {
        let mount = self.mounts.get(usize::from(one.at));
        let own = mount.and_then(|mount| mount.parts.get(one.kind));
        mount.map(|mount| &mount.terms).into_iter().chain(own)
    }

    fn others(&self, at: u8) -> impl Iterator<Item = &On<'a>> {
        self.on.iter().filter(move |other| other.at != at)
    }

    /// Whether one of these kinds is at another place than this.
    fn has(&self, kinds: &[String], beside: u8, places: &[String]) -> bool {
        let mut others = self
            .others(beside)
            .filter(|other| self.is_at(other, places));
        others.any(|other| kinds.iter().any(|kind| kind == other.kind))
    }

    /// Whether something is at one of the places with these names, or if there are none.
    fn is_at(&self, one: &On<'_>, places: &[String]) -> bool {
        let mount = self.mounts.get(usize::from(one.at));
        places.is_empty() || mount.is_some_and(|mount| places.contains(&mount.name))
    }

    /// Whether all is there that something asks for which is at none of the places.
    pub(super) fn meets(&self, terms: &Terms) -> bool {
        let is_there = |kinds: &Vec<String>| {
            let mut on = self.on.iter().filter(|on| self.is_at(on, &terms.at));
            on.any(|on| kinds.iter().any(|kind| kind == on.kind))
        };
        terms.needs.iter().all(is_there)
    }

    /// The lists of which nothing is there, each with the places that count for it.
    pub(super) fn lacks(&self, one: On<'_>) -> impl Iterator<Item = Lack<'a>> {
        let needs = self
            .terms(one)
            .flat_map(|terms| terms.needs.iter().map(move |kinds| (kinds, &terms.at)));
        needs
            .filter(move |(kinds, places)| !self.has(kinds, one.at, places))
            .map(|(kinds, places)| (kinds.as_slice(), places.as_slice()))
    }

    /// What cannot be together with this one, whichever of the two says so.
    pub(super) fn rivals(&self, one: On<'_>) -> impl Iterator<Item = &On<'a>> {
        let rules_out = |a: On<'_>, b: On<'_>| {
            let mut terms = self.terms(a);
            terms.any(|terms| terms.not_with.iter().any(|kind| kind == b.kind))
        };
        let others = self.others(one.at);
        others.filter(move |other| rules_out(one, **other) || rules_out(**other, one))
    }

    /// Take off whatever lacks something, and then what lacked that, and return all of it.
    pub(super) fn drop_lost(&mut self) -> Vec<On<'a>> {
        let mut lost = Vec::new();
        while let Some(i) = (self.on.iter()).position(|&one| self.lacks(one).next().is_some()) {
            lost.push(self.on.remove(i));
        }
        lost
    }
}

impl Stash {
    pub(super) fn whole<'a>(&'a self, to: Id, catalogue: &'a Catalogue) -> Whole<'a> {
        let kind = self.get(to).and_then(|host| catalogue.kind(&host.item));
        let on = self.fitted(to).map(|(at, id, packed)| On {
            id: Some(id),
            at,
            kind: &packed.item.kind,
        });
        Whole {
            mounts: kind.map_or(&[], |kind| &kind.mounts),
            on: on.collect(),
        }
    }

    /// A thing with this at one of its places instead of what is there.
    fn whole_with<'a>(
        &'a self,
        to: Id,
        at: u8,
        item: &'a Item,
        itself: Option<Id>,
        catalogue: &'a Catalogue,
    ) -> (Whole<'a>, On<'a>) {
        let mut whole = self.whole(to, catalogue);
        whole
            .on
            .retain(|on| on.at != at && (itself.is_none() || on.id != itself));
        let new = On {
            id: itself,
            at,
            kind: &item.kind,
        };
        whole.on.push(new);
        (whole, new)
    }

    /// Whether the place with this number is there: what it is on may be missing, or not have it.
    pub fn has_place(&self, on: Id, at: u8, catalogue: &Catalogue) -> bool {
        // Nothing is of no kind, so only what the place itself asks counts.
        let nothing = On {
            id: None,
            at,
            kind: "",
        };
        let whole = self.whole(on, catalogue);
        usize::from(at) < whole.mounts.len() && whole.lacks(nothing).next().is_none()
    }

    /// What has to go on first for this to be at a place, with what is there now making room: one
    /// kind of each of these lists.
    pub fn needs_first<'a>(
        &'a self,
        to: Id,
        at: u8,
        item: &'a Item,
        itself: Option<Id>,
        catalogue: &'a Catalogue,
    ) -> Vec<&'a [String]> {
        let (mut whole, new) = self.whole_with(to, at, item, itself, catalogue);
        whole.drop_lost();
        whole.lacks(new).map(|(kinds, _)| kinds).collect()
    }

    /// What has to come off first, since it cannot be together with this, or is for another
    /// calibre than the gun would have.
    pub fn in_the_way(
        &self,
        to: Id,
        at: u8,
        item: &Item,
        itself: Option<Id>,
        catalogue: &Catalogue,
    ) -> Vec<Id> {
        let (mut whole, new) = self.whole_with(to, at, item, itself, catalogue);
        whole.drop_lost();
        let stays: BTreeSet<Id> = whole.on.iter().filter_map(|on| on.id).collect();
        let others = self.others_not_suited(
            to,
            item,
            |id| Some(id) != itself && stays.contains(&id),
            catalogue,
        );
        let rivals = whole.rivals(new).filter_map(|on| on.id);
        let all: BTreeSet<Id> = rivals.chain(others).collect();
        all.into_iter().collect()
    }

    /// What comes off if this goes to a place on a thing, or why it cannot go there. What is
    /// there now is not among it.
    pub(super) fn comes_off_for(
        &self,
        to: Id,
        at: u8,
        item: &Item,
        itself: Option<Id>,
        catalogue: &Catalogue,
    ) -> Result<Vec<Id>, Refusal> {
        let (mut whole, new) = self.whole_with(to, at, item, itself, catalogue);
        let mount = whole.mounts.get(usize::from(at));
        if !mount.is_some_and(|mount| mount.takes(&item.kind)) {
            return Err(Refusal::DoesNotFit);
        }
        let lost = whole.drop_lost();
        if lost.contains(&new) {
            return Err(Refusal::NothingToBeOn);
        }
        if whole.rivals(new).next().is_some() {
            return Err(Refusal::NotTogether);
        }
        Ok(lost.into_iter().filter_map(|on| on.id).collect())
    }

    /// Everything that comes off with something when it goes there: what needs it, and what needs
    /// that. Or why it cannot go there.
    pub fn comes_off(
        &self,
        id: Id,
        place: Place,
        catalogue: &Catalogue,
    ) -> Result<Vec<Id>, Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let mut off = Vec::new();
        if let Place::Fitted { to, .. } = packed.place
            && !matches!(place, Place::Fitted { to: there, .. } if there == to)
        {
            off = self.comes_off_with(id, catalogue);
        }
        if let Place::Fitted { to, at } = place {
            off.extend(self.comes_off_for(to, at, &packed.item, Some(id), catalogue)?);
        }
        Ok(off)
    }

    /// The same for when it is only taken off.
    pub fn comes_off_with(&self, id: Id, catalogue: &Catalogue) -> Vec<Id> {
        let Some(Place::Fitted { to, .. }) = self.get(id).map(|packed| packed.place) else {
            return Vec::new();
        };
        let mut whole = self.whole(to, catalogue);
        whole.on.retain(|on| on.id != Some(id));
        let lost = whole.drop_lost();
        lost.into_iter().filter_map(|on| on.id).collect()
    }

    /// Whether everything on a thing has what it needs, and nothing on it rules out another. If
    /// not, which one is wrong there, and why.
    pub fn is_sound(&self, to: Id, catalogue: &Catalogue) -> Result<(), (Id, Refusal)> {
        let whole = self.whole(to, catalogue);
        for &one in &whole.on {
            let Some(id) = one.id else { continue };
            let mount = whole.mounts.get(usize::from(one.at));
            if !mount.is_some_and(|mount| mount.takes(one.kind)) {
                return Err((id, Refusal::DoesNotFit));
            }
            if whole.lacks(one).next().is_some() {
                return Err((id, Refusal::NothingToBeOn));
            }
            if whole.rivals(one).next().is_some() {
                return Err((id, Refusal::NotTogether));
            }
        }
        match self.not_suited(to, catalogue) {
            Some(id) => Err((id, Refusal::OtherCalibre)),
            None => Ok(()),
        }
    }

    /// Put several new things on another, in an order in which each has what it needs. If one
    /// cannot go on, that one is returned with the reason, and the rest may be there.
    pub fn fit_all(
        &mut self,
        to: Id,
        parts: Vec<(u8, Item)>,
        catalogue: &Catalogue,
    ) -> Result<(), (Item, Refusal)> {
        let mut left = parts;
        while !left.is_empty() {
            let mut why = None;
            let before = left.len();
            for (at, item) in std::mem::take(&mut left) {
                let place = Place::Fitted { to, at };
                if let Err(refusal) = self.add(item.clone(), place, catalogue) {
                    why.get_or_insert((item.clone(), refusal));
                    left.push((at, item));
                }
            }
            match why {
                Some(why) if left.len() == before => return Err(why),
                _ => {}
            }
        }
        Ok(())
    }
}
