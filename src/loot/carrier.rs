//! What one player has with them. The rules only know numbers of it, and are told when those change.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::health::Health;
use backup_sim::player::{Hands, Loaded, Weapon};
use backup_sim::protocol::Change;
use backup_sim::stash::{Id, Item, Place, Slot, Stash};
use backup_sim::utils::vec3::Vec3;

use super::inside::{Inside, Insides};
use super::pile::Where;
use crate::content::appearance::Appearance;
use crate::content::kit::Gun;
use crate::content::looks::Looks;
use crate::content::placeholders;
use crate::logging::events;
use crate::storage::keeping::{self, Kinds, ROOM, weapons};
use crate::storage::stash::{Guard, Locker, Stock};

/// Steps to find one thing.
pub const FINDS: u32 = backup_sim::STEP_RATE * 4 / 5;

/// A gun that is worn from now on, with what is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Armed {
    pub gun: Gun,
    pub weapon: Weapon,
    pub loaded: Loaded,
}

/// The places of weapons that have changed, with what is there now.
pub type Rearmed = Vec<(u8, Option<Armed>)>;

/// What somebody dead had, side by side.
pub struct Fallen {
    pub things: Stash,
    /// What of it they wore, and what was in the backpack and in pockets.
    pub worn: Vec<(Slot, Id)>,
    pub packed: BTreeSet<Id>,
}

pub struct Carrier {
    /// While they go through something, that is in front of them too.
    pub pack: Locker,
    pub looks: Looks,
    /// What the others were told that they look like.
    pub seen: Appearance,
    /// The weapons that the rules know of. Those can be changed.
    weapons: [Option<(Id, Gun)>; 2],
    /// How the stocks of those were set when the hands were last asked.
    flips: [bool; 2],
    /// What armour they know of.
    guards: Vec<(Id, Guard)>,
    /// Shells that came out of a tube which is shorter now, by their kinds. They lie in the hands
    /// until there is room for them.
    shells: Vec<u8>,
    /// What they go through.
    pub open: Option<Where>,
    /// Where they stood when they began with that.
    pub stands: Vec3,
    /// Steps until the next thing is found.
    pub wait: u32,
    /// The number of the last thing that they asked for, and whether they have heard of that.
    pub done: u32,
    pub has_heard: bool,
    /// Something else happened to their things than what they did.
    pub is_stale: bool,
    /// What guns can be loaded with is not what the rules know any more.
    pub has_restocked: bool,
    /// They are dead, and what they had is on their body.
    pub is_dead: bool,
}

impl Carrier {
    pub fn new(pack: Locker, looks: Looks) -> Self {
        let weapons = weapons(&pack);
        Self {
            flips: [0, 1].map(|i: usize| weapons[i].as_ref().is_some_and(|(_, gun)| gun.flipped)),
            weapons,
            guards: pack.guards(),
            seen: pack.appearance(looks),
            looks,
            pack,
            shells: Vec::new(),
            open: None,
            stands: Vec3::ZERO,
            wait: FINDS,
            done: 0,
            has_heard: true,
            is_stale: false,
            has_restocked: false,
            is_dead: false,
        }
    }

    /// Settle what is in the tubes of guns that nobody holds: so many shells, and not so much of
    /// whatever has room in them. Another tube would make some of nothing otherwise.
    pub fn fill_tubes(&self, insides: &mut Insides) -> Result<()> {
        let held = |id| self.weapons.iter().flatten().any(|(gun, _)| *gun == id);
        for (id, packed) in self.pack.stash.things() {
            let kind = &packed.item.kind;
            if !placeholders::is_gun(kind)
                || placeholders::usual_magazine(kind).is_some()
                || held(id)
                || matches!(insides.get(&id), Some(Inside::Left(_)))
            {
                continue;
            }
            let weapon = self.pack.gun(id).context("this is not a gun")?.rules()?;
            let inside = insides.get(&id).copied();
            let loaded = inside.unwrap_or(Inside::Percent(100)).loaded(&weapon, None);
            insides.insert(id, Inside::Left(loaded.dialled(packed.item.dials, &weapon)));
        }
        Ok(())
    }

