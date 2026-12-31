//! What is different on the range, which is played like a raid and is none: the player only has a
//! copy of what they own, the targets are set up again, and what they are hit with is told.

use anyhow::Result;
use backup_sim::character::Stats;
use backup_sim::protocol::{Change, Event, Told};
use backup_sim::raid::Raid;
use beam::Manager;

use super::{Packed, Playing, Seen, Setup};
use crate::config::bindings::Action;
use crate::config::keys;
use crate::content::cast::Cast;
use crate::content::kit::Kit;
use crate::content::looks::Looks;
use crate::content::pack;
use crate::logging::events;
use crate::menus::input::Input;
use crate::menus::pages::Pages;
use crate::menus::screens::{Act, Row, Screen};
use crate::menus::stash::Words;
use crate::online::people::Raids;
use crate::range::{Armed, Rack, Range, Targets};
use crate::storage::stash::Locker;

/// What the hands hold from now on, by their places.
type Rearmed = Vec<(u8, Option<Armed>)>;

impl Setup {
    /// The range, with a copy of what the player owns, who looks like this.
    pub fn on_the_range(copy: Locker, looks: Looks) -> Self {
        Self {
            mode: "range",
            kit: Kit {
                looks,
                ..copy.kit()
            },
            range: Some(copy),
            ..Self::default()
        }
    }
}

/// The first part of getting it ready.
pub fn pack(copy: Locker, stats: Stats) -> Result<(Packed, Seen)> {
    let rack = Rack::new(copy, stats)?;
    let packed = Packed {
        loadout: rack.loadout()?,
        pack: None,
        begin: None,
        going: None,
        range: Some(pack::Range::load()?),
    };
    let seen = Seen {
        search: None,
        rack: Some(rack),
    };
    Ok((packed, seen))
}

/// Set up its targets.
pub fn fill(range: pack::Range, raid: &mut Raid) -> Result<((pack::Range, Targets), Cast)> {
    let cast = Targets::cast(&range)?;
    let targets = Targets::new(&range, &cast)?;
    targets.set_up(raid);
    Ok(((range, targets), cast))
}

/// The rows of a page that depend on the gun at this place of the hands.
pub fn fill_in(range: &Range, pages: &mut Pages, out: u8) {
    if pages.screen() != Screen::RangeRounds {
        return;
    }
    let choices = range.rack.choices(out);
    let rows = choices.iter().enumerate();
    let rows = rows.map(|(i, (_, name))| Row::Choice(name, Act::Round(i)));
    pages.offer(rows.chain([Row::Choice("Back", Act::Back)]).collect());
    pages.say(vec![match choices.first() {
        Some(_) => "They are free. The first is in the gun now".into(),
        None => "There is no gun in your hands".into(),
    }]);
}

pub fn closed(range: &Range) {
    let shots: u32 = range.notes.guns().map(|gun| gun.shots).sum();
    let guns = range.notes.guns().count();
    tracing::info!(event = events::RANGE_CLOSED, shots, guns);
}

impl Playing {
    /// Whether the player is needed elsewhere: their party has been called to a raid.
    pub(super) fn is_called(&self) -> bool {
        if self.range.is_none() {
            return false;
        }
        let online = self.stage.online();
        let Some(known) = online.people().map(|people| people.known()) else {
            return false;
        };
        let party = known.state.as_ref().and_then(|state| state.party.as_ref());
        let is_called = party.is_some_and(|party| party.raid.is_some());
        known.is_up && (is_called || matches!(known.raid, Raids::In(_)))
    }

    /// The targets stand again.
    pub(super) fn set_up(&mut self) {
        let (Some(range), Some(raid)) = (&mut self.range, self.raid.range()) else {
            return;
        };
        range.targets.set_up(raid);
        range.notes.begin_anew();
        // They do not get up, they are there.
        self.before.enemies = raid.state().enemies;
        tracing::debug!(event = events::TARGETS_SET_UP);
    }

    /// The keys that mean something else than in a raid. `presses` are those of a script: to set up,
    /// and to open the rack. Returns whether nothing else is to be done.
    pub(super) fn try_out(
        &mut self,
        delta: f32,
        manager: &Manager,
        [sets_up, opens]: [bool; 2],
    ) -> bool {
        let Some(range) = &mut self.range else {
            return false;
        };
        let bindings = self.stage.settings().keys;
        if range.rack.is_open() {
            let input = Input::read(manager, &bindings);
            self.pointer = input.pointer;
            let is_done = range.rack.update(&input, delta) || opens;
            let done = match is_done {
                true => range.rack.close(),
                false => range.rack.keep_up(manager).map(|()| Vec::new()),
            };
            match done {
                Ok(armed) => self.rearm(armed, manager),
                Err(error) => self.stage.fail(error),
            }
            if is_done {
                manager.set_mouse_captured(true);
                self.dress_anew(manager);
            }
            return true;
        }
        if opens || bindings.is_pressed(Action::Inventory, manager) {
            range.rack.open();
            self.weapons.let_go();
            manager.set_mouse_captured(false);
            return true;
        }
        if manager.is_key_pressed(keys::ESCAPE) {
            self.menu = Some(Pages::new(&[Screen::RangePaused]));
            self.weapons.let_go();
            self.show_pointer(manager);
            return true;
        }
        if sets_up || bindings.is_pressed(Action::Search, manager) {
            self.set_up();
        }
        false
    }

