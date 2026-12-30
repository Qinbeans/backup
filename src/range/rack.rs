//! What the player owns, to choose from on the range: a copy, that is written nowhere. Rounds are
//! free there.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use backup_sim::character::Stats;
use backup_sim::player::{
    Begins, Hands, KINDS, Loaded, Loading, Loadout, Magazine, Magazines, Weapon,
};
use backup_sim::protocol::Change;
use backup_sim::stash::Id;
use beam::{Manager, Scene};

use crate::content::kit::{Gun, Kit};
use crate::content::pack;
use crate::content::placeholders::{self, Loads, looks};
use crate::menus::input::Input;
use crate::menus::stash::{Drag, SPARE, View, Words};
use crate::stage::Stage;
use crate::storage::keeping::WEAPONS;
use crate::storage::stash::Locker;

/// So many full magazines lie ready for each gun, and so many loose rounds.
const SPARES: u32 = 3;
const LOOSE: u16 = 60;
const TITLE_AT: (f32, f32) = (14.0, 34.0);
const NAME_AT: (f32, f32) = (160.0, 34.0);

/// A gun in the hands, and what is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Armed {
    pub gun: Gun,
    pub weapon: Weapon,
    pub loaded: Loaded,
    /// The launcher under it.
    pub under: Option<Weapon>,
}

pub struct Rack {
    copy: Locker,
    stats: Stats,
    drag: Drag,
    view: Option<View>,
    is_open: bool,
    has_changed: bool,
    /// The kind of round that was chosen for a gun.
    rounds: BTreeMap<Id, u8>,
    /// What the hands were given last.
    armed: [Option<Armed>; 2],
}

impl Rack {
    /// `copy` has to be one that is [kept nowhere](Locker::to_try).
    pub fn new(copy: Locker, stats: Stats) -> Result<Self> {
        let mut rack = Self {
            // Whatever comes in here is not written, even if somebody forgets that.
            copy: copy.to_try(),
            stats,
            drag: Drag::to_try(0),
            view: None,
            is_open: false,
            has_changed: false,
            rounds: BTreeMap::new(),
            armed: [None, None],
        };
        rack.armed = rack.worn()?;
        Ok(rack)
    }

    pub fn init(&mut self, scene: &Scene, stage: &Stage) -> Result<()> {
        // Parts come off the guns, and each is a thing then.
        let more = SPARE + self.copy.stash.things().count();
        self.view = Some(View::new("rack", scene, stage, &self.copy, more)?);
        Ok(())
    }

    /// What is worn at a place of the hands, full of what was chosen for it.
    fn arm(&self, place: usize) -> Result<Option<Armed>> {
        let Some(id) = self.copy.worn(WEAPONS[place]) else {
            return Ok(None);
        };
        let gun = self.copy.gun(id).context("this is not a gun")?;
        let weapon = gun.rules()?;
        // Its own magazine, if it has one that fits, or else the usual.
        let own = self.copy.magazine_in(id)?;
        let own = own.filter(|own| own.kind == weapon.magazine.kind);
        let own = own.unwrap_or(weapon.magazine);
        let wanted = self.rounds.get(&id).copied().unwrap_or(own.round);
        let round = [wanted, own.round, weapon.magazine.round]
            .into_iter()
            .find(|round| weapon.fires(*round));
        // One kind of round for all of it, whatever is mixed in there.
        let magazine = full(own, round.unwrap_or(weapon.magazine.round));
        let magazine = Magazine {
            id: None,
            ..magazine
        };
        let dials = self.copy.stash.get(id).map(|packed| packed.item.dials);
        let loaded = Loaded::with(magazine).dialled(dials.unwrap_or_default(), &weapon);
        Ok(Some(Armed {
            under: gun.under()?,
            gun,
            weapon,
            loaded,
        }))
    }

    fn worn(&self) -> Result<[Option<Armed>; 2]> {
        Ok([self.arm(0)?, self.arm(1)?])
    }

    pub fn kit(&self) -> Kit {
        self.copy.kit()
    }

    /// What the rules begin with.
    pub fn loadout(&self) -> Result<Loadout> {
        let each = self.armed.each_ref();
        let (magazines, shells) = self.stock();
        Ok(Loadout {
            weapons: each.map(|armed| Some(armed.as_ref()?.weapon)),
            begins: each.map(|armed| {
                let loaded = armed.as_ref().map(|armed| armed.loaded);
                Begins::With(loaded.and_then(|loaded| loaded.magazine))
            }),
            dials: each.map(|armed| armed.as_ref().map_or([0; 3], |armed| armed.loaded.dials())),
            magazines: Magazines::new(magazines),
            shells,
            stats: self.stats,
            grams: self.copy.grams(),
            ..self.kit().rules()?
        })
    }

