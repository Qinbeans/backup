//! What goes on what: for a kind of thing all others that have a place for it, and for a thing
//! that somebody has whether it would go on now.

use super::{Catalogue, Id, Item, Kind, Mount, Place, Refusal, Rounds, Stash};

impl Catalogue {
    /// Every kind that has a place for this one, with that place. What is only for some calibres
    /// goes on weapons that can have one of those.
    pub fn hosts<'a>(&'a self, item: &'a Item) -> impl Iterator<Item = (&'a str, &'a Mount)> {
        let suits = self.kind(item).map_or(&[][..], |kind| &kind.suits);
        let hosts = self.0.iter().filter(move |(_, host)| {
            suits.is_empty() || suits.iter().any(|calibre| self.can_have(host, calibre))
        });
        hosts.flat_map(move |(id, host)| {
            let mut mounts = host.mounts.iter();
            // Of several places the first stands for all.
            let mount = mounts.find(|mount| mount.takes.contains(&item.kind));
            mount.map(|mount| (id.as_str(), mount))
        })
    }

    /// Whether a weapon has this calibre, or can get it from a part.
    fn can_have(&self, host: &Kind, calibre: &str) -> bool {
        let mut parts = host.mounts.iter().flat_map(|mount| &mount.takes);
        host.calibre.as_deref() == Some(calibre)
            || parts.any(|part| {
                let part = self.0.get(part).and_then(|kind| kind.calibre.as_deref());
                part == Some(calibre)
            })
    }

    /// Every kind of weapon that loose rounds of this kind are for, if it can have their calibre.
    pub fn fired_by<'a>(&'a self, rounds: &'a str) -> impl Iterator<Item = &'a str> {
        let fires = self.0.iter().filter(move |(_, weapon)| {
            let mut feeds = weapon.fed_by.iter().filter(|by| self.is_of(by, rounds));
            feeds.any(|by| {
                let suits = self.0.get(by).map_or(&[][..], |kind| &kind.suits);
                suits.is_empty() || suits.iter().any(|calibre| self.can_have(weapon, calibre))
            })
        });
        fires.map(|(id, _)| id.as_str())
    }

    /// Whether what feeds a weapon is these rounds, or a magazine with them.
    pub fn is_of(&self, feeds: &str, rounds: &str) -> bool {
        let kind = self.0.get(feeds).and_then(|kind| kind.rounds.as_ref());
        feeds == rounds || matches!(kind, Some(Rounds::Magazine { of, .. }) if of == rounds)
    }
}

impl Stash {
    /// The place on a thing where something would go as it is now, with what is there making room
    /// for it. `itself` is that thing, if it is somewhere yet.
    pub fn takes(
        &self,
        to: Id,
        item: &Item,
        itself: Option<Id>,
        catalogue: &Catalogue,
    ) -> Result<u8, Refusal> {
        let host = self.get(to).and_then(|host| catalogue.kind(&host.item));
        let mounts = &host.ok_or(Refusal::Unknown)?.mounts;
        let mut why = Refusal::DoesNotFit;
        for (at, mount) in (0..).zip(mounts) {
            if !mount.takes.contains(&item.kind) {
                continue;
            }
            match self.takes_at(to, at, item, itself, catalogue) {
                Ok(()) => return Ok(at),
                Err(refusal) => why = refusal,
            }
        }
        Err(why)
    }

    /// The same for one of its places.
    pub fn takes_at(
        &self,
        to: Id,
        at: u8,
        item: &Item,
        itself: Option<Id>,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let host = self.get(to).and_then(|host| catalogue.kind(&host.item));
        let mounts = &host.ok_or(Refusal::Unknown)?.mounts;
        let mount = mounts.get(usize::from(at)).ok_or(Refusal::Unknown)?;
        if !mount.takes.contains(&item.kind) {
            return Err(Refusal::DoesNotFit);
        }
        if let Some(on) = &mount.on {
            let is_on = |at: u8| mounts.get(usize::from(at)).is_some_and(|m| m.name == *on);
            let mut others = self.fitted(to).filter(|(_, id, _)| Some(*id) != itself);
            if !others.any(|(at, ..)| is_on(at)) {
                return Err(Refusal::NothingToBeOn);
            }
        }
        self.suits_with(item, itself, Place::Fitted { to, at }, catalogue)
    }
}
