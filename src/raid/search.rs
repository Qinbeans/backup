//! Going through bodies, cars and one's own things. The raid goes on meanwhile.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, anyhow, bail};
use backup_sim::character::Stats;
use backup_sim::health::Health;
use backup_sim::level::Level;
use backup_sim::player::{Begins, Hands, Loaded, Loading, Magazine, Weapon};
use backup_sim::stash::{Grid, Id, Item, Place, Size, Slot, Stash};
use backup_sim::utils::vec3::Vec3;
use beam::{Manager, Scene};

use super::floor::{Floors, Giver};
use crate::content::kit::{Gun, Kit};
use crate::content::pack::{self, Carried, Container, Medicine, Npc, SIDES};
use crate::content::placeholders::{self, Loads};
use crate::logging::events;
use crate::menus::input::Input;
use crate::menus::stash::{Drag, SAID, SPARE, Shown, View, Words};
use crate::render::floor::{Lies, Look};
use crate::stage::Stage;
use crate::storage::stash::{Guard, Locker, Stock};

/// The tiles of a body, and of whatever else can be searched.
pub const ROOM: Size = Size::new(7, 9);
/// Seconds to find one thing.
const FINDS: f32 = 0.8;
/// Seconds for which it says why something was not used.
const SAID_FOR: f32 = 2.5;
/// Where the weapons are worn, in the order of the rules.
const WEAPONS: [Slot; 2] = [Slot::FirstWeapon, Slot::SecondWeapon];
/// How full the gun of somebody dead is, at least, in percent.
const LEFT_IN: u64 = 30;

/// What is loaded in a gun that is not in the player's hands. The magazine in one is a thing
/// of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Inside {
    /// Whatever they left in it.
    Left(Loaded),
    /// So many percent, of somebody else, for guns that take no magazine.
    Percent(u8),
}