    /// What the guns can be loaded with again: more of what is in them.
    fn stock(&self) -> (Vec<Magazine>, [u16; KINDS]) {
        let (mut magazines, mut shells) = (Vec::new(), [0; KINDS]);
        for armed in self.armed.iter().flatten() {
            let Some(magazine) = armed.loaded.magazine else {
                continue;
            };
            match armed.weapon.loading {
                Loading::Magazines { .. } => {
                    let first = magazines.len() as u32;
                    magazines.extend((0..SPARES).map(|i| Magazine {
                        id: Some(first + i),
                        ..full(magazine, magazine.round)
                    }));
                }
                Loading::Shells { .. } => {
                    if let Some(count) = shells.get_mut(usize::from(magazine.round)) {
                        *count = LOOSE;
                    }
                }
            }
        }
        (magazines, shells)
    }

    /// Lay new rounds beside the guns if any of them were used, and nobody is just loading.
    pub fn refill(&self, hands: &Hands) -> Option<Change> {
        if hands.doing().is_some() {
            return None;
        }
        let (magazines, shells) = self.stock();
        let has = |wanted: &Magazine| hands.magazines().iter().any(|one| one == *wanted);
        let mut kinds = (0u8..).zip(&shells);
        let is_full =
            magazines.iter().all(has) && kinds.all(|(kind, count)| hands.shells(kind) == *count);
        (!is_full).then(|| Change::Restock {
            magazines,
            shells,
            // What is in them stays as it is.
            inside: [0, 1].map(|place| hands.loaded(place)?.magazine),
            chambers: [0, 1].map(|place| hands.loaded(place)?.ready()),
        })
    }

    /// What is in the hands from now on, where that is something else than before.
    fn rearm(&mut self) -> Result<Vec<(u8, Option<Armed>)>> {
        let now = self.worn()?;
        let both = (0u8..).zip(self.armed.iter().zip(&now));
        let changed = both.filter(|(_, (before, now))| before != now);
        let changed = changed.map(|(place, (_, now))| (place, now.clone()));
        let changed = changed.collect();
        self.armed = now;
        Ok(changed)
    }

    /// What all of it weighs.
    pub fn grams(&self) -> u32 {
        self.copy.grams()
    }

    /// The gun at a place, and what it fires, to tell it from others.
    pub fn label(&self, place: u8) -> Option<String> {
        let armed = self.armed.get(usize::from(place))?.as_ref()?;
        let id = self.copy.worn(*WEAPONS.get(usize::from(place))?)?;
        let name = looks(&self.copy.stash.get(id)?.item.kind).name;
        let round = armed.loaded.magazine?.round;
        Some(format!("{name}, {}", named(round)?))
    }

    /// The kinds of round that go into the gun at a place, with the one that it fires now first.
    pub fn choices(&self, place: u8) -> Vec<(u8, &'static str)> {
        let Some(Some(armed)) = self.armed.get(usize::from(place)) else {
            return Vec::new();
        };
        let now = armed.loaded.magazine.map(|magazine| magazine.round);
        let kinds = (0..KINDS as u8).filter(|kind| armed.weapon.fires(*kind));
        let mut kinds: Vec<_> = kinds
            .filter_map(|kind| Some((kind, named(kind)?)))
            .collect();
        kinds.sort_by_key(|(kind, _)| Some(*kind) != now);
        kinds
    }