    /// Shells that have no room any more in a tube that is another now come out of it.
    fn change_tubes(&mut self, kinds: &Kinds, insides: &mut Insides) -> Result<()> {
        for (id, inside) in insides {
            let (Inside::Left(loaded), Some(gun)) = (*inside, self.pack.gun(*id)) else {
                continue;
            };
            let (loaded, out) = loaded.in_tube_of(&gun.rules()?);
            *inside = Inside::Left(loaded);
            self.shells.extend(out);
        }
        self.lay_down_shells(kinds);
        Ok(())
    }

    /// Put the shells that came out of a tube into a pocket, the backpack or onto the tiles that
    /// are open.
    fn lay_down_shells(&mut self, kinds: &Kinds) {
        let is_open = self.open.is_some();
        let Locker {
            stash, catalogue, ..
        } = &mut self.pack;
        let before = self.shells.len();
        self.shells.retain(|kind| {
            let kind = kinds.rounds.get(&usize::from(*kind));
            kind.is_some_and(|kind| !stash.add_round(kind, is_open, catalogue))
        });
        self.has_restocked |= self.shells.len() != before;
    }

    /// Write down what they have fired and loaded, and what their armour has taken since. While
    /// something is open, what was worn before still protects, and is hit.
    pub fn count(&mut self, kinds: &Kinds, hands: &Hands, health: &Health) {
        let before = self.open.is_some().then(|| self.pack.stash.clone());
        self.write_down(kinds, hands, health);
        // What came out of a gun when none went in, or a smaller one, lies in the hands until there is
        // room for it.
        if hands.doing().is_none() {
            self.lay_down_shells(kinds);
            self.has_restocked |= keeping::take_in(&mut self.pack, kinds, hands).0;
        }
        self.is_stale |= before.is_some_and(|before| before != self.pack.stash);
    }

    fn write_down(&mut self, kinds: &Kinds, hands: &Hands, health: &Health) {
        if self.open.is_none() {
            self.guards = self.pack.guards();
        }
        self.pack.wear_down(&self.guards, health);
        let guns = (&mut self.weapons, &mut self.flips);
        keeping::count(&mut self.pack, kinds, guns, hands);
    }

    /// Whether they wear other weapons or armour than the rules know of.
    pub fn has_changed(&self) -> bool {
        weapons(&self.pack) != self.weapons || self.pack.guards() != self.guards
    }