impl Inside {
    /// `magazine` is the one that is in it now, for guns that take any.
    fn loaded(self, weapon: &Weapon, magazine: Option<Magazine>) -> Loaded {
        let takes_any = matches!(weapon.loading, Loading::Magazines { .. });
        match self {
            Self::Left(loaded) if takes_any => loaded.holding(magazine),
            Self::Left(loaded) => loaded,
            Self::Percent(_) if takes_any => Loaded::of(weapon, magazine),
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
    /// What is worn now.
    pub kit: Kit,
    /// The places of weapons that have changed, with what is there now.
    pub weapons: Vec<(u8, Option<Armed>)>,
}

/// Whose things are in front of the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Where {
    /// By its number among the enemies, and how many had that before it.
    Body(u8, u16),
    /// What was put down at a place, by its number.
    Floor(usize),
    /// By its number in the level.
    Container(usize),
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
    floors: Floors,
    /// What armour the rules know of.
    guards: Vec<(Id, Guard)>,
    /// What is open, and what can be seen on it.
    open: Option<(Where, Vec<(Id, String)>)>,
    /// What is written over that.
    title: String,
    /// What each magazine is called with a kind of round in it, and each kind of loose ones, by
    /// their numbers in the rules.
    kinds: Kinds,
    /// What guns can be loaded with is not what the rules know any more.
    has_restocked: bool,
    /// The weapons that they know of. Those can be changed.
    weapons: [Option<(Id, Gun)>; 2],
    /// How the stocks of those were set when the hands were last asked.
    flips: [bool; 2],
    /// What is in guns that are not in the player's hands. Others are full, as from home.
    inside: BTreeMap<Id, Inside>,
    /// Seconds until the next thing is found.
    wait: f32,
    /// Why something was not used, and the seconds for which that is still said.
    said: Option<(&'static str, f32)>,
    /// Shells that came out of a tube which is shorter now, by their kinds. They lie in the hands
    /// until there is room for them.
    shells: Vec<u8>,
    /// A round has just gone into a magazine or come out of one.
    clicked: bool,
    /// The pictures are of something else.
    has_changed: bool,
    drag: Drag,
    /// The player's, on which it depends how quickly a magazine is changed.
    stats: Stats,
    view: Option<View>,
}

/// The kinds of things that the rules only know by numbers.
#[derive(Default)]
struct Kinds {
    /// By the kind of magazine and that of the round in it.
    magazines: BTreeMap<(u8, u8), &'static str>,
    rounds: BTreeMap<usize, &'static str>,
}

impl Kinds {
    fn load() -> Result<Self> {
        let mut all = Self::default();
        for (kind, loads) in placeholders::loading() {
            match loads {
                Loads::Magazine(magazine, round) => {
                    let magazine = pack::number("magazines", magazine)?;
                    let round = pack::number("ammo", round)?;
                    all.magazines.insert((magazine, round), kind);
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
    fn item(&self, magazine: Magazine) -> Option<Item> {
        let kind = self.magazines.get(&(magazine.kind, magazine.round))?;
        Some(Item {
            kind: (*kind).into(),
            count: magazine.rounds.into(),
            dials: [0; 3],
        })
    }
}

/// The weapons that are worn, with everything on them.
fn weapons(pack: &Locker) -> [Option<(Id, Gun)>; 2] {
    WEAPONS.map(|slot| {
        let id = pack.worn(slot)?;
        Some((id, pack.gun(id)?))
    })
}

impl Search {
    pub fn new(pack: Locker, stats: Stats) -> Result<Self> {
        let mut search = Self {
            kinds: Kinds::load()?,
            shells: Vec::new(),
            has_restocked: false,
            bodies: BTreeMap::new(),
            floors: Floors::default(),
            said: None,
            clicked: false,
            has_changed: false,
            guards: Vec::new(),
            open: None,
            title: String::new(),
            flips: weapons(&pack).map(|gun| gun.is_some_and(|(_, gun)| gun.flipped)),
            weapons: weapons(&pack),
            inside: BTreeMap::new(),
            pack,
            wait: FINDS,
            drag: Drag::default(),
            stats,
            view: None,
        };
        search.fill_tubes()?;
        Ok(search)
    }

    /// Settle what is in the tubes of guns that nobody holds: so many shells, and not so much of
    /// whatever has room in them. Another tube would make some of nothing otherwise.
    fn fill_tubes(&mut self) -> Result<()> {
        let held = |id| self.weapons.iter().flatten().any(|(gun, _)| *gun == id);
        let things = self.pack.stash.things();
        let guns = things.filter(|(id, packed)| {
            placeholders::is_gun(&packed.item.kind)
                && placeholders::usual_magazine(&packed.item.kind).is_none()
                && !held(*id)
                && !matches!(self.inside.get(id), Some(Inside::Left(_)))
        });
        let guns: Vec<_> = guns.map(|(id, packed)| (id, packed.item.dials)).collect();
        for (id, dials) in guns {
            let gun = self.pack.gun(id).context("this is not a gun")?;
            let weapon = gun.rules()?;
            let inside = self.inside.get(&id).copied();
            let loaded = inside.unwrap_or(Inside::Percent(100)).loaded(&weapon, None);
            let loaded = loaded.dialled(dials, &weapon);
            self.inside.insert(id, Inside::Left(loaded));
        }
        Ok(())
    }

    /// Shells that have no room any more in a tube that is another now come out of it.
    fn change_tubes(&mut self) -> Result<()> {
        let inside: Vec<_> = self
            .inside
            .iter()
            .map(|(id, inside)| (*id, *inside))
            .collect();
        for (id, inside) in inside {
            let Inside::Left(loaded) = inside else {
                continue;
            };
            let Some(gun) = self.pack.gun(id) else {
                continue;
            };
            let (loaded, out) = loaded.in_tube_of(&gun.rules()?);
            self.inside.insert(id, Inside::Left(loaded));
            self.shells.extend(out);
        }
        // Whoever changes something has tiles in front of them.
        self.lay_down_shells(true);
        Ok(())
    }

    /// Put the shells that came out of a tube into a pocket, the backpack or onto the tiles that
    /// are open.
    fn lay_down_shells(&mut self, is_open: bool) {
        let Locker {
            stash, catalogue, ..
        } = &mut self.pack;
        let before = self.shells.len();
        self.shells.retain(|kind| {
            let kind = self.kinds.rounds.get(&usize::from(*kind));
            kind.is_some_and(|kind| !stash.add_round(kind, is_open, catalogue))
        });
        self.has_restocked |= self.shells.len() != before;
        self.has_changed |= self.shells.len() != before;
    }

    /// Where exactly things lie that are put down goes by this.
    pub fn by_chance(self, chance: u64) -> Self {
        Self {
            floors: Floors::by_chance(chance),
            ..self
        }
    }

    /// What guns can be loaded with, from the backpack and pockets.
    pub fn stock(&self) -> Result<Stock> {
        self.pack.stock()
    }

    /// The magazines in the weapons that the rules know of, wherever those are now.
    pub fn in_weapons(&self) -> Result<[Option<Magazine>; 2]> {
        let [first, second] = &self.weapons;
        let inside = |weapon: &Option<(Id, Gun)>| match weapon {
            Some((id, _)) => self.pack.magazine_in(*id),
            None => Ok(None),
        };
        Ok([inside(first)?, inside(second)?])
    }

    /// What is in the weapons when a raid begins. Those that take no magazine are full.
    pub fn begins(&self) -> Result<[Begins; 2]> {
        let inside = self.in_weapons()?;
        let Locker {
            stash, catalogue, ..
        } = &self.pack;
        Ok([0, 1].map(|place| {
            let gun = self.weapons[place].as_ref();
            let takes_any = gun.and_then(|(id, _)| stash.magazine_place(*id, catalogue));
            match takes_any {
                Some(_) => Begins::With(inside[place]),
                None => Begins::Full,
            }
        }))
    }

    /// The same, if it has changed since the last time that this was asked.
    pub fn restocked(&mut self) -> Result<Option<(Stock, [Option<Magazine>; 2])>> {
        let changed = std::mem::take(&mut self.has_restocked);
        let now = || Ok((self.stock()?, self.in_weapons()?));
        changed.then(now).transpose()
    }

    /// Whether a round has just gone into a magazine or come out of one.
    pub fn has_clicked(&mut self) -> bool {
        std::mem::take(&mut self.clicked)
    }

    /// Write down what the armour has taken since. Whoever changes what is worn asks for this
    /// first. While something is open, what was worn before still protects, and is hit.
    pub fn wear_down(&mut self, health: &Health) {
        if !self.is_open() {
            self.guards = self.pack.guards();
        }
        self.pack.wear_down(&self.guards, health);
    }

    /// How the selectors and the sights of the weapons were left the last time.
    pub fn dials(&self) -> [[u8; 3]; 2] {
        [0, 1].map(|weapon: usize| {
            let worn = self.weapons[weapon].as_ref();
            let packed = worn.and_then(|(id, _)| self.pack.stash.get(*id));
            packed.map_or([0; 3], |packed| packed.item.dials)
        })
    }

    /// Write down what the player has fired and loaded since.
    pub fn keep_count(&mut self, hands: &Hands) {
        let flips = self.flips.iter_mut();
        for ((weapon, worn), flip) in (0u8..).zip(&mut self.weapons).zip(flips) {
            let (Some((gun, looks)), Some(loaded)) = (worn, hands.loaded(weapon)) else {
                continue;
            };
            let item = loaded.magazine.and_then(|m| self.kinds.item(m));
            let Locker {
                stash, catalogue, ..
            } = &mut self.pack;
            self.has_changed |= stash.set_magazine(*gun, item, catalogue);
            let [turned, set, flipped] = loaded.dials();
            let now = flipped != 0;
            // In the inventory a stock is folded here, and the hands do not know it yet.
            if std::mem::replace(flip, now) != now {
                stash.set_dials(*gun, [turned, set, flipped]);
                looks.flipped = now;
                self.has_changed = true;
            } else if let Some([.., own]) = stash.get(*gun).map(|packed| packed.item.dials) {
                stash.set_dials(*gun, [turned, set, own]);
            }
        }
        let stash = &mut self.pack.stash;
        let known: BTreeMap<u32, Magazine> =
            (hands.magazines().iter().filter_map(|m| Some((m.id?, m)))).collect();
        let in_pack = |place| matches!(place, Place::Tiles { grid, .. } if grid != Grid::Stash);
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
                self.has_changed |= stash.use_up(id, &self.pack.catalogue).is_ok();
                continue;
            };
            if let Some(now) = self.kinds.item(*magazine) {
                let before = stash.get(id).map(|packed| packed.item.clone());
                // The pictures tell the kind, and whether there is anything in it.
                self.has_changed |= before
                    .is_some_and(|b| b.kind != now.kind || (b.count == 0) != (now.count == 0));
                stash.set_rounds(id, &now.kind, now.count);
            }
        }
        for (number, kind) in &self.kinds.rounds {
            let loose = stash.things().filter(|(_, p)| in_pack(p.place));
            let loose = loose.filter(|(_, p)| p.item.kind == *kind);
            let count: u16 = loose.map(|(_, p)| p.item.count).sum();
            let gone = count.saturating_sub(hands.shells(*number as u8));
            stash.use_rounds(kind, &Grid::CARRIED, gone);
        }
        // What came out of a gun when none went in lies in the hands until there is room for it.
        if hands.doing().is_some() {
            return;
        }
        self.lay_down_shells(self.is_open());
        let stash = &mut self.pack.stash;
        for magazine in hands.magazines().iter().filter(|m| m.id.is_none()) {
            let Some(item) = self.kinds.item(magazine) else {
                continue;
            };
            let added = stash.add_along(&item, &self.pack.catalogue);
            self.has_restocked |= added.is_ok();
        }
    }

    /// Before the words are, which go over it.
    pub fn init(&mut self, scene: &Scene, stage: &Stage) -> Result<()> {
        self.view = Some(View::new("found", scene, stage, &self.pack, SPARE)?);
        Ok(())
    }

    /// What whoever does not come back brings home.
    pub fn lost(&self) -> Locker {
        self.pack.lost()
    }

    /// Everything that the player has now, to take home. The guns are made safe: what was ready
    /// to fire comes out of them.
    pub fn into_pack(mut self, hands: &Hands) -> Locker {
        self.keep_count(hands);
        let worn = (0u8..).zip(&self.weapons).filter_map(|(weapon, worn)| {
            let (id, _) = worn.as_ref()?;
            Some((*id, Inside::Left(hands.loaded(weapon)?)))
        });
        self.inside.extend(worn);
        let Locker {
            stash, catalogue, ..
        } = &mut self.pack;
        for (gun, inside) in self.inside {
            let Inside::Left(loaded) = inside else {
                continue;
            };
            let [turned, set, _] = loaded.dials();
            if let Some([.., own]) = stash.get(gun).map(|packed| packed.item.dials) {
                stash.set_dials(gun, [turned, set, own]);
            }
            let round = self.kinds.rounds.get(&usize::from(loaded.round));
            if let Some(round) = round.filter(|_| loaded.chambered)
                && stash.magazine_place(gun, catalogue).is_some()
            {
                stash.unchamber(gun, round, catalogue);
            }
        }
        self.pack
    }

    /// How many of each kind the player has with them.
    pub fn carried(&self) -> BTreeMap<String, usize> {
        self.pack.carried()
    }

    /// What the player has with them weighs so much, in grams.
    pub fn grams(&self) -> u32 {
        self.pack.grams()
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Begin with a body, or go on where one left off. What is on it comes from `chance`.
    pub fn open(
        &mut self,
        who: (u8, u16),
        npc: &Npc,
        health: &Health,
        chance: u64,
        manager: &Manager,
    ) -> Result<()> {
        self.begin(who, npc, health, chance)?;
        self.refresh(manager)
    }

    /// The same with the container of this number in the level.
    pub fn open_container(
        &mut self,
        number: usize,
        container: &Container,
        chance: u64,
        manager: &Manager,
    ) -> Result<()> {
        self.begin_container(number, container, chance)?;
        self.refresh(manager)
    }

    /// Whether somebody has already looked into this container.
    pub fn has_opened(&self, number: usize) -> bool {
        self.bodies.contains_key(&Where::Container(number))
    }

    /// Just look at what one has, at this place. There things can be put down too.
    pub fn look(&mut self, at: Vec3, manager: &Manager) -> Result<()> {
        self.begin_at(at)?;
        self.refresh(manager)
    }

    /// Look at what lies at a place where things were put down, by its number.
    pub fn open_floor(&mut self, number: usize, manager: &Manager) -> Result<()> {
        self.begin_floor(number)?;
        self.refresh(manager)
    }

    /// The place with things that somebody could get at, how far away it is, and whether they look
    /// at something there. `ahead` is where they look from `eye`.
    pub fn floor_near(&self, feet: Vec3, eye: Vec3, ahead: Vec3) -> Option<(usize, f32, bool)> {
        self.floors.near(feet, eye, ahead)
    }

    /// Everything that lies on the floor and is to be seen, if that has changed since this was
    /// last asked.
    pub fn on_the_floor(&mut self) -> Option<Vec<Lies>> {
        self.floors.changed()
    }

    /// Lay out what `giver` has put down since the last time, and forget about what they took.
    pub fn lay(&mut self, level: &Level, giver: Giver) -> Result<()> {
        let Some((Where::Floor(floor), _)) = &self.open else {
            return Ok(());
        };
        if !self.has_changed {
            return Ok(());
        }
        let lies = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash);
        let there = self.pack.stash.things().filter(|(_, p)| lies(p.place));
        let there = there.filter_map(|(id, packed)| {
            let shown = Shown::of(id, &self.pack)?;
            Some((id, Look::new(shown, packed.item.count)))
        });
        let there = there.collect();
        self.floors.lay(*floor, level, giver, there)
    }

    /// Count how long the player, whose feet are there at this step, has been away from what they
    /// put down. Whatever they left for too long is gone. Returns how many things that were.
    pub fn leave(&mut self, step: u64, feet: Vec3) -> usize {
        // Bodies and containers keep what they have.
        let gone = self.floors.leave(step, feet).into_iter();
        let gone = gone.filter_map(|floor| self.bodies.remove(&Where::Floor(floor)));
        let lies = |place| matches!(place, Place::Tiles { .. });
        gone.map(|body| body.things.things().filter(|(_, p)| lies(p.place)).count())
            .sum()
    }

    /// Put down one of the things that the player has with them, for a script: what is worn
    /// first, but for what still has something in it.
    pub fn drop_one(&mut self) {
        let is_worn = |place| matches!(place, Place::Worn(_));
        let carried = self.pack.stash.carried();
        let carried = carried.filter(|(_, p)| !matches!(p.place, Place::Fitted { .. }));
        let mut carried: Vec<_> = carried.map(|(id, p)| (!is_worn(p.place), id)).collect();
        carried.sort_unstable();
        let (stash, catalogue) = (&mut self.pack.stash, &self.pack.catalogue);
        let mut carried = carried.into_iter();
        let dropped = carried.any(|(_, id)| stash.quick_move(id, catalogue).is_ok());
        self.has_changed |= dropped;
        self.has_restocked |= dropped;
    }

    fn begin_at(&mut self, at: Vec3) -> Result<()> {
        let number = self.floors.at(at);
        self.begin_floor(number)
    }

    fn begin_floor(&mut self, number: usize) -> Result<()> {
        let floor = Where::Floor(number);
        let body = self.bodies.remove(&floor).unwrap_or_else(Body::empty);
        self.title = "On the floor".into();
        self.lay_out(floor, body)
    }

    fn begin(&mut self, who: (u8, u16), npc: &Npc, health: &Health, chance: u64) -> Result<()> {
        let place = Where::Body(who.0, who.1);
        let body = match self.bodies.remove(&place) {
            Some(body) => body,
            None => self.body(npc, health, Npc::chance(who, chance))?,
        };
        self.title = "On the body".into();
        self.lay_out(place, body)
    }

    fn begin_container(&mut self, number: usize, one: &Container, chance: u64) -> Result<()> {
        let place = Where::Container(number);
        let body = match self.bodies.remove(&place) {
            Some(body) => body,
            None => self.inside(one, Container::chance(number, chance))?,
        };
        self.title.clone_from(&one.says);
        self.lay_out(place, body)
    }

    fn lay_out(&mut self, place: Where, body: Body) -> Result<()> {
        let there = self
            .pack
            .stash
            .add_from(&body.things, |_| true, &self.pack.catalogue)
            .map_err(|why| anyhow!("there is no room for what is there: {why:?}"))?;
        self.pack.unknown = body.unknown.iter().map(|id| there[id]).collect();
        self.drag.fixed.clone_from(&self.pack.unknown);
        self.drag.unknown.clone_from(&self.pack.unknown);
        self.drag.in_raid = true;
        if let Where::Floor(floor) = place {
            self.floors.renumber(floor, &there, there.is_empty());
        }
        let inside = body.inside.into_iter();
        self.inside
            .extend(inside.map(|(id, inside)| (there[&id], inside)));
        self.fill_tubes()?;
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
        self.drag.close()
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
        let loot = npc.loot(chance).collect();
        let all = npc.things().collect();
        self.filled(loot, all, Some((npc, health)), chance)
    }

    /// A container that nobody has opened yet.
    fn inside(&self, one: &Container, chance: u64) -> Result<Body> {
        let all = one.things.iter().collect();
        self.filled(one.loot(chance).collect(), all, None, chance)
    }

    /// Something with this `loot` in it, out of `all` that it can have. `of` is whose body it is.
    fn filled(
        &self,
        loot: Vec<&Carried>,
        all: Vec<&Carried>,
        of: Option<(&Npc, &Health)>,
        chance: u64,
    ) -> Result<Body> {
        let covers = of.map_or_else(|| Ok(Vec::new()), |(npc, _)| npc.covers())?;
        let mut body = Body::empty();
        let loot = loot
            .into_iter()
            .map(|thing| Ok((placeholders::kind(&thing.item)?, thing)));
        let mut loot = loot.collect::<Result<Vec<_>>>()?;
        // The largest first, or small things would take the room of a long gun.
        loot.sort_by_key(|(kind, _)| {
            let size = self
                .pack
                .catalogue
                .size(&self.pack.catalogue.new_item(kind));
            Reverse(size.map(|size| u16::from(size.wide) * u16::from(size.high)))
        });
        for (kind, thing) in loot {
            let part = thing.part.as_deref();
            let worn_by = of.filter(|(npc, _)| npc.wears(thing));
            let covered = covers.iter().find(|(_, own)| Some(*own) == part);
            let covered = covered.zip(of);
            let covered =
                covered.map(|((region, _), (_, health))| health.armour[*region as usize].holds);
            if covered == Some(0) {
                continue;
            }
            let mut item = self.pack.catalogue.new_item(kind);
            if self.pack.catalogue.lasts(&item).is_some() {
                item.count = covered.unwrap_or(thing.left(item.count));
            } else if item.count > 0 {
                let chance = chance ^ u64::from(body.things.things().count() as u32) << 16;
                item.count = thing.count(item.count, chance);
            }
            let added = (body.things).add_anywhere(&item, Grid::Stash, &self.pack.catalogue);
            let id = match added {
                Ok(id) => id,
                // They hold what they hold.
                Err(_) if of.is_none() => continue,
                Err(_) => bail!("there is no room on the body for {kind}"),
            };
            let mut parts = placeholders::comes_with(kind)?;
            parts.remove(placeholders::MAGAZINE);
            for (place, on) in &thing.fitted {
                parts.insert(place.clone(), placeholders::kind(on)?);
            }
            for (place, on) in &parts {
                let mut on = self.pack.catalogue.new_item(on);
                if self.pack.catalogue.lasts(&on).is_some() {
                    let side = SIDES.iter().position(|side| side == place);
                    let worn = side.zip(worn_by);
                    let worn = worn.map(|(side, (_, health))| health.plates[side].holds);
                    on.count = worn.unwrap_or(thing.left(on.count));
                    if on.count == 0 {
                        continue;
                    }
                }
                placeholders::fit_item(&mut body.things, id, place, on, &self.pack.catalogue)?;
            }
            // What suits it with these parts on it.
            let fed_by = body.things.fed_by(id, &self.pack.catalogue);
            if placeholders::usual_magazine(kind).is_some() {
                // Of the same kind as the others that they had, if they had any.
                let mut own = all.iter().filter_map(|thing| {
                    let kind = placeholders::kind(&thing.item).ok()?;
                    fed_by.contains(&kind).then_some(kind)
                });
                let first = fed_by.first().copied();
                let kind = own.next().or(first).context("nothing feeds it")?;
                let percent = LEFT_IN + chance % (101 - LEFT_IN);
                let full = self.pack.catalogue.new_item(kind);
                let left = u64::from(full.count) * percent / 100;
                let magazine = Item {
                    count: left as u16,
                    ..full
                };
                let things = &mut body.things;
                things.set_magazine(id, Some(magazine), &self.pack.catalogue);
            } else if placeholders::weapons().any(|gun| gun == kind) {
                let percent = LEFT_IN + chance % (101 - LEFT_IN);
                body.inside.insert(id, Inside::Percent(percent as u8));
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
        let was_at_work = self.drag.work.is_some();
        let moved = self.drag.update(input, stash, catalogue, delta);
        self.has_changed |= moved;
        self.has_restocked |= moved;
        self.clicked |= moved && was_at_work;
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
        self.drag.unknown.remove(&next);
        let kind = &self.pack.stash.get(next)?.item.kind;
        Some(placeholders::looks(kind).name)
    }

    /// See to a magazine that is being changed by hand. Returns what is heard of it: the place
    /// of the gun, if it is worn, and the sound.
    pub fn swap(&mut self) -> Result<Option<(Option<usize>, &'static str)>> {
        let Some(swap) = &mut self.drag.swap else {
            return Ok(None);
        };
        if swap.is_new() {
            let guns = swap.changes.iter().map(|change| {
                let gun = self.pack.gun(change.gun).context("this is not a gun")?;
                Ok(self.stats.handle(gun.rules()?))
            });
            let guns = guns.collect::<Result<Vec<_>>>()?;
            swap.takes(&guns);
            tracing::debug!(event = events::SWAP_BEGAN, seconds = swap.seconds());
        }
        Ok(swap.heard().map(|heard| {
            let is_it = |slot: &Slot| self.pack.worn(*slot) == Some(heard.gun);
            (WEAPONS.iter().position(is_it), heard.sound)
        }))
    }

    /// Whether something is seen so large that it covers everything else.
    pub fn is_inspecting(&self) -> bool {
        self.drag.inspected.is_some()
    }

    /// Whose body it is, and each part of its model that shows something which could be
    /// taken, with whether that is still there.
    pub fn seen(&self) -> Option<(u8, impl Iterator<Item = (&str, bool)>)> {
        let (Where::Body(who, _), seen) = self.open.as_ref()? else {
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
    pub fn show(&mut self, pointer: (f32, f32), width: f32, treating: Option<f32>) -> Vec<Words> {
        let Some(view) = &mut self.view else {
            return Vec::new();
        };
        let mut words = view.show(&self.pack, &self.drag, pointer, width);
        if self.drag.inspected.is_some() {
            return words;
        }
        let (stash, catalogue) = (&self.pack.stash, &self.pack.catalogue);
        let held = self.drag.held.map(|held| held.id);
        let named = held.or_else(|| self.drag.under(pointer, stash, catalogue));
        let named = named.filter(|id| !self.pack.unknown.contains(id));
        let name = named.and_then(|id| Some(self.pack.named(&stash.get(id)?.item)));
        let searching = !self.pack.unknown.is_empty();
        let title = if searching {
            "Searching..."
        } else {
            &self.title
        };
        words.push(Words::plain(title, (14.0, 34.0)));
        words.push(Words::plain(
            name.as_deref().unwrap_or("[Inventory]  Done"),
            (160.0, 34.0),
        ));
        let treating = treating.map(|part| format!("Patching up... {:.0}%", part * 100.0));
        let on = self
            .drag
            .work
            .as_ref()
            .and_then(|work| stash.get(work.on()));
        let working = on.map(|packed| self.pack.named(&packed.item));
        let kind = named.and_then(|id| Some(&stash.get(id)?.item.kind));
        let is_gun = kind.is_some_and(|kind| placeholders::weapons().any(|gun| gun == kind));
        let place = named.and_then(|id| Some(stash.get(id)?.place));
        let is_worn = matches!(place, Some(Place::Worn(_)));
        let note = (is_gun && !is_worn).then(|| "Put it on to use it".into());
        let said = self.said.map(|(words, _)| words.to_owned());
        let swapping = self.drag.swap.as_ref();
        let swapping = swapping.map(|s| format!("Changing magazine... {:.0}%", s.part() * 100.0));
        let busy = treating.or(swapping).or(working);
        if let Some(note) = said.or(busy).or(note) {
            words.retain(|words| words.at != SAID);
            words.push(Words::plain(&note, SAID));
        }
        if let Some(view) = &mut self.view {
            view.show_details(&self.pack, &self.drag, width, &mut words);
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
            self.has_restocked |= taken.is_ok();
        }
    }

    /// The weapons that are not what they were. `held` is what is in those.
    fn changed(&mut self, held: [Option<Loaded>; 2]) -> Result<Vec<(u8, Option<Armed>)>> {
        for (weapon, loaded) in self.weapons.iter().zip(held) {
            if let (Some((id, _)), Some(loaded)) = (weapon, loaded) {
                self.inside.insert(*id, Inside::Left(loaded));
            }
        }
        self.change_tubes()?;
        let now = weapons(&self.pack);
        let (mut changed, mut no_use) = (Vec::new(), Vec::new());
        for (place, (before, now)) in (0u8..).zip(self.weapons.iter().zip(&now)) {
            if before == now {
                continue;
            }
            let armed = now.as_ref().map(|(id, gun)| {
                let weapon = gun.rules()?;
                let inside = self.inside.get(id).copied();
                let inside = inside.unwrap_or(Inside::Percent(100));
                let mut loaded = inside.loaded(&weapon, self.pack.magazine_in(*id)?);
                if let (Inside::Percent(_), Some(packed)) = (inside, self.pack.stash.get(*id)) {
                    loaded = loaded.dialled(packed.item.dials, &weapon);
                }
                let packed = self.pack.stash.get(*id);
                let flipped = packed.is_some_and(|packed| packed.item.is_flipped());
                loaded = loaded.with_stock(flipped, &weapon);
                self.flips[usize::from(place)] = loaded.dials()[2] != 0;
                if loaded.chambered && !weapon.fires(loaded.round) {
                    no_use.push((*id, loaded.round));
                }
                let gun = gun.clone();
                anyhow::Ok(Armed {
                    gun,
                    weapon,
                    loaded,
                })
            });
            changed.push((place, armed.transpose()?));
        }
        // What was ready to fire comes out when the barrel is for something else now.
        for (gun, round) in no_use {
            if let Some(round) = self.kinds.rounds.get(&usize::from(round)) {
                let (stash, catalogue) = (&mut self.pack.stash, &self.pack.catalogue);
                stash.unchamber(gun, round, catalogue);
            }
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
            kit: self.pack.kit(),
        };
        let unknown = std::mem::take(&mut self.pack.unknown);
        let (things, [there, here]) = self.pack.leave_behind(ROOM)?;
        if let Where::Floor(floor) = who {
            self.floors.renumber(floor, &there, there.is_empty());
        }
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
        self.weapons = weapons(&self.pack);
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::health::{Armour, Limb};
    use backup_sim::level::Block;
    use backup_sim::player::{Loadout, Magazines};

    use backup_sim::utils::angle::Turn;

    use super::*;
    use crate::raid::floor::GONE_AFTER;

    fn search() -> Search {
        let pack = Locker::with_a_pistol().unwrap();
        let pack = pack.taken_along(ROOM).unwrap();
        Search::new(pack, Stats::default()).unwrap()
    }

    fn holds(head: u16, torso: u16) -> Health {
        let armour = |holds| Armour { holds, rating: 22 };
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
    fn there_is_room_on_every_body_for_all_that_it_has() {
        let casts = ["factory", "forest", "dam", "moor"].map(|id| {
            let raid = crate::content::pack::Raid::load(id).unwrap();
            crate::content::cast::Cast::of_raid(&raid, 0, 1).unwrap()
        });
        let npcs = || casts.iter().flat_map(|cast| &cast.npcs);
        let mut ids: Vec<_> = npcs().map(|npc| npc.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        let all = [
            "bandit_a",
            "bandit_b",
            "bandit_c",
            "breaker_a",
            "breaker_b",
            "crawler",
            "gunner_a",
            "gunner_b",
            "hind",
            "hunter",
            "raider_a",
            "raider_b",
            "raider_c",
            "sniper",
            "stag",
            "welder",
            "worker_a",
            "worker_b",
        ];
        assert_eq!(ids, all);
        let search = search();
        for npc in npcs() {
            let npc = npc.clone().with_everything();
            search.body(&npc, &holds(1, 1), 0).unwrap();
        }
    }

    /// The same for the same raid, and it stays there until somebody takes it.
    #[test]
    fn a_container_keeps_what_is_in_it() {
        let car = Container::load("car").unwrap();
        let kinds = |search: &Search| {
            let things = search.pack.stash.things();
            let lies = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash);
            let there = things.filter(|(_, thing)| lies(thing.place));
            let there = there.map(|(_, thing)| (thing.item.kind.clone(), thing.item.count));
            there.collect::<Vec<_>>()
        };
        let (mut one, mut other) = (search(), search());
        let mut different = BTreeSet::new();
        for number in 0..40 {
            assert!(!one.has_opened(number));
            one.begin_container(number, &car, 5).unwrap();
            assert_eq!(one.title, "In the car");
            assert!(one.seen().is_none(), "it has no model that shows it");
            let before = kinds(&one);
            one.close([None; 2]).unwrap();
            assert!(one.has_opened(number));
            // Whoever looks into them the other way around finds the same.
            other.begin_container(number, &car, 5).unwrap();
            assert_eq!(kinds(&other), before);
            other.close([None; 2]).unwrap();
            different.insert(before);
        }
        let full = different.iter().filter(|things| !things.is_empty());
        assert!(different.contains(&Vec::new()) && full.count() > 8);
        // Whoever comes back does not have to look for it again.
        let full = (0..40).find(|number| {
            one.begin_container(*number, &car, 5).unwrap();
            let there = kinds(&one).len();
            let found = find_all(&mut one).len();
            one.close([None; 2]).unwrap();
            assert_eq!(found, there);
            there > 0
        });
        one.begin_container(full.unwrap(), &car, 5).unwrap();
        assert!(!kinds(&one).is_empty() && find_all(&mut one).is_empty());
    }

    /// However much there is by chance, it is no mistake.
    #[test]
    fn nothing_that_is_in_a_container_is_too_much() {
        let search = search();
        for id in ["car", "van", "lorry"] {
            let one = Container::load(id).unwrap();
            for chance in 0..400 {
                search.inside(&one, chance).unwrap();
            }
            // Even with all of it, and then the rest is left out.
            let all: Vec<_> = one.things.iter().collect();
            let filled = search.filled(all.clone(), all, None, 1).unwrap();
            assert!(filled.things.things().count() > 8, "{id}");
        }
    }

    #[test]
    fn somebody_new_with_the_same_number_has_things_of_their_own() {
        let npc = Npc::load("hunter").unwrap();
        let mut search = search();
        let on = |search: &Search| {
            let things = search.pack.stash.things();
            let there = things.filter(
                |(_, packed)| matches!(packed.place, Place::Tiles { grid, .. } if grid == Grid::Stash),
            );
            let mut kinds: Vec<_> = there
                .map(|(id, packed)| (id, packed.item.kind.clone(), packed.item.count))
                .collect();
            kinds.sort();
            kinds
        };
        let of = |before| (152, before);
        search.begin(of(0), &npc, &holds(0, 0), 3).unwrap();
        let first = on(&search);
        assert!(!first.is_empty());
        find_all(&mut search);
        for (id, ..) in &first {
            let Locker {
                stash, catalogue, ..
            } = &mut search.pack;
            // What was fitted to another goes with it.
            let _ = stash.throw_away(*id, catalogue);
        }
        search.close([None; 2]).unwrap();
        search.begin(of(0), &npc, &holds(0, 0), 3).unwrap();
        assert!(on(&search).is_empty(), "it was emptied");
        search.close([None; 2]).unwrap();
        let mut kinds = std::collections::BTreeSet::new();
        for before in 1..6 {
            search.begin(of(before), &npc, &holds(0, 0), 3).unwrap();
            let there = on(&search);
            assert!(!there.is_empty(), "{before}");
            let what = there.into_iter().map(|(_, kind, count)| (kind, count));
            kinds.insert(what.collect::<Vec<_>>());
            search.close([None; 2]).unwrap();
        }
        assert!(kinds.len() > 1, "not all the same");
        // The first with a number has what it always had.
        assert_eq!(Npc::chance((3, 0), 7), 7 ^ 3 << 32);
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

        search
            .begin((1, 0), &npcs[1], &holds(0, 0), chance)
            .unwrap();
        assert!(
            search.update(&Input::default(), 0.1).is_none(),
            "it takes a while"
        );
        let all = [
            "Backpack",
            "Work gloves",
            "Medkit",
            "G9",
            "9 mm ball",
            "G9 magazine, ball",
            "G9 magazine, hollow point",
            "G9 magazine, subsonic",
            "Bandage",
            "Nuts and bolts",
        ];
        assert_eq!(find_all(&mut search), all);
        put(&mut search, "backpack", Place::Worn(Slot::Backpack));
        put(&mut search, "work_gloves", Place::Worn(Slot::Gloves));
        put(&mut search, "g9_magazine", inside(0));
        let (who, seen) = search.seen().unwrap();
        let expected = [("backpack", false), ("gloves", false), ("held", true)];
        assert_eq!((who, seen.collect::<Vec<_>>()), (1, expected.to_vec()));
        let found = search.close([None; 2]).unwrap();
        assert_eq!(search.stock().unwrap().magazines.len(), 1);
        assert!(found.weapons.is_empty(), "they are the same");

        search
            .begin((0, 0), &npcs[0], &holds(40, 45), chance)
            .unwrap();
        // Half of it, and later the rest.
        for _ in 0..25 {
            search.update(&Input::default(), 0.1);
        }
        assert_eq!(search.pack.unknown.len(), 7);
        put(&mut search, "vest", Place::Worn(Slot::Vest));
        let found = search.close([None; 2]).unwrap().kit;
        assert_eq!(
            found.armour.armour[Limb::Torso as usize].holds,
            45,
            "as it was on them"
        );

        search
            .begin((0, 0), &npcs[0], &holds(40, 45), chance)
            .unwrap();
        assert_eq!(search.pack.unknown.len(), 7);
        assert_eq!(
            find_all(&mut search),
            [
                "Wrench",
                "Wiring",
                "9 mm ball",
                "Bandage",
                "Scrap",
                "00 buck",
                "Flechette"
            ]
        );
        assert_eq!(
            search.close([None; 2]).unwrap().kit,
            Kit {
                weapons: search.pack.kit().weapons,
                gloves: Some("items/work_gloves"),
                armour: found.armour,
                ..Kit::default()
            }
        );
        // The vest is hit, and then changed for nothing.
        search.wear_down(&holds(0, 12));
        let torso = |kit: Kit| kit.armour.armour[Limb::Torso as usize].holds;
        assert_eq!(torso(search.pack.kit()), 12);
        search
            .begin((1, 0), &npcs[1], &holds(0, 0), chance)
            .unwrap();
        assert!(search.pack.unknown.is_empty(), "all of it was found before");
        // Hit once more, with something open.
        search.wear_down(&holds(0, 7));
        assert_eq!(torso(search.pack.kit()), 7);
        search.close([None; 2]).unwrap();
        let stock = search.stock().unwrap();
        let loadout = Loadout {
            begins: search.begins().unwrap(),
            magazines: Magazines::new(stock.magazines),
            ..search.pack.kit().rules().unwrap()
        };
        let hands = Hands::new(&loadout);
        let home = search.into_pack(&hands).stash.things().count();
        assert_eq!(
            home, 9,
            "the pistol, its parts and magazine, a backpack, gloves, a magazine, a vest"
        );
    }

    #[test]
    fn raiders_have_guns_with_everything_on_them() {
        for id in ["raider_a", "raider_b"] {
            let npc = Npc::load(id).unwrap().with_everything();
            let mut search = search();
            search.begin((0, 0), &npc, &holds(9, 9), 0).unwrap();
            assert!(find_all(&mut search).contains(&"SMG9"), "{id}");
            let mut things = search.pack.stash.things();
            let is = |kind: &str| kind == "placeholder:smg9";
            let (gun, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
            let there = search.pack.gun(gun).unwrap();
            assert_eq!(Some(there), npc.gun().unwrap());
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
        search.begin((0, 0), &npcs[0], &holds(9, 9), seed).unwrap();
        let found = find_all(&mut search);
        assert!(found.contains(&"Saba") && found.contains(&"Saba magazine, 00 buck"));
        put(&mut search, "saba", Place::Worn(Slot::SecondWeapon));
        let mut found = search.close([None; 2]).unwrap();
        let (_, armed) = found.weapons.pop().unwrap();
        let armed = armed.unwrap();
        assert_eq!(armed.gun, Gun::new("weapons/saba"));
        assert!(armed.loaded.magazine.unwrap().rounds <= 8);
    }

    #[test]
    fn a_gun_that_is_found_can_be_used_and_remembers_what_is_in_it() {
        let npcs = [Npc::load("raider_a").unwrap()];
        let chance = chance(&npcs);
        let mut search = search();
        let begin = |search: &mut Search| search.begin((0, 0), &npcs[0], &holds(9, 9), chance);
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
        // As [`Search::keep_count`] writes it down.
        let left = used.magazine.unwrap();
        let left = search.kinds.item(left);
        assert_eq!(left.as_ref().unwrap().count, 3, "one is ready to fire");
        stash.set_magazine(gun, left, catalogue);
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
        let mut parts = search.pack.stash.fitted(gun);
        let sight = search.pack.fitted(gun)["sight"];
        let sight = parts.find(|(_, _, p)| p.item.kind == sight);
        let sight = sight.unwrap().1;
        drop(parts);
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.quick_move(sight, catalogue).unwrap();
        let mut found = search.close([None, Some(used)]).unwrap();
        let (place, armed) = found.weapons.pop().unwrap();
        assert_eq!((place, armed.unwrap().loaded), (1, used));
    }

    #[test]
    fn a_new_barrel_in_a_raid_gives_back_the_round_that_does_not_fit_it() {
        let mut search = search();
        search.begin_at(Vec3::new(1.0, 0.0, 1.0)).unwrap();
        let second = Place::Worn(Slot::SecondWeapon);
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        let mut add = |kind: &str| {
            let item = catalogue.new_item(&format!("placeholder:{kind}"));
            stash.add_anywhere(&item, Grid::Stash, catalogue).unwrap()
        };
        let [backpack, gun, barrel] = ["backpack", "hyna", "dna_300_barrel"].map(&mut add);
        for (place, part) in placeholders::comes_with("placeholder:hyna").unwrap() {
            placeholders::fit(stash, gun, &place, part, catalogue).unwrap();
        }
        stash.quick_move(backpack, catalogue).unwrap();
        stash.put(gun, second, catalogue).unwrap();
        let mut found = search.close([None; 2]).unwrap();
        let armed = found.weapons.pop().unwrap().1.unwrap();
        // One is ready to fire, and there is no magazine under it.
        let mut ready = Loaded::with(armed.weapon.magazine);
        ready.magazine = None;
        assert!(ready.chambered);
        search.begin_at(Vec3::new(1.0, 0.0, 1.0)).unwrap();
        let of = |search: &Search, kind: &str| {
            let things = search.pack.stash.things();
            let things = things.filter(|(_, p)| p.item.kind == format!("placeholder:{kind}"));
            things.map(|(id, p)| (id, p.item.count)).next()
        };
        let barrel = of(&search, "dna_300_barrel").map_or(barrel, |(id, _)| id);
        let gun = search.pack.worn(Slot::SecondWeapon).unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.set_magazine(gun, None, catalogue);
        stash.fit(barrel, gun, catalogue).unwrap();
        let mut found = search.close([None, Some(ready)]).unwrap();
        let armed = found.weapons.pop().unwrap().1.unwrap();
        // The hands leave out what they cannot fire, and here it is in the backpack.
        assert!(!armed.weapon.fires(armed.loaded.round));
        assert_eq!(of(&search, "5_56").map(|(_, count)| count), Some(1));
        assert!(
            armed
                .weapon
                .fires(pack::number("ammo", "core:300_blk").unwrap())
        );
    }

    /// A Bernard with a tube for eight, which is worn, and the numbers of both.
    fn with_long_tube(search: &mut Search) -> [Id; 2] {
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        let item = catalogue.new_item("placeholder:bernard");
        let gun = stash.add_anywhere(&item, Grid::Stash, catalogue).unwrap();
        for (place, part) in placeholders::comes_with("placeholder:bernard").unwrap() {
            placeholders::fit(stash, gun, &place, part, catalogue).unwrap();
        }
        placeholders::fit(stash, gun, "tube", "placeholder:tony_tube", catalogue).unwrap();
        let second = Place::Worn(Slot::SecondWeapon);
        stash.put(gun, second, catalogue).unwrap();
        let mut on = stash.fitted(gun);
        let tube = on.find(|(.., p)| p.item.kind == "placeholder:tony_tube");
        [gun, tube.unwrap().1]
    }

    /// The loose shells that are there, by their kinds.
    fn loose(stash: &Stash) -> BTreeMap<String, u16> {
        let mut all = BTreeMap::new();
        for (_, packed) in stash.things() {
            if let Some(Loads::Rounds(_)) = placeholders::loads(&packed.item.kind) {
                let name = packed.item.kind.replace("placeholder:", "");
                *all.entry(name).or_default() += packed.item.count;
            }
        }
        all
    }

    /// Eight shells are in it, two slugs on top of the usual ones, and one is ready to fire.
    fn mixed(weapon: &Weapon) -> Loaded {
        let slug = pack::number("ammo", "core:slug").unwrap();
        let mut bytes = Loaded::with(weapon.magazine).to_bytes();
        // The last two places, as they are written in a recording.
        let [.., seventh, eighth] = &mut bytes;
        (*seventh, *eighth) = (slug + 1, slug + 1);
        Loaded::from_bytes(bytes, Some(weapon.magazine)).unwrap()
    }

    #[test]
    fn a_full_tube_that_comes_off_gives_its_shells_back() {
        let here = Vec3::new(1.0, 0.0, 1.0);
        let mut search = search();
        search.begin_at(here).unwrap();
        with_long_tube(&mut search);
        let mut found = search.close([None; 2]).unwrap();
        let armed = found.weapons.pop().unwrap().1.unwrap();
        assert_eq!(armed.weapon.magazine.holds, 8);
        let full = mixed(&armed.weapon);
        let before = loose(&search.pack.stash);
        assert!(before.is_empty(), "{before:?}");

        search.begin_at(here).unwrap();
        let tube = |search: &Search| {
            let mut things = search.pack.stash.things();
            let found = things.find(|(_, p)| p.item.kind == "placeholder:tony_tube");
            found.unwrap().0
        };
        let off = tube(&search);
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.lay_down(off, Grid::Stash, catalogue).unwrap();
        let mut found = search.close([None, Some(full)]).unwrap();
        let armed = found.weapons.pop().unwrap().1.unwrap();
        let left = armed.loaded.magazine.unwrap();
        assert_eq!((left.holds, left.rounds), (5, 5));
        assert!(armed.loaded.chambered);
        // There is no pocket and no backpack, so they lie on the floor: the last ones first.
        assert!(loose(&search.pack.stash).is_empty());
        search.begin_at(here).unwrap();
        let there = loose(&search.pack.stash);
        assert_eq!((there["slug"], there["00_buck"]), (2, 1), "{there:?}");

        // On again there is room in it, and nothing new.
        let (gun, on) = (search.pack.worn(Slot::SecondWeapon).unwrap(), tube(&search));
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.fit(on, gun, catalogue).unwrap();
        let mut found = search.close([None, Some(armed.loaded)]).unwrap();
        let armed = found.weapons.pop().unwrap().1.unwrap();
        let left = armed.loaded.magazine.unwrap();
        assert_eq!((left.holds, left.rounds), (8, 5));
    }

    /// What nobody holds is settled when it is seen, before anybody can put a tube on it.
    #[test]
    fn a_longer_tube_on_a_gun_that_was_found_fills_nothing() {
        let here = Vec3::new(1.0, 0.0, 1.0);
        let mut search = search();
        search.begin_at(here).unwrap();
        let [gun, tube] = with_long_tube(&mut search);
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.lay_down(tube, Grid::Stash, catalogue).unwrap();
        stash.lay_down(gun, Grid::Stash, catalogue).unwrap();
        search.inside.insert(gun, Inside::Percent(80));
        search.fill_tubes().unwrap();
        let shells = |search: &Search, gun| match search.inside[&gun] {
            Inside::Left(loaded) => loaded.magazine.unwrap().rounds + u8::from(loaded.chambered),
            Inside::Percent(_) => panic!("it is not settled"),
        };
        assert_eq!(shells(&search, gun), 4);
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.fit(tube, gun, catalogue).unwrap();
        let second = Place::Worn(Slot::SecondWeapon);
        stash.put(gun, second, catalogue).unwrap();
        let mut found = search.close([None; 2]).unwrap();
        let armed = found.weapons.pop().unwrap().1.unwrap();
        let left = armed.loaded.magazine.unwrap();
        assert_eq!((left.holds, left.rounds), (8, 3));
        assert!(loose(&search.pack.stash).is_empty());
    }

    #[test]
    fn shells_wait_in_the_hands_until_there_is_room() {
        let mut search = search();
        search.begin_at(Vec3::new(1.0, 0.0, 1.0)).unwrap();
        let slug = pack::number("ammo", "core:slug").unwrap();
        search.shells = vec![slug, slug];
        search.lay_down_shells(false);
        assert_eq!(search.shells.len(), 2, "no pocket, no backpack");
        search.lay_down_shells(true);
        assert!(search.shells.is_empty() && search.has_restocked);
        assert_eq!(loose(&search.pack.stash)["slug"], 2);
    }

    #[test]
    fn things_are_put_down_and_found_there_again() {
        let mut search = search();
        let here = Vec3::new(1.0, 0.0, 1.0);
        search.begin_at(here).unwrap();
        assert!(search.seen().is_none(), "it is nobody");
        let bandage = search.pack.catalogue.new_item("placeholder:bandage");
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
        assert_eq!(count(&search), 5, "the pistol, its parts and magazine");
        search.begin_at(here + Vec3::new(9.0, 0.0, 0.0)).unwrap();
        assert_eq!(count(&search), 5, "it is not over there");
        search.close([None; 2]).unwrap();
        search.begin_at(here + Vec3::new(1.0, 0.0, 0.0)).unwrap();
        assert_eq!(count(&search), 6);
        let mut things = search.pack.stash.things();
        let is = |kind: &str| placeholders::medicine(kind).is_some();
        let (id, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
        drop(things);
        search.used_up(id);
        assert_eq!(count(&search), 5);
        assert!(search.has_changed);
    }

    const HERE: Vec3 = Vec3::new(6.0, 0.5, 6.0);

    /// Lay out what was put down there, as in a frame of a raid.
    fn lay(search: &mut Search) -> Option<Vec<Lies>> {
        let mut level = Level::filled([24, 6, 24], Block::Air);
        level.fill([0, 0, 0], [24, 1, 24], Block::Floor);
        let facing = Turn::from_degrees(90.0);
        search.has_changed = true;
        let feet = HERE;
        search.lay(&level, Giver { feet, facing }).unwrap();
        search.on_the_floor()
    }

    fn add(search: &mut Search, kind: &str, count: u16) -> Id {
        let mut item = search.pack.catalogue.new_item(kind);
        item.count = count;
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.add_anywhere(&item, Grid::Stash, catalogue).unwrap()
    }

    #[test]
    fn what_is_put_down_lies_there_until_it_is_taken() {
        let mut search = search();
        search.begin_at(HERE).unwrap();
        assert_eq!(lay(&mut search), None);
        search.drop_one();
        let pistol = lay(&mut search).unwrap();
        assert!(matches!(
            &pistol[..],
            [Lies {
                look: Look::Thing(_, true),
                ..
            }]
        ));
        add(&mut search, "placeholder:bandage", 1);
        let both = lay(&mut search).unwrap();
        assert_eq!((both.len(), &both[0]), (2, &pistol[0]));
        // It stays where it is while nobody looks through it, and when somebody does again.
        search.close([None; 2]).unwrap();
        assert_eq!(search.on_the_floor(), None);
        assert!(search.floor_near(HERE, HERE, Vec3::default()).is_some());
        search.begin_floor(0).unwrap();
        assert_eq!(lay(&mut search), None);
        search.take_all();
        let left = lay(&mut search).unwrap();
        assert!(left.len() < 2, "{left:?}");
        let there: Vec<Id> = search.pack.stash.things().map(|(id, _)| id).collect();
        for id in there {
            let _ = search.pack.stash.throw_away(id, &search.pack.catalogue);
        }
        assert_eq!(lay(&mut search), Some(Vec::new()));
        search.close([None; 2]).unwrap();
        assert_eq!(search.floor_near(HERE, HERE, Vec3::default()), None);
    }

    #[test]
    fn half_a_stack_stays_and_a_gun_looks_like_what_is_left_on_it() {
        let mut search = search();
        search.begin_at(HERE).unwrap();
        search.drop_one();
        add(&mut search, "placeholder:9mm", 20);
        let before = lay(&mut search).unwrap();
        let rounds = |all: &[Lies]| {
            let mut looks = all.iter().map(|one| one.look.clone());
            looks.find(|look| matches!(look, Look::Rounds(..)))
        };
        let Some(Look::Rounds(_, 12)) = rounds(&before) else {
            panic!("{before:?}");
        };
        let floor = [Grid::Stash];
        search.pack.stash.use_rounds("placeholder:9mm", &floor, 17);
        let after = lay(&mut search).unwrap();
        assert!(
            matches!(rounds(&after), Some(Look::Rounds(_, 3))),
            "{after:?}"
        );
        assert_eq!(after[1].at, before[1].at);
        // Without its magazine.
        let stash = &mut search.pack.stash;
        let mut guns = stash.things().filter_map(|(_, p)| match p.place {
            Place::Fitted { to, .. } => Some(to),
            _ => None,
        });
        let gun = guns.next().unwrap();
        drop(guns);
        assert!(stash.set_magazine(gun, None, &search.pack.catalogue));
        let bare = lay(&mut search).unwrap();
        assert!(matches!(bare[0].look, Look::Thing(_, false)), "{bare:?}");
        assert_eq!(bare[0].at, after[0].at);
    }

    #[test]
    fn the_same_raid_puts_things_in_the_same_places() {
        let raid = |chance| {
            let mut search = search().by_chance(chance);
            search.begin_at(HERE).unwrap();
            for _ in 0..4 {
                search.drop_one();
                lay(&mut search);
            }
            add(&mut search, "placeholder:bandage", 1);
            lay(&mut search).unwrap()
        };
        assert_eq!(raid(5), raid(5));
        assert_ne!(raid(5), raid(6));
    }

    #[test]
    fn what_was_left_for_too_long_is_lost_but_not_what_is_on_bodies() {
        let mut search = search();
        let bodies = |search: &Search| search.bodies.len();
        let car = Container::load("car").unwrap();
        search.begin_container(0, &car, 1).unwrap();
        search.close([None; 2]).unwrap();
        search.begin_at(HERE).unwrap();
        search.drop_one();
        add(&mut search, "placeholder:bandage", 1);
        lay(&mut search);
        search.close([None; 2]).unwrap();
        assert_eq!(bodies(&search), 2);
        let far = HERE + Vec3::new(40.0, 0.0, 0.0);
        assert_eq!(search.leave(0, far), 0);
        assert_eq!(search.leave(GONE_AFTER - 1, far), 0);
        assert_eq!(search.leave(GONE_AFTER, far), 2);
        assert_eq!(bodies(&search), 1);
        assert_eq!(search.floor_near(HERE, HERE, Vec3::default()), None);
        search.begin_at(HERE).unwrap();
        let left = lay(&mut search);
        assert_eq!(left, Some(Vec::new()), "nothing is left to pick up");
    }

    #[test]
    fn broken_armour_is_not_there() {
        let npcs = [Npc::load("bandit_a").unwrap()];
        let chance = chance(&npcs);
        let mut search = search();
        search
            .begin((0, 0), &npcs[0], &holds(0, 45), chance)
            .unwrap();
        assert!(!find_all(&mut search).contains(&"Helmet"));
    }

    #[test]
    fn a_magazine_that_is_used_goes_back_with_what_is_left_in_it() {
        use backup_sim::level::rooms::test_room;
        use backup_sim::protocol::Command;
        use backup_sim::raid::Raid;

        let npcs = [Npc::load("bandit_b").unwrap()];
        let chance = chance(&npcs);
        let mut search = search();
        search
            .begin((0, 0), &npcs[0], &holds(0, 0), chance)
            .unwrap();
        find_all(&mut search);
        put(&mut search, "backpack", Place::Worn(Slot::Backpack));
        let place = Place::Tiles {
            grid: Grid::Backpack,
            x: 2,
            y: 1,
            turned: false,
        };
        put(&mut search, "g9_magazine", place);
        search.close([None; 2]).unwrap();
        let there = |search: &Search| {
            let mut things = search.pack.stash.things();
            let (_, packed) = things.find(|(_, p)| p.place == place).unwrap();
            packed.item.clone()
        };
        let carried = there(&search).count;
        assert!((1..=15).contains(&carried));

        let mut loadout = search.pack.kit().rules().unwrap();
        loadout.begins = search.begins().unwrap();
        let Stock { magazines, shells } = search.stock().unwrap();
        assert_eq!(magazines.len(), 1);
        loadout.magazines = backup_sim::player::Magazines::new(magazines);
        loadout.shells = shells;
        let mut raid = Raid::new(test_room(1), 1, &loadout);
        let mut wait = |raid: &mut Raid, command: Command, steps| {
            for _ in 0..steps {
                raid.step(&command);
            }
            search.keep_count(&raid.snapshot().players[0].hands);
        };
        let (fire, reload) = (
            Command {
                fire: true,
                ..Command::default()
            },
            Command {
                reload: true,
                ..Command::default()
            },
        );
        wait(&mut raid, Command::default(), 120);
        for _ in 0..3 {
            wait(&mut raid, fire, 2);
            wait(&mut raid, Command::default(), 40);
        }
        wait(&mut raid, reload, 3);
        wait(&mut raid, Command::default(), 300);
        let loaded = raid.snapshot().players[0].hands.loaded(0).unwrap();
        assert_eq!(u16::from(loaded.magazine.unwrap().rounds), carried);
        let used = there(&search);
        assert_eq!(
            (used.kind.as_str(), used.count),
            ("placeholder:g9_magazine", 11),
            "one of them was in the gun already"
        );
        assert_eq!(search.pack.named(&used), "G9 magazine, ball: 11 of 15");
        // It is saved like that, and it is the one that comes next.
        assert_eq!(search.stock().unwrap().magazines[0].rounds, 11);

        // The other one is in the gun, and what was ready to fire goes back into it, or to the
        // loose rounds if it is full.
        let gun = search.pack.worn(Slot::FirstWeapon).unwrap();
        let (_, inside) = {
            let Locker {
                stash, catalogue, ..
            } = &search.pack;
            stash.magazine_in(gun, catalogue).unwrap()
        };
        assert_eq!(inside.count, carried);
        let rounds = |pack: &Locker| -> u16 {
            let things = pack.stash.carried();
            things.map(|(_, p)| p.item.count).sum()
        };
        let before = rounds(&search.pack);
        let pack = search.into_pack(&raid.snapshot().players[0].hands);
        assert_eq!(rounds(&pack), before + 1, "not one is lost");
    }

    #[test]
    fn a_gun_is_set_as_it_was_left() {
        use backup_sim::level::rooms::test_room;
        use backup_sim::player::Mode;
        use backup_sim::protocol::Command;
        use backup_sim::raid::Raid;

        let mut locker = Locker::unsaved().unwrap();
        locker.stash = Stash::new(crate::content::placeholders::STASH_SIZE);
        let smg = locker.catalogue.new_item("placeholder:smg9");
        let place = Place::Worn(Slot::FirstWeapon);
        locker.stash.add(smg, place, &locker.catalogue).unwrap();
        let mut modes = Vec::new();
        for _ in 0..4 {
            let search = Search::new(locker, Stats::default()).unwrap();
            let loadout = Loadout {
                begins: search.begins().unwrap(),
                dials: search.dials(),
                ..search.pack.kit().rules().unwrap()
            };
            let mut raid = Raid::new(test_room(1), 1, &loadout);
            modes.push(raid.snapshot().players[0].hands.mode().unwrap());
            // To the next one, once it is out.
            for step in 0..200 {
                raid.step(&Command {
                    mode: step == 100,
                    ..Command::default()
                });
            }
            locker = search.into_pack(&raid.snapshot().players[0].hands);
        }
        // Whoever left it on safe finds it ready to fire.
        assert_eq!(modes, [Mode::Semi, Mode::Auto, Mode::Semi, Mode::Auto]);
    }

    #[test]
    fn a_stock_stays_as_it_was_folded_in_the_hands_or_in_the_inventory() {
        use backup_sim::level::rooms::test_room;
        use backup_sim::protocol::Command;
        use backup_sim::raid::Raid;

        let mut locker = Locker::unsaved().unwrap();
        locker.stash = Stash::new(crate::content::placeholders::STASH_SIZE);
        let smg = locker.catalogue.new_item("placeholder:smg9");
        let place = Place::Worn(Slot::FirstWeapon);
        let gun = locker.stash.add(smg, place, &locker.catalogue).unwrap();
        for (place, on) in placeholders::comes_with("placeholder:smg9").unwrap() {
            placeholders::fit(&mut locker.stash, gun, &place, on, &locker.catalogue).unwrap();
        }
        let mut search = Search::new(locker, Stats::default()).unwrap();
        search.begin_at(Vec3::ZERO).unwrap();
        let loadout = Loadout {
            begins: search.begins().unwrap(),
            dials: search.dials(),
            ..search.pack.kit().rules().unwrap()
        };
        let mut raid = Raid::new(test_room(1), 1, &loadout);
        let folds = |raid: &mut Raid| {
            for step in 0..300 {
                raid.step(&Command {
                    fold: step == 100,
                    ..Command::default()
                });
            }
        };
        let is_flipped = |search: &Search| {
            let gun = search.pack.worn(Slot::FirstWeapon).unwrap();
            search.pack.stash.get(gun).unwrap().item.is_flipped()
        };
        folds(&mut raid);
        assert!(raid.snapshot().players[0].hands.is_flipped());
        search.keep_count(&raid.snapshot().players[0].hands);
        assert!(is_flipped(&search), "folded in the hands");

        // Opened in the inventory: the hands hear of it, and do not fold it again.
        let gun = search.pack.worn(Slot::FirstWeapon).unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        stash.flip(gun, catalogue).unwrap();
        search.keep_count(&raid.snapshot().players[0].hands);
        assert!(!is_flipped(&search));
        let pack = search.into_pack(&raid.snapshot().players[0].hands);
        let gun = pack.worn(Slot::FirstWeapon).unwrap();
        assert!(!pack.stash.get(gun).unwrap().item.is_flipped());
    }

    #[test]
    fn what_is_done_by_hand_with_the_magazine_in_a_gun_counts_at_once() {
        let mut search = search();
        search.begin_at(Vec3::ZERO).unwrap();
        let gun = search.pack.worn(Slot::FirstWeapon).unwrap();
        let mut hands = Hands::new(&Loadout {
            begins: search.begins().unwrap(),
            ..search.pack.kit().rules().unwrap()
        });
        let left = |search: &Search| {
            let [first, second] = search.in_weapons().unwrap();
            assert!(second.is_none());
            first.map(|magazine| magazine.rounds)
        };
        assert_eq!(left(&search), Some(15));
        search.keep_count(&hands);
        assert_eq!(left(&search), Some(14), "one is ready to fire");
        assert!(!search.has_changed, "it looks the same");
        // Taken out: the rules hear of it, and it does not come back by itself.
        let Locker {
            stash, catalogue, ..
        } = &mut search.pack;
        let (magazine, _) = stash.magazine_in(gun, catalogue).unwrap();
        stash.quick_move(magazine, catalogue).unwrap();
        search.has_restocked = true;
        let (_, inside) = search.restocked().unwrap().unwrap();
        assert_eq!(inside, [None; 2]);
        let mut raid = backup_sim::raid::Raid::new(
            backup_sim::level::rooms::test_room(1),
            1,
            &Loadout {
                begins: [Begins::Full; 2],
                ..search.pack.kit().rules().unwrap()
            },
        );
        raid.restock([], Default::default(), inside);
        hands = raid.snapshot().players[0].hands;
        search.keep_count(&hands);
        assert_eq!(left(&search), None);
        let count = search.pack.stash.things().count();
        assert_eq!(
            count, 5,
            "the pistol with its parts, and the magazine on the floor"
        );
        // Left there, only what was ready to fire is taken home.
        search
            .close([0, 1].map(|weapon| hands.loaded(weapon)))
            .unwrap();
        let pack = search.into_pack(&hands);
        assert_eq!(pack.stash.things().count(), 4, "no backpack for the round");
    }
}