    /// Fire this kind from now on, with the gun at a place.
    pub fn choose(&mut self, place: u8, round: u8) -> Result<Vec<(u8, Option<Armed>)>> {
        let slot = WEAPONS.get(usize::from(place));
        if let Some(id) = slot.and_then(|slot| self.copy.worn(*slot)) {
            self.rounds.insert(id, round);
        }
        self.rearm()
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Whether a gun is seen so large that it covers everything else.
    pub fn covers_all(&self) -> bool {
        self.drag.covers_all()
    }

    pub fn open(&mut self) {
        (self.is_open, self.has_changed) = (true, true);
    }

    /// Put it away, and take what is worn now.
    pub fn close(&mut self) -> Result<Vec<(u8, Option<Armed>)>> {
        self.is_open = false;
        self.drag = Drag::to_try(self.drag.top);
        if let Some(view) = &mut self.view {
            view.clear();
        }
        self.rearm()
    }

    /// Move guns and parts around. Returns whether it is to be put away.
    pub fn update(&mut self, input: &Input, delta: f32) -> bool {
        if input.back && self.drag.close() {
            return false;
        }
        if input.back || input.inventory {
            return true;
        }
        self.has_changed |= self.drag.go_on(input, &mut self.copy, delta);
        false
    }

    /// Make pictures of what is new.
    pub fn keep_up(&mut self, manager: &Manager) -> Result<()> {
        match &mut self.view {
            Some(view) if std::mem::take(&mut self.has_changed) => {
                view.refresh(&self.copy, manager)
            }
            _ => Ok(()),
        }
    }

    /// Returns the words that go with it.
    pub fn show(&mut self, pointer: (f32, f32), width: f32) -> Vec<Words> {
        let Some(view) = &mut self.view else {
            return Vec::new();
        };
        let mut words = view.show(&self.copy, &self.drag, pointer, width);
        if self.drag.covers_all() {
            return words;
        }
        let (stash, catalogue) = (&self.copy.stash, &self.copy.catalogue);
        let held = self.drag.held.map(|held| held.id);
        let named = held.or_else(|| self.drag.under(pointer, stash, catalogue));
        let name = named.and_then(|id| Some(self.copy.named(&stash.get(id)?.item)));
        words.push(Words::plain("A copy: nothing is lost", TITLE_AT));
        let name = name.as_deref().unwrap_or("[Inventory]  Done");
        words.push(Words::plain(name, NAME_AT));
        view.show_details(&self.copy, &self.drag, pointer, width, &mut words);
        words
    }
}

fn full(magazine: Magazine, round: u8) -> Magazine {
    magazine.filled(std::iter::repeat_n(round, usize::from(magazine.holds)))
}

/// What a kind of round is called.
fn named(round: u8) -> Option<&'static str> {
    let id = pack::numbered("ammo", round).ok()?;
    let mut all = placeholders::loading();
    let is_it = |loads: Loads| matches!(loads, Loads::Rounds(round) if round == id);
    all.find(|(_, loads)| is_it(*loads))
        .map(|(kind, _)| looks(kind).name)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use backup_sim::level::rooms::test_room;
    use backup_sim::protocol::{Command, Commands, Event};
    use backup_sim::raid::{Flight, Raid, ZERO};
    use backup_sim::stash::{Grid, Place, Stash};
    use backup_sim::utils::angle::Turn;
    use backup_sim::utils::vec3::Vec3;

    use super::super::lane;
    use super::*;

    fn commands(command: Command) -> Commands {
        let mut all = Commands::default();
        all[0] = Some(command);
        all
    }