    /// What they wear now is what counts. Returns the weapons that are not what they were.
    pub fn settle(
        &mut self,
        kinds: &Kinds,
        hands: &Hands,
        insides: &mut Insides,
    ) -> Result<Rearmed> {
        let before = self.pack.stash.clone();
        self.let_go(hands, insides);
        self.change_tubes(kinds, insides)?;
        let now = weapons(&self.pack);
        let (mut changed, mut no_use) = (Vec::new(), Vec::new());
        for (place, (before, now)) in (0u8..).zip(self.weapons.iter().zip(&now)) {
            if before == now {
                continue;
            }
            let armed = now.as_ref().map(|(id, gun)| {
                let weapon = gun.rules()?;
                let inside = insides.get(id).copied();
                let inside = inside.unwrap_or(Inside::Percent(100));
                let mut loaded = inside.loaded(&weapon, self.pack.magazine_in(*id)?);
                let packed = self.pack.stash.get(*id);
                if let (Inside::Percent(_), Some(packed)) = (inside, packed) {
                    loaded = loaded.dialled(packed.item.dials, &weapon);
                }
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
            if let Some(round) = kinds.rounds.get(&usize::from(round)) {
                let (stash, catalogue) = (&mut self.pack.stash, &self.pack.catalogue);
                stash.unchamber(gun, round, catalogue);
            }
        }
        self.weapons = now;
        self.guards = self.pack.guards();
        self.is_stale |= before != self.pack.stash;
        Ok(changed)
    }

    /// Write down what is in the guns that they hold.
    fn let_go(&self, hands: &Hands, insides: &mut Insides) {
        let held = (0u8..).zip(&self.weapons).filter_map(|(place, worn)| {
            let (id, _) = worn.as_ref()?;
            Some((*id, Inside::Left(hands.loaded(place)?)))
        });
        insides.extend(held);
    }

    /// What guns can be loaded with, from the backpack and pockets, and the magazines in the
    /// weapons that the rules know of, wherever those are now.
    pub fn restock(&self) -> Result<Change> {
        let Stock { magazines, shells } = self.pack.stock()?;
        let inside = |weapon: &Option<(Id, Gun)>| match weapon {
            Some((id, _)) => self.pack.magazine_in(*id),
            None => Ok(None),
        };
        let [first, second] = &self.weapons;
        Ok(Change::Restock {
            magazines,
            shells,
            inside: [inside(first)?, inside(second)?],
        })
    }

    /// What everything that they have with them weighs.
    pub fn burden(&self) -> Change {
        Change::Burden(self.pack.grams())
    }

    /// Everything that somebody dead had. Nothing is left with them.
    pub fn fall(
        &mut self,
        kinds: &Kinds,
        hands: &Hands,
        health: &Health,
        insides: &mut Insides,
    ) -> Result<Fallen> {
        self.pack.wear_down(&self.pack.guards(), health);
        let guns = (&mut self.weapons, &mut self.flips);
        keeping::count(&mut self.pack, kinds, guns, hands);
        self.let_go(hands, insides);
        self.fill_tubes(insides)?;
        self.is_dead = true;
        let next = self.pack.stash.next();
        let had = std::mem::replace(&mut self.pack.stash, Stash::numbered(ROOM, next));
        let packed = had
            .things()
            .filter(|(_, packed)| matches!(packed.place, Place::Tiles { .. }));
        let packed = packed.map(|(id, _)| id).collect();
        let catalogue = &self.pack.catalogue;
        let (mut all, worn) = had.spread_out(ROOM, catalogue);
        // What was in their hands just then.
        let loose = hands.magazines().iter().filter(|m| m.id.is_none());
        let magazines = loose.filter_map(|magazine| kinds.item(magazine));
        let shells = std::mem::take(&mut self.shells);
        let shells = shells.iter().filter_map(|kind| {
            let kind = kinds.rounds.get(&usize::from(*kind))?;
            let item = catalogue.new_item(kind);
            Some(Item { count: 1, ..item })
        });
        for item in magazines.chain(shells) {
            all.add_below(&item, catalogue);
        }
        self.pack.stash = Stash::numbered(ROOM, all.next());
        self.weapons = [None, None];
        self.guards.clear();
        Ok(Fallen {
            things: all,
            worn,
            packed,
        })
    }

    /// Everything that they have, to take home. The guns are made safe: what was ready to fire comes
    /// out of them. A magazine that they still have in their hands, without room for it, goes back into
    /// its gun, and the smaller one that is in there into a pocket.
    pub fn home(
        mut self,
        kinds: &Kinds,
        hands: &Hands,
        health: &Health,
        insides: &mut Insides,
    ) -> Locker {
        self.write_down(kinds, hands, health);
        self.lay_down_shells(kinds);
        let (_, left) = keeping::take_in(&mut self.pack, kinds, hands);
        for item in left {
            if !keeping::put_back(&mut self.pack, &item) {
                tracing::warn!(event = events::NO_ROOM, kind = item.kind);
            }
        }
        self.let_go(hands, insides);
        let guns = self.pack.stash.things().map(|(id, _)| id);
        let guns: Vec<_> = guns
            .filter_map(|id| Some((id, *insides.get(&id)?)))
            .collect();
        for (gun, inside) in guns {
            if let Inside::Left(loaded) = inside {
                keeping::make_safe(&mut self.pack, kinds, gun, &loaded);
            }
        }
        self.pack
    }

    /// The guns in their hands with what is in them, and how many shells lie there.
    #[cfg(test)]
    pub fn holds(&self, hands: &Hands) -> (Vec<(Id, Loaded)>, usize) {
        let guns = (0u8..).zip(&self.weapons);
        let guns = guns.filter_map(|(place, gun)| Some((gun.as_ref()?.0, hands.loaded(place)?)));
        (guns.collect(), self.shells.len())
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::character::Stats;
    use backup_sim::level::rooms::test_room;
    use backup_sim::player::Mode;
    use backup_sim::protocol::Command;
    use backup_sim::raid::Raid;
    use backup_sim::stash::Grid;

    use super::*;
    use crate::online::book;

    /// Somebody who has nothing but an SMG9.
    fn with_an_smg() -> Locker {
        let mut pack = Locker::unsaved().unwrap();
        pack.stash = Stash::new(ROOM);
        let (stash, catalogue) = (&mut pack.stash, &pack.catalogue);
        let kind = "placeholder:smg9";
        let place = Place::Worn(Slot::FirstWeapon);
        let gun = stash.add(catalogue.new_item(kind), place, catalogue);
        let gun = gun.unwrap();
        placeholders::fit_usual(stash, gun, catalogue).unwrap();
        pack
    }

    fn raid(pack: &Locker) -> Raid {
        let loadout = book::loadout(pack, Stats::default()).unwrap();
        Raid::new(test_room(1), 1, &loadout)
    }

    /// Press something once the gun is out.
    fn press(raid: &mut Raid, command: Command) {
        for step in 0..300 {
            raid.step(&if step == 100 {
                command
            } else {
                Command::default()
            });
        }
    }

    fn home(carrier: Carrier, raid: &Raid) -> Locker {
        let player = &raid.state().players[0];
        let (hands, health) = (&player.hands, &player.health);
        carrier.home(&Kinds::load().unwrap(), hands, health, &mut Insides::new())
    }

    #[test]
    fn a_gun_is_set_as_it_was_left() {
        let mut pack = with_an_smg();
        let mut modes = Vec::new();
        for _ in 0..4 {
            let mut raid = raid(&pack);
            modes.push(raid.state().players[0].hands.mode().unwrap());
            let mode = true;
            let command = Command {
                mode,
                ..Command::default()
            };
            press(&mut raid, command);
            pack = home(Carrier::new(pack, Looks::default()), &raid);
        }
        // Whoever left it on safe finds it ready to fire.
        assert_eq!(modes, [Mode::Semi, Mode::Auto, Mode::Semi, Mode::Auto]);
    }

    #[test]
    fn a_stock_stays_as_it_was_folded_in_the_hands_or_in_the_inventory() {
        let pack = with_an_smg();
        let gun = pack.worn(Slot::FirstWeapon).unwrap();
        let mut raid = raid(&pack);
        let mut carrier = Carrier::new(pack, Looks::default());
        let fold = true;
        let command = Command {
            fold,
            ..Command::default()
        };
        press(&mut raid, command);
        let kinds = Kinds::load().unwrap();
        let player = &raid.state().players[0];
        assert!(player.hands.is_flipped());
        let is_flipped = |pack: &Locker| pack.stash.get(gun).unwrap().item.is_flipped();
        carrier.count(&kinds, &player.hands, &player.health);
        assert!(is_flipped(&carrier.pack), "folded in the hands");
        // Opened in the inventory: the hands do not fold it again.
        let (stash, catalogue) = (&mut carrier.pack.stash, &carrier.pack.catalogue);
        stash.flip(gun, catalogue).unwrap();
        carrier.count(&kinds, &player.hands, &player.health);
        assert!(!is_flipped(&carrier.pack));
        assert!(carrier.has_changed(), "and they hear of it");
        assert!(!is_flipped(&home(carrier, &raid)));
    }

    #[test]
    fn shells_wait_in_the_hands_until_there_is_room() {
        let kinds = Kinds::load().unwrap();
        let mut carrier = Carrier::new(with_an_smg(), Looks::default());
        let slug = kinds.rounds.iter().find(|(_, kind)| kind.contains("slug"));
        let slug = *slug.unwrap().0 as u8;
        carrier.shells = vec![slug, slug];
        carrier.lay_down_shells(&kinds);
        assert_eq!(carrier.shells.len(), 2, "no pocket, no backpack");
        carrier.open = Some(Where::Floor(0));
        carrier.lay_down_shells(&kinds);
        assert!(carrier.shells.is_empty() && carrier.has_restocked);
        let mut there = carrier.pack.stash.things();
        let is_there = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash);
        assert!(there.any(|(_, p)| is_there(p.place) && p.item.count == 2));
    }
}
