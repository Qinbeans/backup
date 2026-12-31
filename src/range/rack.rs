//! What the player owns, to choose from on the range: a copy, that is written nowhere. Rounds are
//! free there.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use backup_sim::character::Stats;
use backup_sim::explosives::{GRENADES, Grenades};
use backup_sim::player::{
    Begins, Hands, KINDS, Loaded, Loading, Loadout, Magazine, Magazines, Weapon,
};
use backup_sim::protocol::Change;
use backup_sim::stash::{Catalogue, Id, Stash};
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
/// And so many grenades of every kind.
const THROWN: u8 = 9;
/// These are there to be tried by whoever owns none of them.
const LENT: [&str; 4] = [
    "placeholder:mkgl",
    "placeholder:mn40gl",
    "placeholder:mn40gl_rail",
    "placeholder:c11",
];
const TITLE_AT: (f32, f32) = (14.0, 34.0);
const NAME_AT: (f32, f32) = (153.0, 34.0);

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
        // Whatever comes in here is not written, even if somebody forgets that.
        let mut copy = copy.to_try();
        lend(&mut copy.stash, &copy.catalogue)?;
        let mut rack = Self {
            copy,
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
        // A drum or a single barrel is full to the last round.
        let loaded = match weapon.has_drum() {
            true => Loaded::left(&weapon, Some(magazine), Some(magazine.round)),
            false => Loaded::with(magazine),
        };
        let loaded = loaded.dialled(dials.unwrap_or_default(), &weapon);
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
                let Some(Armed { weapon, loaded, .. }) = armed else {
                    return Begins::With(None);
                };
                match loaded.ready().filter(|_| weapon.has_drum()) {
                    Some(round) => Begins::Ready(loaded.magazine, round),
                    None => Begins::With(loaded.magazine),
                }
            }),
            dials: each.map(|armed| armed.as_ref().map_or([0; 3], |armed| armed.loaded.dials())),
            magazines: Magazines::new(magazines),
            shells,
            stats: self.stats,
            grams: self.copy.grams(),
            grenades: placeholders::grenades_of([THROWN; GRENADES])?,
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
        // Whatever goes into a launcher under a gun lies there too.
        for under in self.armed.iter().flatten().filter_map(|armed| armed.under) {
            let fired = (0u8..)
                .zip(&mut shells)
                .filter(|(kind, _)| under.fires(*kind));
            fired.for_each(|(_, count)| *count = LOOSE);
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

    /// Lay new grenades there if any was thrown, and none is in the hand.
    pub fn more_grenades(&self, grenades: &Grenades) -> Option<Change> {
        let is_full = grenades.all() == [THROWN; GRENADES];
        (!is_full && grenades.throwing().is_none()).then_some(Change::Grenades([THROWN; GRENADES]))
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
        let named = held.or_else(|| self.drag.meant(pointer, stash, catalogue));
        let name = named.and_then(|id| Some(self.copy.named(&stash.get(id)?.item)));
        words.push(Words::plain("A copy: nothing is lost", TITLE_AT));
        let name = name.as_deref().unwrap_or("[Inventory]  Done");
        words.push(Words::plain(name, NAME_AT));
        view.show_details(&self.copy, &self.drag, pointer, width, &mut words);
        words
    }
}

/// Put what is lent below everything else in the stash.
fn lend(stash: &mut Stash, catalogue: &Catalogue) -> Result<()> {
    for kind in LENT {
        if stash.things().any(|(_, packed)| packed.item.kind == kind) {
            continue;
        }
        let Some(id) = stash.add_below(&catalogue.new_item(kind), catalogue) else {
            continue;
        };
        if placeholders::is_gun(kind) {
            placeholders::fit_usual(stash, id, catalogue)?;
        }
    }
    Ok(())
}

fn full(magazine: Magazine, round: u8) -> Magazine {
    Magazine {
        // Even if there is only room before the barrel.
        round,
        ..magazine.filled(std::iter::repeat_n(round, usize::from(magazine.holds)))
    }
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
    use backup_sim::stash::{Grid, Place, Slot, Stash};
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
                // What bursts flies slowly, and is for the nearer ones.
                let far: f32 = if shot.speed <= 250 { 100.0 } else { 300.0 };
                // At the chest of somebody down there.
                let up = (lane::GROUND + 1.3 - eye.y - flight.above_line(ZERO, far)) / far;
                for away in 1..far as u16 {
                    let away = f32::from(away);
                    // One that strays goes further up.
                    let strays = away * 0.003;
                    let high = up * away + flight.above_line(ZERO, away) + strays;
                    let at = eye + Vec3::new(away, high, 0.0);
                    assert!(!level.block_at(at).is_solid(), "{kind}, {name}: {away}");
                }
                if far > 200.0 && up > worst.0 {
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
                // Some take seconds for each round.
                fire: step % 12 == 0 && step % 480 < 200,
                reload: step % 480 > 230 && step % 480 < 240,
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
                let fired = shoot(&mut raid, &rack, 1900);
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

    /// They lie there for whoever owns none, and there are always as many as before.
    #[test]
    fn all_grenades_and_launchers_can_be_tried_without_end() {
        let mut rack = Rack::new(with_gun("placeholder:mk4"), Stats::default()).unwrap();
        for kind in LENT {
            let own = rack
                .copy
                .stash
                .things()
                .map(|(_, packed)| &packed.item.kind);
            assert_eq!(own.filter(|own| *own == kind).count(), 1, "{kind}");
        }
        let mut raid = Raid::new(test_room(1), 1, &rack.loadout().unwrap());
        let well = raid.state().players[0u8];
        let (mut thrown, mut kinds) = (0, std::collections::BTreeSet::new());
        for step in 0..4000 {
            let command = Command {
                // The one before has gone off by then.
                throw: step % 400 < 80,
                choose: step % 400 == 140,
                ..Command::default()
            };
            for told in raid.step_all(&commands(command)) {
                if let Event::Thrown { kind, .. } = told.event {
                    thrown += 1;
                    kinds.insert(kind);
                }
            }
            // As on the range, where they hurt nobody who tries them.
            let mut now = raid.snapshot();
            now.players[0u8].health = well.health;
            now.players[0u8].injuries = well.injuries;
            raid.show(&now);
            if let Some(change) = rack.more_grenades(&raid.state().players[0u8].grenades) {
                raid.change(0, &change);
            }
        }
        assert_eq!(thrown, 10);
        assert_eq!(kinds.len(), placeholders::grenades().count());
        assert!(rack.close().unwrap().is_empty());
    }

    #[test]
    fn goggles_that_are_changed_there_are_the_ones_that_are_worn() {
        let mut rack = Rack::new(with_gun("placeholder:mk4"), Stats::default()).unwrap();
        assert_eq!(rack.kit().goggles, None);
        let place = Place::Worn(Slot::Helmet);
        let Locker {
            stash, catalogue, ..
        } = &mut rack.copy;
        let item = catalogue.new_item("placeholder:combat_helmet");
        let helmet = stash.add(item, place, catalogue).unwrap();
        for name in ["hoot_42", "hoot_15"] {
            let Locker {
                stash, catalogue, ..
            } = &mut rack.copy;
            let old = stash.fitted(helmet).map(|(_, id, _)| id).next();
            if let Some(old) = old {
                stash.throw_away(old, catalogue).unwrap();
            }
            let kind = format!("placeholder:{name}");
            placeholders::fit(stash, helmet, "goggles", &kind, catalogue).unwrap();
            assert!(rack.close().unwrap().is_empty(), "the guns are the same");
            assert!(rack.kit().goggles.unwrap().ends_with(name));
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