    fn guns() -> Vec<&'static str> {
        let names = pack::names("weapons").unwrap();
        let guns = names
            .iter()
            .filter_map(|name| placeholders::kind(name).ok());
        let guns: Vec<_> = guns.filter(|kind| placeholders::is_gun(kind)).collect();
        assert!(guns.len() > 5);
        guns
    }

    /// On its way to the furthest target the slowest round rises the most.
    #[test]
    fn no_round_meets_the_ceiling_on_its_way_to_the_end() {
        let range = pack::Range::load().unwrap();
        let level = lane::level(&range.boards, &range.rails());
        let eye = level.spawn + Vec3::new(0.0, 1.62, 0.0);
        let far = 300.0;
        let mut worst = (0.0, None);
        for kind in guns() {
            let mut rack = Rack::new(with_gun(kind), Stats::default()).unwrap();
            for (round, name) in rack.choices(0) {
                rack.choose(0, round).unwrap();
                let shot = rack.armed[0].as_ref().unwrap().weapon.round(round);
                let flight = Flight {
                    speed: shot.speed,
                    slows: shot.slows,
                };
                // At the chest of somebody down there.
                let up = (lane::GROUND + 1.3 - eye.y - flight.above_line(ZERO, far)) / far;
                for away in 1..300u16 {
                    let away = f32::from(away);
                    // One that strays goes further up.
                    let strays = away * 0.003;
                    let high = up * away + flight.above_line(ZERO, away) + strays;
                    let at = eye + Vec3::new(away, high, 0.0);
                    assert!(!level.block_at(at).is_solid(), "{kind}, {name}: {away}");
                }
                if up > worst.0 {
                    worst = (up, Some(rack.loadout().unwrap()));
                }
            }
        }
        // And that one for real, by the rules.
        let (up, loadout) = worst;
        let loadout = loadout.unwrap();
        let mut raid = Raid::new(level, 1, &loadout);
        let mut landed = Vec::new();
        for step in 0..400u32 {
            let command = Command {
                yaw: Turn::from_degrees(90.0),
                pitch: Turn::from_degrees(up.atan().to_degrees()),
                aiming: true,
                fire: step == 120,
                ..Command::default()
            };
            for told in raid.step_all(&commands(command)) {
                if let Event::Struck { hit } = told.event {
                    landed.push(hit.at.x - eye.x);
                }
            }
        }
        assert!(!landed.is_empty() && landed.iter().all(|far| *far > 285.0));
    }

    /// Somebody who has nothing but this gun, with what it comes with.
    fn with_gun(kind: &str) -> Locker {
        let mut locker = Locker::unsaved().unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        *stash = Stash::new(stash.room(Grid::Stash, catalogue));
        let place = Place::Worn(WEAPONS[0]);
        let id = stash.add(catalogue.new_item(kind), place, catalogue);
        placeholders::fit_usual(stash, id.unwrap(), catalogue).unwrap();
        locker
    }

    /// Let it fire and load again and again, as it is done on the range.
    fn shoot(raid: &mut Raid, rack: &Rack, steps: u32) -> u32 {
        let mut fired = 0;
        for step in 0..steps {
            let command = Command {
                fire: step % 12 == 0,
                reload: step % 240 > 230,
                ..Command::default()
            };
            let told = raid.step_all(&commands(command));
            fired += told
                .iter()
                .filter(|told| matches!(told.event, Event::Fired { .. }))
                .count() as u32;
            if let Some(change) = rack.refill(&raid.state().players[0u8].hands) {
                raid.change(0, &change);
            }
        }
        fired
    }

    #[test]
    fn rounds_never_run_out_and_every_kind_that_fits_can_be_had() {
        for kind in guns() {
            let copy = with_gun(kind);
            let mut rack = Rack::new(copy, Stats::default()).unwrap();
            let choices = rack.choices(0);
            assert!(!choices.is_empty(), "{kind}");
            for (round, name) in choices {
                rack.choose(0, round).unwrap();
                assert_eq!(rack.choices(0)[0], (round, name), "{kind}");
                assert!(rack.label(0).unwrap().ends_with(name), "{kind}");
                let loadout = rack.loadout().unwrap();
                let mut raid = Raid::new(test_room(1), 1, &loadout);
                let armed = rack.armed[0].as_ref().unwrap();
                let fired = shoot(&mut raid, &rack, 1500);
                let holds = u32::from(armed.weapon.magazine.holds);
                if armed.weapon.is_whole {
                    assert!(fired > holds.min(20), "{kind} fires {name}: {fired}");
                }
                let hands = raid.state().players[0u8].hands;
                let inside = hands.loaded(0).unwrap().magazine;
                assert!(inside.is_none_or(|inside| inside.round == round), "{kind}");
            }
        }
    }

    #[test]
    fn whatever_is_done_there_the_save_stays_as_it_is() {
        let folder = std::env::temp_dir().join(format!("backup-range-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("stash.json");
        let first = Locker::at(path.clone()).unwrap();
        first.save();
        let before = fs::read(&path).unwrap();
        // Not even one that knows where it is kept is written by it.
        let own = Locker::at(path.clone()).unwrap();
        let mut rack = Rack::new(own.clone(), Stats::default()).unwrap();
        let mut raid = Raid::new(test_room(1), 1, &rack.loadout().unwrap());
        assert!(shoot(&mut raid, &rack, 600) > 0);
        rack.open();
        // Every part comes off, and then the gun is gone too.
        let gun = rack.copy.worn(WEAPONS[0]).unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut rack.copy;
        let parts: Vec<Id> = stash.fitted(gun).map(|(_, id, _)| id).collect();
        for part in parts {
            let _ = stash.lay_down(part, Grid::Stash, catalogue);
        }
        let changed = rack.close().unwrap();
        assert_eq!(changed.len(), 1, "the hands get what is left of it");
        rack.copy.save();
        let Locker {
            stash, catalogue, ..
        } = &mut rack.copy;
        stash.throw_away(gun, catalogue).unwrap();
        assert_eq!(rack.close().unwrap(), [(0, None)]);
        rack.copy.save();
        drop(rack);
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(
            fs::read_dir(&folder).unwrap().count(),
            1,
            "nothing beside it"
        );
        let again = Locker::at(path).unwrap();
        assert!(again.stash.things().eq(own.stash.things()));
        fs::remove_dir_all(folder).unwrap();
    }
}
