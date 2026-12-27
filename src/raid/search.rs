//! Searching bodies. The raid goes on meanwhile.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow};
use backup_sim::health::Health;
use backup_sim::stash::{Grid, Id, Item, Place, Size, Slot, Stash};
use beam::{Manager, Scene};

use crate::content::kit::Kit;
use crate::content::pack::Npc;
use crate::content::placeholders;
use crate::menus::input::Input;
use crate::menus::stash::{Drag, View, Words};
use crate::stage::Stage;
use crate::storage::stash::Locker;

/// The tiles of a body.
pub const ROOM: Size = Size::new(6, 5);
/// Seconds to find one thing.
const FINDS: f32 = 0.8;

/// What is on a body that nobody is searching right now.
#[derive(Debug)]
struct Body {
    things: Stash,
    unknown: BTreeSet<Id>,
    /// What can be seen on its model, and the part that shows it.
    seen: Vec<(Id, String)>,
}

/// What a player has with them, and what is on the bodies they search.
pub struct Search {
    /// With what is on the body in front of them, if there is one.
    pack: Locker,
    bodies: BTreeMap<u8, Body>,
    /// Whose body that is, and what can be seen on it.
    open: Option<(u8, Vec<(Id, String)>)>,
    /// What the rules know of. It stays where it is.
    kit: BTreeSet<Id>,
    /// Seconds until the next thing is found.
    wait: f32,
    drag: Drag,
    view: Option<View>,
}

/// What of it the rules know of.
fn kit(pack: &Locker) -> BTreeSet<Id> {
    let things = pack
        .stash
        .things()
        .filter(|(_, packed)| match packed.place {
            Place::Worn(slot) => slot != Slot::Backpack,
            Place::Tiles { grid, .. } => {
                grid == Grid::Backpack && placeholders::loads(&packed.item.kind).is_some()
            }
            Place::Fitted { to, .. } => {
                let on = pack.stash.get(to).map(|on| on.place);
                matches!(on, Some(Place::Worn(_)))
            }
        });
    things.map(|(id, _)| id).collect()
}

impl Search {
    pub fn new(pack: Locker) -> Self {
        Self {
            bodies: BTreeMap::new(),
            open: None,
            kit: kit(&pack),
            pack,
            wait: FINDS,
            drag: Drag::default(),
            view: None,
        }
    }

    /// Before the words are, which go over it.
    pub fn init(&mut self, scene: &Scene, stage: &Stage) -> Result<()> {
        self.view = Some(View::new("found", scene, stage, &self.pack)?);
        Ok(())
    }

    /// Everything that the player has now, to take home.
    pub fn into_pack(self) -> Locker {
        self.pack
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Begin with a body, or go on where one left off. What is on it comes from `chance`.
    pub fn open(
        &mut self,
        who: u8,
        npc: &Npc,
        health: &Health,
        chance: u64,
        manager: &Manager,
    ) -> Result<()> {
        self.begin(who, npc, health, chance)?;
        let view = self.view.as_mut();
        view.map_or(Ok(()), |view| view.refresh(&self.pack, manager))
    }

    fn begin(&mut self, who: u8, npc: &Npc, health: &Health, chance: u64) -> Result<()> {
        let body = match self.bodies.remove(&who) {
            Some(body) => body,
            None => self.body(npc, health, chance ^ u64::from(who) << 32)?,
        };
        let there = self
            .pack
            .stash
            .add_from(&body.things, |_| true, &self.pack.catalogue)
            .map_err(|why| anyhow!("there is no room for what is on a body: {why:?}"))?;
        self.pack.unknown = body.unknown.iter().map(|id| there[id]).collect();
        self.drag.fixed = self.kit.union(&self.pack.unknown).copied().collect();
        let seen = body.seen.into_iter().map(|(id, part)| (there[&id], part));
        self.open = Some((who, seen.collect()));
        self.wait = FINDS;
        Ok(())
    }

    /// One that has not been searched yet. Broken armour is not worth finding.
    fn body(&self, npc: &Npc, health: &Health, chance: u64) -> Result<Body> {
        let covers = npc.covers()?;
        let mut body = Body {
            things: Stash::new(ROOM),
            unknown: BTreeSet::new(),
            seen: Vec::new(),
        };
        for thing in npc.loot(chance) {
            let part = thing.part.as_deref();
            let covered = covers.iter().find(|(_, own)| Some(*own) == part);
            if covered.is_some_and(|(limb, _)| health.armour(*limb).holds == 0) {
                continue;
            }
            let kind = placeholders::kind(&thing.item)?;
            let id = lay_down(&mut body.things, kind, &self.pack)
                .ok_or_else(|| anyhow!("there is no room on the body for {kind}"))?;
            body.unknown.insert(id);
            body.seen.extend(part.map(|part| (id, part.to_owned())));
        }
        Ok(body)
    }

    /// Returns what has just been found.
    pub fn update(&mut self, input: &Input, delta: f32) -> Option<&'static str> {
        let Locker {
            stash, catalogue, ..
        } = &mut self.pack;
        self.drag.update(input, stash, catalogue, delta);
        let next = self.pack.unknown.first().copied()?;
        self.wait -= delta;
        if self.wait > 0.0 {
            return None;
        }
        self.wait = FINDS;
        self.pack.unknown.remove(&next);
        self.drag.fixed.remove(&next);
        let kind = &self.pack.stash.get(next)?.item.kind;
        Some(placeholders::looks(kind).name)
    }

