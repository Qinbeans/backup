//! What has become of the things that somebody took into a raid: the rules only know numbers, and
//! this writes them down on the things themselves.

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use backup_sim::explosives::Grenades;
use backup_sim::player::{Hands, Magazine};
use backup_sim::stash::{Grid, Id, Item, Layers, Place, Size, Slot, put_on};

use super::stash::Locker;
use crate::content::kit::Gun;
use crate::content::pack;
use crate::content::placeholders::{self, Loads};

/// The tiles of a body, and of whatever else can be searched.
pub const ROOM: Size = Size::new(7, 9);
/// Where the weapons are worn, in the order of the rules.
pub const WEAPONS: [Slot; 2] = [Slot::FirstWeapon, Slot::SecondWeapon];

/// The kinds of things that the rules only know by numbers.
#[derive(Default)]
pub struct Kinds {
    /// By the guns that a magazine fits, how many rounds it holds, and the kind of the one at the bottom.
    pub magazines: BTreeMap<(u8, u8, u8), &'static str>,
    pub rounds: BTreeMap<usize, &'static str>,
}

impl Kinds {
    pub fn load() -> Result<Self> {
        let mut all = Self::default();
        for (kind, loads) in placeholders::loading() {
            match loads {
                Loads::Magazine(magazine, round) => {
                    let rules = pack::Magazine::load(magazine)?.rules(round)?;
                    let known = (rules.kind, rules.holds, rules.round);
                    let other = all.magazines.insert(known, kind);
                    ensure!(
                        other.is_none(),
                        "{kind} is as large as another for its guns"
                    );
                }
                Loads::Rounds(round) => {
                    let round = usize::from(pack::number("ammo", round)?);
                    all.rounds.insert(round, kind);
                }
            }
        }
        Ok(all)
    }

    /// The thing that a magazine is.
    pub fn item(&self, magazine: Magazine) -> Option<Item> {
        let known = (magazine.kind, magazine.holds, magazine.round);
        let layers = self.layers(magazine);
        Some(Item {
            kind: (*self.magazines.get(&known)?).into(),
            count: magazine.rounds.into(),
            layers: if layers.len() > 1 { layers } else { Vec::new() },
            ..Item::default()
        })
    }

    /// What is in a magazine or a tube, from the bottom up.
    fn layers(&self, magazine: Magazine) -> Layers {
        let mut layers = Layers::new();
        for round in magazine.kinds() {
            if let Some(round) = self.rounds.get(&usize::from(round)) {
                put_on(&mut layers, round, 1);
            }
        }
        layers
    }

    /// The loose rounds of this number.
    fn round(&self, number: u8) -> Option<String> {
        let round = self.rounds.get(&usize::from(number))?;
        Some((*round).into())
    }
}

/// The weapons that are worn, with everything on them.
pub fn weapons(pack: &Locker) -> [Option<(Id, Gun)>; 2] {
    WEAPONS.map(|slot| {
        let id = pack.worn(slot)?;
        Some((id, pack.gun(id)?))
    })
}