    /// Put on the gloves and goggles that are worn now, which may be others than one came with.
    fn dress_anew(&mut self, manager: &Manager) {
        let Some(kit) = self.range.as_ref().map(|range| range.rack.kit()) else {
            return;
        };
        if let Err(error) = self.dress(kit.gloves, kit.goggles, manager) {
            self.stage.fail(error);
        }
    }

    /// Fire this one of the kinds that go into the gun in the hands.
    pub(super) fn choose_round(&mut self, number: usize, manager: &Manager) {
        let out = self.player().hands.out();
        let Some(range) = &mut self.range else { return };
        let choices = range.rack.choices(out);
        let Some((round, name)) = choices.get(number) else {
            return;
        };
        tracing::info!(event = events::ROUND_CHOSEN, round = name);
        match range.rack.choose(out, *round) {
            Ok(armed) => self.rearm(armed, manager),
            Err(error) => return self.stage.fail(error),
        }
        self.menu = None;
        manager.set_mouse_captured(true);
    }

    /// Give the hands what is worn now.
    fn rearm(&mut self, armed: Rearmed, manager: &Manager) {
        for (place, armed) in armed {
            let Some(raid) = self.raid.range() else {
                return;
            };
            let carried = armed.as_ref().map(|one| (one.weapon, one.loaded));
            let under = armed.as_ref().and_then(|one| one.under);
            let change = Change::Carry {
                place,
                carried,
                under,
            };
            raid.change(self.me, &change);
            let gun = armed.as_ref().map(|one| &one.gun);
            if let Err(error) = self.carry(place, gun, manager) {
                return self.stage.fail(error);
            }
        }
        self.refill();
    }

    /// Nobody runs out of rounds there.
    fn refill(&mut self) {
        let (hands, grenades) = (self.player().hands, self.player().grenades);
        let (Some(range), Some(raid)) = (&mut self.range, self.raid.range()) else {
            return;
        };
        range.holds(hands.out());
        raid.change(self.me, &Change::Burden(range.rack.grams()));
        if let Some(change) = range.rack.refill(&hands) {
            raid.change(self.me, &change);
        }
        if let Some(change) = range.rack.more_grenades(&grenades) {
            raid.change(self.me, &change);
        }
    }

    /// Nobody is hurt there, not even by their own grenades: they are as they were before the step.
    pub(super) fn stay_well(&mut self, told: &mut Vec<Told>) {
        let Some(raid) = self.raid.range().filter(|_| self.range.is_some()) else {
            return;
        };
        let before = &self.before.players[self.me];
        let mut now = raid.snapshot();
        let player = &mut now.players[self.me];
        if player.health == before.health && player.injuries == before.injuries {
            return;
        }
        (player.health, player.injuries) = (before.health, before.injuries);
        raid.show(&now);
        told.retain(|told| {
            !matches!(
                told.event,
                Event::Hurt { .. } | Event::Hobbled { .. } | Event::Fell { .. }
            )
        });
    }

    /// After each step: see to the targets, and tell what became of them.
    pub(super) fn note(&mut self, told: &[Told]) {
        if self.range.is_none() {
            return;
        }
        let eye = self.player().eye();
        self.refill();
        let (Some(range), Some(raid)) = (&mut self.range, self.raid.range()) else {
            return;
        };
        let step = raid.state().step;
        for Told { event, .. } in told {
            match event {
                Event::Fired { .. } => range.notes.has_fired(),
                Event::Wounded { who, at, wound, .. } => {
                    range.is_hit(raid, *who, (eye, *at), wound);
                }
                Event::Struck { hit } => range.is_struck(step, eye, hit),
                _ => {}
            }
        }
        range.targets.step(raid);
    }

    /// What is written over the picture there. `is_open` is whether anything is.
    pub(super) fn said_on_range(&mut self, is_open: bool, width: f32) -> Vec<Words> {
        let Some(range) = &mut self.range else {
            return Vec::new();
        };
        let mut words = range.show(is_open);
        if range.rack.is_open() {
            words = range.rack.show(self.pointer, width);
        }
        let screen = self.menu.as_ref().map(Pages::screen);
        if screen == Some(Screen::RangeGuns) {
            words = range.compare();
        }
        words
    }
}