    /// Whose body it is, and each part of its model that shows something which could be
    /// taken, with whether that is still there.
    pub fn seen(&self) -> Option<(u8, impl Iterator<Item = (&str, bool)>)> {
        let (who, seen) = self.open.as_ref()?;
        let still = seen.iter().map(|(id, part)| {
            let place = self.pack.stash.get(*id).map(|packed| packed.place);
            let still = matches!(place, Some(Place::Tiles { grid, .. }) if grid == Grid::Stash);
            (part.as_str(), still)
        });
        Some((*who, still))
    }

    /// Returns the words that go with it.
    pub fn show(&mut self, pointer: (f32, f32), width: f32) -> Vec<Words> {
        let Some(view) = &mut self.view else {
            return Vec::new();
        };
        let mut words = view.show(&self.pack, &self.drag, pointer, width);
        let (stash, catalogue) = (&self.pack.stash, &self.pack.catalogue);
        let held = self.drag.held.map(|held| held.id);
        let named = held.or_else(|| self.drag.under(pointer, stash, catalogue));
        let named = named.filter(|id| !self.pack.unknown.contains(id));
        let name = named.and_then(|id| Some(placeholders::looks(&stash.get(id)?.item.kind).name));
        let searching = !self.pack.unknown.is_empty();
        let title = if searching {
            "Searching..."
        } else {
            "On the body"
        };
        words.push(Words::plain(title, (14.0, 34.0)));
        words.push(Words::plain(name.unwrap_or("F  Done"), (160.0, 34.0)));
        words
    }

    /// Leave the rest on the body. Returns what was taken that helps at once.
    pub fn close(&mut self) -> Result<Kit> {
        // What is held goes back to where it was.
        self.drag = Drag::default();
        if let Some(view) = &mut self.view {
            view.clear();
        }
        let Some((who, seen)) = self.open.take() else {
            return Ok(Kit::default());
        };
        let found = self.pack.kit_beside(&self.kit);
        let unknown = std::mem::take(&mut self.pack.unknown);
        let (things, there) = self.pack.leave_behind(ROOM)?;
        let is_there = |id: Id| there.get(&id).copied();
        let seen = seen.into_iter();
        let body = Body {
            things,
            unknown: unknown.into_iter().filter_map(is_there).collect(),
            seen: seen
                .filter_map(|(id, part)| Some((is_there(id)?, part)))
                .collect(),
        };
        self.bodies.insert(who, body);
        self.kit = kit(&self.pack);
        Ok(found)
    }
}

/// On the first free tiles.
fn lay_down(things: &mut Stash, kind: &str, pack: &Locker) -> Option<Id> {
    let places = (0..ROOM.high).flat_map(|y| (0..ROOM.wide).map(move |x| (x, y)));
    let mut added = places.filter_map(|(x, y)| {
        let place = Place::Tiles {
            grid: Grid::Stash,
            x,
            y,
            turned: false,
        };
        let item = Item { kind: kind.into() };
        things.add(item, place, &pack.catalogue).ok()
    });
    added.next()
}