/// Write down what was fired and loaded since. The guns are those that the hands hold, and how the
/// stocks of those were set when they were last asked. Returns whether anything looks different now.
#[allow(clippy::type_complexity)]
pub fn count(
    pack: &mut Locker,
    kinds: &Kinds,
    (weapons, flips): (&mut [Option<(Id, Gun)>; 2], &mut [bool; 2]),
    hands: &Hands,
) -> bool {
    let mut has_changed = false;
    let flips = flips.iter_mut();
    for ((weapon, worn), flip) in (0u8..).zip(weapons).zip(flips) {
        let (Some((gun, looks)), Some(loaded)) = (worn, hands.loaded(weapon)) else {
            continue;
        };
        let item = loaded.magazine.and_then(|m| kinds.item(m));
        let Locker {
            stash, catalogue, ..
        } = pack;
        has_changed |= stash.set_magazine(*gun, item, catalogue);
        let own = stash.get(*gun).map(|packed| packed.item.clone());
        if let Some(own) = own.filter(|own| catalogue.has_tube(own))
            && let Some(tube) = loaded.magazine
            && let Some(own) = catalogue.filled(&own, kinds.layers(tube))
        {
            stash.set_loaded(*gun, own);
        }
        let chamber = loaded.chambered.then(|| kinds.round(loaded.round));
        stash.set_chamber(*gun, chamber.flatten());
        let [turned, set, flipped] = loaded.dials();
        let now = flipped != 0;
        // In the inventory a stock is folded here, and the hands do not know it yet.
        if std::mem::replace(flip, now) != now {
            stash.set_dials(*gun, [turned, set, flipped]);
            looks.flipped = now;
            has_changed = true;
        } else if let Some([.., own]) = stash.get(*gun).map(|packed| packed.item.dials) {
            stash.set_dials(*gun, [turned, set, own]);
        }
    }
    let stash = &mut pack.stash;
    let known: BTreeMap<u32, Magazine> =
        (hands.magazines().iter().filter_map(|m| Some((m.id?, m)))).collect();
    // Not what is in a bag that lies there: nobody has that with them. Nor what is secured.
    let in_pack = Place::is_at_hand;
    let there: Vec<(Id, Option<Loads>)> = stash
        .things()
        .filter(|(_, packed)| in_pack(packed.place))
        .map(|(id, packed)| (id, placeholders::loads(&packed.item.kind)))
        .collect();
    for (id, loads) in there {
        if !matches!(loads, Some(Loads::Magazine(..))) {
            continue;
        }
        let Some(magazine) = known.get(&id) else {
            // It is in a gun, and nothing came out for it.
            has_changed |= stash.use_up(id, &pack.catalogue).is_ok();
            continue;
        };
        if let Some(now) = kinds.item(*magazine) {
            has_changed |= stash.set_loaded(id, now);
        }
    }
    for (number, kind) in &kinds.rounds {
        let loose = stash.things().filter(|(_, p)| in_pack(p.place));
        let loose = loose.filter(|(_, p)| p.item.kind == *kind);
        let count: u16 = loose.map(|(_, p)| p.item.count).sum();
        let gone = count.saturating_sub(hands.shells(*number as u8));
        stash.use_rounds(kind, &Grid::CARRIED, gone);
    }
    has_changed
}

/// Take away the grenades that were thrown since.
pub fn count_grenades(pack: &mut Locker, grenades: &Grenades) {
    let there = pack.grenades();
    for (number, kind) in (0u8..).zip(placeholders::grenades()) {
        let gone = there[usize::from(number)].saturating_sub(grenades.left(number));
        let own = pack.stash.things();
        let own = own.filter(|(_, p)| p.place.is_at_hand() && p.item.kind == kind);
        let own: Vec<Id> = own.map(|(id, _)| id).take(gone.into()).collect();
        for id in own {
            // It has just been found there.
            let _ = pack.stash.use_up(id, &pack.catalogue);
        }
    }
}

/// Put magazines that came out of a gun into a pocket or the backpack, if there is room for them.
/// Returns whether any were, and those that there is none for.
pub fn take_in(pack: &mut Locker, kinds: &Kinds, hands: &Hands) -> (bool, Vec<Item>) {
    let loose = hands.magazines().iter().filter(|m| m.id.is_none());
    let (mut has_any, mut left) = (false, Vec::new());
    for item in loose.filter_map(|magazine| kinds.item(magazine)) {
        match pack.stash.add_along(&item, &pack.catalogue) {
            Ok(_) => has_any = true,
            Err(_) => left.push(item),
        }
    }
    (has_any, left)
}

/// Put a magazine that has no room into a gun that is worn, and the one in there where that has some.
/// Returns whether that could be done.
pub fn put_back(pack: &mut Locker, magazine: &Item) -> bool {
    let guns = WEAPONS.map(|slot| pack.worn(slot));
    let catalogue = &pack.catalogue;
    guns.into_iter().flatten().any(|gun| {
        let mut after = pack.stash.clone();
        let inside = after.magazine_in(gun, catalogue);
        let inside = inside.map(|(_, item)| item.clone());
        let fits = after
            .fed_by(gun, catalogue)
            .contains(&magazine.kind.as_str());
        after.set_magazine(gun, Some(magazine.clone()), catalogue);
        let has_room = inside.is_none_or(|own| after.add_along(&own, catalogue).is_ok());
        if fits && has_room {
            pack.stash = after;
        }
        fits && has_room
    })
}
