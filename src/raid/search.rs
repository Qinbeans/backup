//! Going through bodies and one's own things. The raid goes on meanwhile.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow};
use backup_sim::health::{Health, Limb};
use backup_sim::player::{Loaded, Magazine, Weapon};
use backup_sim::stash::{Grid, Id, Item, Place, Size, Slot, Stash};
use backup_sim::utils::vec3::Vec3;
use beam::{Color, Manager, Scene};

use crate::content::kit::{Gun, Kit};
use crate::content::pack::{Medicine, Npc};
use crate::content::placeholders;
use crate::menus::input::Input;
use crate::menus::stash::{Drag, SAID, View, Words};
use crate::stage::Stage;
use crate::storage::stash::Locker;

/// The tiles of a body.
pub const ROOM: Size = Size::new(7, 7);
/// Seconds to find one thing.
const FINDS: f32 = 0.8;
/// Seconds for which it says why something was not used.
const SAID_FOR: f32 = 2.5;
/// Metres within which one gets at what was put down.
const REACH: f32 = 2.0;
/// Where the limbs are written, with what is left of each.
const LIMBS: [(Limb, &str, (f32, f32)); 4] = [
    (Limb::Head, "Head", (160.0, 199.0)),
    (Limb::Torso, "Body", (205.0, 199.0)),
    (Limb::Arms, "Arms", (160.0, 210.0)),
    (Limb::Legs, "Legs", (205.0, 210.0)),
];
const WELL: Color = Color::rgb(168, 184, 152);
const HURT: Color = Color::rgb(232, 176, 72);
const BADLY: Color = Color::rgb(232, 96, 72);

/// Where the weapons are worn, in the order of the rules.
const WEAPONS: [Slot; 2] = [Slot::FirstWeapon, Slot::SecondWeapon];
/// How full the gun of somebody dead is, at least, in percent.
const LEFT_IN: u64 = 30;

/// What is loaded in a gun that is not in the player's hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Inside {
    /// Whatever they left in it.
    Left(Loaded),
    /// So many percent, of somebody else.
    Percent(u8),
}

impl Inside {
    fn loaded(self, weapon: &Weapon) -> Loaded {
        match self {
            Self::Left(loaded) => loaded,
            Self::Percent(percent) => {
                let magazine = weapon.magazine;
                let rounds = u16::from(magazine.holds) * u16::from(percent) / 100;
                Loaded::with(Magazine {
                    rounds: rounds as u8,
                    ..magazine
                })
            }
        }
    }
}

/// A gun that is worn from now on, with what is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Armed {
    pub gun: Gun,
    pub weapon: Weapon,
    pub loaded: Loaded,
}

/// What is different after a search.
#[derive(Debug, Default)]
pub struct Found {
    /// What helps at once, beside weapons.
    pub kit: Kit,
    /// The places of weapons that have changed, with what is there now.
    pub weapons: Vec<(u8, Option<Armed>)>,
}

/// Whose things are in front of the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Where {
    Body(u8),
    /// What was put down at a place, by its number.
    Floor(usize),
}

/// What is on a body that nobody is searching right now.
#[derive(Debug)]
struct Body {
    things: Stash,
    unknown: BTreeSet<Id>,
    /// What can be seen on its model, and the part that shows it.
    seen: Vec<(Id, String)>,
    inside: BTreeMap<Id, Inside>,
}

impl Body {
    fn empty() -> Self {
        Self {
            things: Stash::new(ROOM),
            unknown: BTreeSet::new(),
            seen: Vec::new(),
            inside: BTreeMap::new(),
        }
    }
}