#[cfg(test)]
mod tests {
    use backup_sim::health::Armour;

    use super::*;

    fn search() -> Search {
        Search::new(Locker::unsaved().unwrap().taken_along(ROOM).unwrap())
    }

    fn holds(head: u16, torso: u16) -> Health {
        let armour = |holds| Armour { stops: 50, holds };
        let none = Armour::default();
        Health::new(Health::PERSON, [armour(head), armour(torso), none, none])
    }

    fn find_all(search: &mut Search) -> Vec<&'static str> {
        (0..100)
            .filter_map(|_| search.update(&Input::default(), 0.1))
            .collect()
    }

    /// A seed for which everything is on both bodies.
    fn chance(npcs: &[Npc]) -> u64 {
        let all = |chance: &u64| {
            let mut npcs = (0u64..).zip(npcs);
            npcs.all(|(who, npc)| npc.loot(chance ^ who << 32).count() == npc.things().count())
        };
        (0..).find(all).unwrap()
    }

    fn put(search: &mut Search, kind: &str, place: Place) {
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        let lies = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash);
        let mut things = stash.things();
        let (id, _) = things
            .find(|(_, p)| p.item.kind == format!("placeholder:{kind}") && lies(p.place))
            .unwrap();
        drop(things);
        stash.put(id, place, catalogue).unwrap();
    }

    #[test]
    fn two_bodies_are_searched_and_what_helps_counts_at_once() {
        let npcs = ["bandit_a", "bandit_b"].map(|id| Npc::load(id).unwrap());
        let chance = chance(&npcs);
        let mut search = search();
        let inside = |x| Place::Tiles {
            grid: Grid::Backpack,
            x,
            y: 0,
            turned: false,
        };

        search.begin(1, &npcs[1], &holds(0, 0), chance).unwrap();
        assert!(
            search.update(&Input::default(), 0.1).is_none(),
            "it takes a while"
        );
        let all = [
            "Backpack",
            "G9",
            "G9 magazine",
            "G9 magazine",
            "Medkit",
            "Bandage",
        ];
        assert_eq!(find_all(&mut search), all);
        put(&mut search, "backpack", Place::Worn(Slot::Backpack));
        put(&mut search, "g9_magazine", inside(0));
        let (who, seen) = search.seen().unwrap();
        let expected = [("backpack", false), ("held", true)];
        assert_eq!((who, seen.collect::<Vec<_>>()), (1, expected.to_vec()));
        let found = search.close().unwrap();
        assert_eq!(found.magazines, ["core:g9_magazine"]);

        search.begin(0, &npcs[0], &holds(40, 45), chance).unwrap();
        // Half of it, and later the rest.
        for _ in 0..25 {
            search.update(&Input::default(), 0.1);
        }
        assert_eq!(search.pack.unknown.len(), 3);
        put(&mut search, "vest", Place::Worn(Slot::Vest));
        let found = search.close().unwrap();
        assert_eq!(found.armour, ["items/vest"]);
        assert!(found.magazines.is_empty(), "it was told before");

        search.begin(0, &npcs[0], &holds(40, 45), chance).unwrap();
        assert_eq!(search.pack.unknown.len(), 3);
        assert_eq!(find_all(&mut search), ["Bandage", "Scrap", "Wiring"]);
        assert_eq!(
            search.close().unwrap(),
            Kit {
                weapons: search.pack.kit().weapons,
                ..Kit::default()
            }
        );
        search.begin(1, &npcs[1], &holds(0, 0), chance).unwrap();
        assert!(search.pack.unknown.is_empty(), "all of it was found before");
        search.close().unwrap();
        let home = search.into_pack().stash.things().count();
        assert_eq!(home, 4, "the pistol, a backpack, a magazine and a vest");
    }

    #[test]
    fn broken_armour_is_not_there() {
        let npcs = [Npc::load("bandit_a").unwrap()];
        let chance = chance(&npcs);
        let mut search = search();
        search.begin(0, &npcs[0], &holds(0, 45), chance).unwrap();
        assert!(!find_all(&mut search).contains(&"Helmet"));
    }
}
