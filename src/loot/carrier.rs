//! What one player has with them. The rules only know numbers of it, and are told when those change.

use std::collections::BTreeSet;

use anyhow::Result;
use backup_sim::player::{Loaded, Player, Weapon};
use backup_sim::protocol::Change;
use backup_sim::stash::{Id, Place, Slot, Stash};
use backup_sim::utils::vec3::Vec3;

use super::pile::Where;
use crate::content::appearance::Appearance;
use crate::content::kit::Gun;
use crate::content::looks::Looks;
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
    /// The launcher under it.
    pub under: Option<Weapon>,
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

    /// Whatever guns they have with them are ready to fire, as those in their hands are.
    pub fn make_ready(&mut self) {
        let Locker {
            stash, catalogue, ..
        } = &mut self.pack;
        let guns: Vec<Id> = stash.things().map(|(id, _)| id).collect();
        for gun in guns {
            stash.make_ready(gun, catalogue);
        }
    }

    /// Write down what they have fired and loaded, and what their armour has taken since. While
    /// something is open, what was worn before still protects, and is hit.
    pub fn count(&mut self, kinds: &Kinds, player: &Player) {
        let hands = &player.hands;
        let before = self.open.is_some().then(|| self.pack.stash.clone());
        self.write_down(kinds, player);
        // What came out of a gun when none went in, or a smaller one, lies in the hands until there is
        // room for it.
        if hands.doing().is_none() {
            self.has_restocked |= keeping::take_in(&mut self.pack, kinds, hands).0;
        }
        self.is_stale |= before.is_some_and(|before| before != self.pack.stash);
    }

    fn write_down(&mut self, kinds: &Kinds, player: &Player) {
        let (hands, health) = (&player.hands, &player.health);
        keeping::count_grenades(&mut self.pack, &player.grenades);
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
    pub fn settle(&mut self) -> Result<Rearmed> {
        let now = weapons(&self.pack);
        let mut changed = Vec::new();
        for (place, (before, now)) in (0u8..).zip(self.weapons.iter().zip(&now)) {
            if before == now {
                continue;
            }
            let armed = now.as_ref().map(|(id, gun)| {
                let weapon = gun.rules()?;
                let loaded = self.pack.loaded(*id, &weapon)?;
                self.flips[usize::from(place)] = loaded.dials()[2] != 0;
                let gun = gun.clone();
                anyhow::Ok(Armed {
                    under: gun.under()?,
                    gun,
                    weapon,
                    loaded,
                })
            });
            changed.push((place, armed.transpose()?));
        }
        self.weapons = now;
        self.guards = self.pack.guards();
        Ok(changed)
    }

    /// What guns can be loaded with, from the backpack and pockets, and what is in the weapons that the
    /// rules know of, wherever those are now.
    pub fn restock(&self) -> Result<Change> {
        let Stock { magazines, shells } = self.pack.stock()?;
        let (mut inside, mut chambers) = ([None; 2], [None; 2]);
        for (place, weapon) in self.weapons.iter().enumerate() {
            let Some((id, gun)) = weapon else { continue };
            let tube = self.pack.tube_in(*id, &gun.rules()?)?;
            inside[place] = tube.or(self.pack.magazine_in(*id)?);
            chambers[place] = self.pack.chamber_of(*id)?;
        }
        Ok(Change::Restock {
            magazines,
            shells,
            inside,
            chambers,
        })
    }

    /// The grenades that they have within reach.
    pub fn grenades(&self) -> Change {
        Change::Grenades(self.pack.grenades())
    }

    /// What everything that they have with them weighs.
    pub fn burden(&self) -> Change {
        Change::Burden(self.pack.grams())
    }

    /// They are out of the raid without their things: only what is secured is left with them.
    pub fn lose(&mut self) {
        self.is_dead = true;
        self.pack.stash = self.pack.lost().stash;
        self.weapons = [None, None];
        self.guards.clear();
    }

    /// Everything that somebody dead had. Only what is secured is left with them.
    pub fn fall(&mut self, kinds: &Kinds, player: &Player) -> Result<Fallen> {
        let (hands, health) = (&player.hands, &player.health);
        keeping::count_grenades(&mut self.pack, &player.grenades);
        self.pack.wear_down(&self.pack.guards(), health);
        let guns = (&mut self.weapons, &mut self.flips);
        keeping::count(&mut self.pack, kinds, guns, hands);
        self.is_dead = true;
        let next = self.pack.stash.next();
        let mut had = std::mem::replace(&mut self.pack.stash, Stash::numbered(ROOM, next));
        let kept = had.take_kept();
        let packed = had
            .things()
            .filter(|(_, packed)| matches!(packed.place, Place::Tiles { .. }));
        let packed = packed.map(|(id, _)| id).collect();
        let catalogue = &self.pack.catalogue;
        let (mut all, worn) = had.spread_out(ROOM, catalogue);
        // What was in their hands just then.
        let loose = hands.magazines().iter().filter(|m| m.id.is_none());
        let magazines = loose.filter_map(|magazine| kinds.item(magazine));
        for item in magazines {
            all.add_below(&item, catalogue);
        }
        self.pack.stash = Stash::restored(ROOM, kept, all.next());
        self.weapons = [None, None];
        self.guards.clear();
        Ok(Fallen {
            things: all,
            worn,
            packed,
        })
    }

    /// Everything that they have, to take home. The guns are made safe: what was ready to fire goes back
    /// to the others in there if those have room for it. A magazine that they still have in their hands, without room for it, goes back into
    /// its gun, and the smaller one that is in there into a pocket.
    pub fn home(mut self, kinds: &Kinds, player: &Player) -> Locker {
        let hands = &player.hands;
        self.write_down(kinds, player);
        let (_, left) = keeping::take_in(&mut self.pack, kinds, hands);
        for item in left {
            if !keeping::put_back(&mut self.pack, &item) {
                tracing::warn!(event = events::NO_ROOM, kind = item.kind);
            }
        }
        let Locker {
            stash, catalogue, ..
        } = &mut self.pack;
        let guns: Vec<Id> = stash.things().map(|(id, _)| id).collect();
        for gun in guns {
            stash.make_safe(gun, catalogue);
        }
        self.pack
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::character::Stats;
    use backup_sim::level::rooms::test_room;
    use backup_sim::player::Mode;
    use backup_sim::protocol::Command;
    use backup_sim::raid::Raid;

    use super::*;
    use crate::content::placeholders;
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
        carrier.home(&Kinds::load().unwrap(), player)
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

    /// It has no room for more than the one in its barrel. Rounds went into it one after the other, and
    /// were gone.
    #[test]
    fn a_launcher_without_a_tube_takes_one_round_and_keeps_it() {
        let pack = crate::loot::tests::pack("mn40gl", &["40mm_he", "40mm_he"]);
        let loose = |pack: &Locker| -> u16 {
            let things = pack.stash.things().map(|(_, packed)| &packed.item);
            let things = things.filter(|item| item.kind == "placeholder:40mm_he");
            things.map(|item| item.count.max(1)).sum()
        };
        let before = loose(&pack);
        let mut raid = raid(&pack);
        assert!(!raid.state().players[0].hands.loaded(0).unwrap().chambered);
        let reload = Command {
            reload: true,
            ..Command::default()
        };
        for _ in 0..3 {
            press(&mut raid, reload);
            assert!(raid.state().players[0].hands.loaded(0).unwrap().chambered);
        }
        let pack = home(Carrier::new(pack, Looks::default()), &raid);
        let gun = pack.stash.get(pack.worn(Slot::FirstWeapon).unwrap());
        let ready = gun.unwrap().item.chamber.as_deref();
        assert_eq!(ready, Some("placeholder:40mm_he"));
        assert_eq!(loose(&pack), before - 1);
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
        carrier.count(&kinds, player);
        assert!(is_flipped(&carrier.pack), "folded in the hands");
        // Opened in the inventory: the hands do not fold it again.
        let (stash, catalogue) = (&mut carrier.pack.stash, &carrier.pack.catalogue);
        stash.flip(gun, catalogue).unwrap();
        carrier.count(&kinds, player);
        assert!(!is_flipped(&carrier.pack));
        assert!(carrier.has_changed(), "and they hear of it");
        assert!(!is_flipped(&home(carrier, &raid)));
    }
}