/// What a player has with them, and what is on the bodies they search.
pub struct Search {
    /// With what is on the body in front of them, if there is one.
    pack: Locker,
    bodies: BTreeMap<Where, Body>,
    /// Where things were put down.
    floors: Vec<Vec3>,
    /// What is open, and what can be seen on it.
    open: Option<(Where, Vec<(Id, String)>)>,
    /// What the rules know of. It stays where it is.
    kit: BTreeSet<Id>,
    /// The weapons that they know of. Those can be changed.
    weapons: [Option<(Id, Gun)>; 2],
    /// What is in guns that are not in the player's hands. Others are full, as from home.
    inside: BTreeMap<Id, Inside>,
    /// Seconds until the next thing is found.
    wait: f32,
    /// Why something was not used, and the seconds for which that is still said.
    said: Option<(&'static str, f32)>,
    /// The pictures are of something else.
    has_changed: bool,
    drag: Drag,
    view: Option<View>,
}

/// What of it the rules know of.
fn kit(pack: &Locker) -> BTreeSet<Id> {
    let things = pack
        .stash
        .things()
        .filter(|(_, packed)| match packed.place {
            Place::Worn(slot) => slot != Slot::Backpack && !WEAPONS.contains(&slot),
            Place::Tiles { grid, .. } => {
                grid == Grid::Backpack && placeholders::loads(&packed.item.kind).is_some()
            }
            Place::Fitted { .. } => false,
        });
    things.map(|(id, _)| id).collect()
}

/// The weapons that are worn, with everything on them.
fn weapons(pack: &Locker) -> [Option<(Id, Gun)>; 2] {
    WEAPONS.map(|slot| {
        let id = pack.worn(slot)?;
        Some((id, pack.gun(id)?))
    })
}

impl Search {
    pub fn new(pack: Locker) -> Self {
        Self {
            bodies: BTreeMap::new(),
            floors: Vec::new(),
            said: None,
            has_changed: false,
            open: None,
            kit: kit(&pack),
            weapons: weapons(&pack),
            inside: BTreeMap::new(),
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
        self.refresh(manager)
    }

    /// Just look at what one has, at this place. There things can be put down too.
    pub fn look(&mut self, at: Vec3, manager: &Manager) -> Result<()> {
        self.begin_at(at)?;
        self.refresh(manager)
    }

    fn begin_at(&mut self, at: Vec3) -> Result<()> {
        let mut floors = self.floors.iter();
        let near = floors.position(|floor| (*floor - at).length() < REACH);
        let number = near.unwrap_or(self.floors.len());
        if near.is_none() {
            self.floors.push(at);
        }
        let floor = Where::Floor(number);
        let body = self.bodies.remove(&floor).unwrap_or_else(Body::empty);
        self.lay_out(floor, body)
    }

    fn begin(&mut self, who: u8, npc: &Npc, health: &Health, chance: u64) -> Result<()> {
        let body = match self.bodies.remove(&Where::Body(who)) {
            Some(body) => body,
            None => self.body(npc, health, chance ^ u64::from(who) << 32)?,
        };
        self.lay_out(Where::Body(who), body)
    }

    fn lay_out(&mut self, place: Where, body: Body) -> Result<()> {
        let there = self
            .pack
            .stash
            .add_from(&body.things, |_| true, &self.pack.catalogue)
            .map_err(|why| anyhow!("there is no room for what is there: {why:?}"))?;
        self.pack.unknown = body.unknown.iter().map(|id| there[id]).collect();
        self.drag.fixed = self.kit.union(&self.pack.unknown).copied().collect();
        self.drag.in_raid = true;
        let inside = body.inside.into_iter();
        self.inside
            .extend(inside.map(|(id, inside)| (there[&id], inside)));
        let seen = body.seen.into_iter().map(|(id, part)| (there[&id], part));
        self.open = Some((place, seen.collect()));
        self.wait = FINDS;
        Ok(())
    }

    /// Make pictures of what is new.
    fn refresh(&mut self, manager: &Manager) -> Result<()> {
        self.has_changed = false;
        let view = self.view.as_mut();
        view.map_or(Ok(()), |view| view.refresh(&self.pack, manager))
    }

    /// The same, if anything was changed since.
    pub fn keep_up(&mut self, manager: &Manager) -> Result<()> {
        if self.has_changed {
            self.refresh(manager)?;
        }
        Ok(())
    }

    /// Close the list at the pointer. Returns whether there was one.
    pub fn close_list(&mut self) -> bool {
        self.drag.context.take().is_some()
    }

    /// What the player wants to use now. It is still there until it is [`Self::used_up`].
    pub fn wanted(&mut self) -> Option<(Id, Medicine)> {
        let id = self.drag.used()?;
        let medicine = placeholders::medicine(&self.pack.stash.get(id)?.item.kind)?;
        Some((id, medicine))
    }

    pub fn used_up(&mut self, id: Id) {
        // It is in a list of what is there to use, so it can go.
        let gone = self.pack.stash.use_up(id, &self.pack.catalogue);
        self.has_changed |= gone.is_ok();
    }

    pub fn say(&mut self, words: &'static str) {
        self.said = Some((words, SAID_FOR));
    }

    /// One that has not been searched yet. Broken armour is not worth finding.
    fn body(&self, npc: &Npc, health: &Health, chance: u64) -> Result<Body> {
        let covers = npc.covers()?;
        let mut body = Body::empty();
        for thing in npc.loot(chance) {
            let part = thing.part.as_deref();
            let covered = covers.iter().find(|(_, own)| Some(*own) == part);
            if covered.is_some_and(|(limb, _)| health.armour(*limb).holds == 0) {
                continue;
            }
            let kind = placeholders::kind(&thing.item)?;
            let id = lay_down(&mut body.things, kind, &self.pack)
                .ok_or_else(|| anyhow!("there is no room on the body for {kind}"))?;
            if placeholders::weapons().any(|gun| gun == kind) {
                let percent = LEFT_IN + chance % (101 - LEFT_IN);
                body.inside.insert(id, Inside::Percent(percent as u8));
            }
            for (place, on) in &thing.fitted {
                let on = placeholders::kind(on)?;
                placeholders::fit(&mut body.things, id, place, on, &self.pack.catalogue)?;
            }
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
        self.has_changed |= self.drag.update(input, stash, catalogue, delta);
        let said = self.said.map(|(words, left)| (words, left - delta));
        self.said = said.filter(|(_, left)| *left > 0.0);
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
        let (Where::Body(who), seen) = self.open.as_ref()? else {
            return None;
        };
        let still = seen.iter().map(|(id, part)| {
            let place = self.pack.stash.get(*id).map(|packed| packed.place);
            let still = matches!(place, Some(Place::Tiles { grid, .. }) if grid == Grid::Stash);
            (part.as_str(), still)
        });
        Some((*who, still))
    }

    /// Returns the words that go with it. `treating` is how far the player is with that, from 0
    /// to 1.
    pub fn show(
        &mut self,
        pointer: (f32, f32),
        width: f32,
        health: &Health,
        treating: Option<f32>,
    ) -> Vec<Words> {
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
            match self.open {
                Some((Where::Floor(_), _)) => "On the floor",
                _ => "On the body",
            }
        };
        words.push(Words::plain(title, (14.0, 34.0)));
        words.push(Words::plain(name.unwrap_or("Tab  Done"), (160.0, 34.0)));
        let treating = treating.map(|part| format!("Patching up... {:.0}%", part * 100.0));
        let kind = named.and_then(|id| Some(&stash.get(id)?.item.kind));
        let is_gun = kind.is_some_and(|kind| placeholders::weapons().any(|gun| gun == kind));
        let place = named.and_then(|id| Some(stash.get(id)?.place));
        let is_worn = matches!(place, Some(Place::Worn(_)));
        let note = (is_gun && !is_worn).then(|| "Put it on to use it".into());
        let said = self.said.map(|(words, _)| words.to_owned());
        if let Some(note) = said.or(treating).or(note) {
            words.retain(|words| words.at != SAID);
            words.push(Words::plain(&note, SAID));
        }
        for (limb, name, at) in LIMBS {
            let (left, whole) = (health.left(limb), Health::PERSON[limb as usize]);
            let color = match u32::from(left) * 100 / u32::from(whole) {
                100 => WELL,
                41.. => HURT,
                _ => BADLY,
            };
            let left = format!("{name} {left}");
            words.push(Words {
                words: left,
                at,
                color,
            });
        }
        words
    }

    /// Take everything that was found, as far as there is room.
    pub fn take_all(&mut self) {
        let lies = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash);
        let things = self.pack.stash.things();
        let there = things.filter(|(id, thing)| lies(thing.place) && !self.drag.fixed.contains(id));
        let there: Vec<Id> = there.map(|(id, _)| id).collect();
        for id in there {
            let taken = self.pack.stash.quick_move(id, &self.pack.catalogue);
            self.has_changed |= taken.is_ok();
        }
    }

    /// The weapons that are not what they were. `held` is what is in those.
    fn changed(&mut self, held: [Option<Loaded>; 2]) -> Result<Vec<(u8, Option<Armed>)>> {
        for (weapon, loaded) in self.weapons.iter().zip(held) {
            if let (Some((id, _)), Some(loaded)) = (weapon, loaded) {
                self.inside.insert(*id, Inside::Left(loaded));
            }
        }
        let now = weapons(&self.pack);
        let mut changed = Vec::new();
        for (place, (before, now)) in (0u8..).zip(self.weapons.iter().zip(&now)) {
            if before == now {
                continue;
            }
            let armed = now.as_ref().map(|(id, gun)| {
                let weapon = gun.rules()?;
                let inside = self.inside.get(id).copied();
                let loaded = inside.unwrap_or(Inside::Percent(100)).loaded(&weapon);
                let gun = gun.clone();
                anyhow::Ok(Armed {
                    gun,
                    weapon,
                    loaded,
                })
            });
            changed.push((place, armed.transpose()?));
        }
        Ok(changed)
    }

    /// Leave the rest on the body. `held` is what is in the weapons that were worn until now.
    pub fn close(&mut self, held: [Option<Loaded>; 2]) -> Result<Found> {
        // What is held goes back to where it was.
        self.drag = Drag::default();
        if let Some(view) = &mut self.view {
            view.clear();
        }
        let Some((who, seen)) = self.open.take() else {
            return Ok(Found::default());
        };
        let found = Found {
            weapons: self.changed(held)?,
            kit: self.pack.kit_beside(&self.kit),
        };
        let unknown = std::mem::take(&mut self.pack.unknown);
        let (things, [there, here]) = self.pack.leave_behind(ROOM)?;
        let is_there = |id: Id| there.get(&id).copied();
        let known = std::mem::take(&mut self.inside);
        let follow = |to: &BTreeMap<Id, Id>| {
            let known = known.iter();
            let known = known.filter_map(|(id, inside)| Some((*to.get(id)?, *inside)));
            known.collect::<BTreeMap<_, _>>()
        };
        let inside = follow(&there);
        self.inside = follow(&here);
        let seen = seen.into_iter();
        let body = Body {
            things,
            unknown: unknown.into_iter().filter_map(is_there).collect(),
            seen: seen
                .filter_map(|(id, part)| Some((is_there(id)?, part)))
                .collect(),
            inside,
        };
        self.bodies.insert(who, body);
        self.kit = kit(&self.pack);
        self.weapons = weapons(&self.pack);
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
        let found = search.close([None; 2]).unwrap();
        assert_eq!(found.kit.magazines, ["core:g9_magazine"]);
        assert!(found.weapons.is_empty(), "they are the same");

        search.begin(0, &npcs[0], &holds(40, 45), chance).unwrap();
        // Half of it, and later the rest.
        for _ in 0..25 {
            search.update(&Input::default(), 0.1);
        }
        assert_eq!(search.pack.unknown.len(), 3);
        put(&mut search, "vest", Place::Worn(Slot::Vest));
        let found = search.close([None; 2]).unwrap().kit;
        assert_eq!(found.armour, ["items/vest"]);
        assert!(found.magazines.is_empty(), "it was told before");

        search.begin(0, &npcs[0], &holds(40, 45), chance).unwrap();
        assert_eq!(search.pack.unknown.len(), 3);
        assert_eq!(find_all(&mut search), ["Bandage", "Scrap", "Wiring"]);
        assert_eq!(
            search.close([None; 2]).unwrap().kit,
            Kit {
                weapons: search.pack.kit().weapons,
                ..Kit::default()
            }
        );
        search.begin(1, &npcs[1], &holds(0, 0), chance).unwrap();
        assert!(search.pack.unknown.is_empty(), "all of it was found before");
        search.close([None; 2]).unwrap();
        let home = search.into_pack().stash.things().count();
        assert_eq!(home, 4, "the pistol, a backpack, a magazine and a vest");
    }

    #[test]
    fn raiders_have_guns_with_everything_on_them() {
        for id in ["raider_a", "raider_b"] {
            let npcs = [Npc::load(id).unwrap()];
            let chance = chance(&npcs);
            let mut search = search();
            search.begin(0, &npcs[0], &holds(9, 9), chance).unwrap();
            assert!(find_all(&mut search).contains(&"SMG9"), "{id}");
            let mut things = search.pack.stash.things();
            let is = |kind: &str| kind == "placeholder:smg9";
            let (gun, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
            let there = search.pack.gun(gun).unwrap();
            assert_eq!(Some(there), npcs[0].gun().unwrap());
        }
    }

    #[test]
    fn a_raider_now_and_then_has_a_saba_and_there_is_room_for_all_of_it() {
        let npcs = [Npc::load("raider_a").unwrap()];
        let has = |seed: u64, id: &str| npcs[0].loot(seed).any(|thing| thing.item == id);
        let with = (0..1000).filter(|&seed| has(seed, "core:saba")).count();
        assert!((20..120).contains(&with), "{with} of 1000");
        let all =
            (0..1_000_000).find(|&seed| npcs[0].loot(seed).count() == npcs[0].things().count());
        // Or else one with everything that matters.
        let most = |seed| {
            [
                "core:saba",
                "core:saba_magazine",
                "core:smg9_magazine",
                "core:medkit",
            ]
            .iter()
            .all(|id| has(seed, id))
                && has(seed, "core:plate_carrier")
                && has(seed, "core:combat_helmet")
        };
        let seed = all
            .or_else(|| (0..10_000_000).find(|&seed| most(seed)))
            .unwrap();
        let mut search = search();
        search.begin(0, &npcs[0], &holds(9, 9), seed).unwrap();
        let found = find_all(&mut search);
        assert!(found.contains(&"Saba") && found.contains(&"Saba magazine"));
        put(&mut search, "saba", Place::Worn(Slot::SecondWeapon));
        let mut found = search.close([None; 2]).unwrap();
        let (_, armed) = found.weapons.pop().unwrap();
        let armed = armed.unwrap();
        assert_eq!(armed.gun, Gun::plain("weapons/saba"));
        assert!(armed.loaded.magazine.unwrap().rounds <= 8);
    }

    #[test]
    fn a_gun_that_is_found_can_be_used_and_remembers_what_is_in_it() {
        let npcs = [Npc::load("raider_a").unwrap()];
        let chance = chance(&npcs);
        let mut search = search();
        let begin = |search: &mut Search| search.begin(0, &npcs[0], &holds(9, 9), chance);
        begin(&mut search).unwrap();
        find_all(&mut search);
        let second = Place::Worn(Slot::SecondWeapon);
        put(&mut search, "smg9", second);
        let mut found = search.close([None; 2]).unwrap();
        let (place, armed) = found.weapons.pop().unwrap();
        let armed = armed.unwrap();
        assert_eq!((place, found.weapons.len()), (1, 0));
        assert_eq!(Some(armed.gun), npcs[0].gun().unwrap());
        let rounds = armed.loaded.magazine.unwrap().rounds;
        assert!(armed.loaded.chambered && (8..30).contains(&rounds));

        // Half of that is fired, and it is put down and picked up again.
        let used = Loaded::with(Magazine {
            rounds: 4,
            ..armed.weapon.magazine
        });
        let worn = |search: &Search| search.pack.worn(Slot::SecondWeapon).unwrap();
        begin(&mut search).unwrap();
        let gun = worn(&search);
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.quick_move(gun, catalogue).unwrap();
        let mut found = search.close([None, Some(used)]).unwrap();
        assert_eq!(found.weapons.pop(), Some((1, None)));
        begin(&mut search).unwrap();
        put(&mut search, "smg9", second);
        let mut found = search.close([None; 2]).unwrap();
        let (_, armed) = found.weapons.pop().unwrap();
        assert_eq!(armed.unwrap().loaded, used);

        // Something taken off it makes it another gun with the same rounds in it.
        begin(&mut search).unwrap();
        let gun = worn(&search);
        let sight = search.pack.stash.fitted(gun).next().unwrap().1;
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.quick_move(sight, catalogue).unwrap();
        let mut found = search.close([None, Some(used)]).unwrap();
        let (place, armed) = found.weapons.pop().unwrap();
        assert_eq!((place, armed.unwrap().loaded), (1, used));
    }

    #[test]
    fn things_are_put_down_and_found_there_again() {
        let mut search = search();
        let here = Vec3::new(1.0, 0.0, 1.0);
        search.begin_at(here).unwrap();
        assert!(search.seen().is_none(), "it is nobody");
        let bandage = Item {
            kind: "placeholder:bandage".into(),
        };
        let place = Place::Tiles {
            grid: Grid::Stash,
            x: 0,
            y: 0,
            turned: false,
        };
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.add(bandage, place, catalogue).unwrap();
        search.close([None; 2]).unwrap();
        let count = |search: &Search| search.pack.stash.things().count();
        assert_eq!(count(&search), 1, "the pistol");
        search.begin_at(here + Vec3::new(9.0, 0.0, 0.0)).unwrap();
        assert_eq!(count(&search), 1, "it is not over there");
        search.close([None; 2]).unwrap();
        search.begin_at(here + Vec3::new(1.0, 0.0, 0.0)).unwrap();
        assert_eq!(count(&search), 2);
        let mut things = search.pack.stash.things();
        let is = |kind: &str| placeholders::medicine(kind).is_some();
        let (id, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
        drop(things);
        search.used_up(id);
        assert_eq!(count(&search), 1);
        assert!(search.has_changed);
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
