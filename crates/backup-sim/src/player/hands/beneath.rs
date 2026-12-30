//! The launcher under a gun. It is a weapon of its own in the same hands: one key goes from the gun to it
//! and back. It holds one round, which it takes from the loose ones when a raid begins, and that is still
//! counted among those until it is fired.

use super::{Hands, KINDS, Loaded, Loading, Loadout, Weapon};
use crate::protocol::{Command, Event, Why};

/// How many weapons hands can have: the two that are carried, and what is under each of them.
pub(super) const PLACES: usize = 4;
/// Steps until one has a grip on the other trigger.
const REACHES: u16 = 16;

/// Where what is under this weapon is among them, and the other way round.
fn beside(place: u8) -> u8 {
    (place + 2) % PLACES as u8
}

impl Hands {
    /// The launchers as a raid begins, each with one of the loose rounds in it if there is any.
    pub(super) fn beneath(
        loadout: &Loadout,
        shells: &mut [u16; KINDS],
    ) -> [(Option<Weapon>, Loaded); 2] {
        loadout.under.map(|under| {
            let Some(weapon) = under else {
                return (None, Loaded::default());
            };
            let weapon =
                super::loaded_first(loadout.stats.handle(weapon), &loadout.magazines, shells);
            let mut loaded = Loaded::of(&weapon, None);
            loaded.magazine = Some(empty(&weapon));
            let kind = weapon.magazine.round;
            if let Some(own) = shells.get_mut(usize::from(kind)).filter(|own| **own > 0) {
                *own -= 1;
                loaded.chambered = true;
            }
            (Some(weapon), loaded)
        })
    }

    /// Whether the launcher under the gun is what they shoot with now.
    pub fn is_under(&self) -> bool {
        self.out >= 2
    }

    /// The same hands as they hold the gun, whichever of its triggers they are at. What is seen of the gun
    /// is about that and not about what is under it.
    pub fn on_the_gun(mut self) -> Self {
        self.out %= 2;
        self
    }

    /// Whether what they shoot with now is loaded round by round and has nothing to pump.
    pub fn has_drum(&self) -> bool {
        self.weapon(self.out)
            .is_some_and(|weapon| weapon.has_drum())
    }

    /// Whether there is one under the gun that is out.
    pub fn has_launcher(&self) -> bool {
        self.weapons[usize::from(self.out % 2 + 2)].is_some()
    }

    /// What is in it.
    pub fn beneath_loaded(&self) -> Option<Loaded> {
        let place = usize::from(self.out % 2 + 2);
        self.weapons[place].map(|_| self.loaded[place])
    }

    /// Go from the gun to what is under it, or back. Returns whether that was done.
    pub(super) fn reach_beneath(
        &mut self,
        command: &Command,
        before: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        if !command.under || before {
            return false;
        }
        let to = beside(self.out);
        if self.weapons[usize::from(to)].is_none() {
            events.push(Event::Refused {
                why: Why::NoLauncher,
            });
            return false;
        }
        self.break_off();
        self.swap(to);
        self.settling = REACHES;
        let is_under = self.is_under();
        events.push(Event::Beneath { is_under });
        true
    }

    /// From now on there is this under one of the two weapons. The round in the one before stays if it is
    /// the same.
    pub(super) fn hang(&mut self, place: usize, under: Option<Weapon>) {
        let i = place + 2;
        if self.weapons[i] == under {
            return;
        }
        let was_loaded = self.loaded[i].ready();
        self.loaded[i] = Loaded::default();
        if let Some(own) = was_loaded.and_then(|kind| self.shells.get_mut(usize::from(kind))) {
            *own = own.saturating_add(1);
        }
        self.weapons[i] = under;
        if let Some(weapon) = &under {
            self.loaded[i].magazine = Some(empty(weapon));
        }
        if usize::from(self.out) == i && under.is_none() {
            self.doing = None;
            self.swap(place as u8);
        }
    }

    /// These are all loose rounds that there are, with those that are in the launchers.
    pub(super) fn set_shells(&mut self, shells: [u16; KINDS]) {
        self.shells = shells;
        for loaded in &mut self.loaded[2..] {
            let Some(kind) = loaded.ready() else { continue };
            match self
                .shells
                .get_mut(usize::from(kind))
                .filter(|own| **own > 0)
            {
                Some(own) => *own -= 1,
                None => loaded.chambered = false,
            }
        }
    }

    /// Loose rounds of this kind, with one that is in a launcher under a gun.
    pub fn shells(&self, kind: u8) -> u16 {
        let beneath = self.loaded[2..].iter();
        let beneath = beneath
            .filter(|loaded| loaded.ready() == Some(kind))
            .count();
        self.loose(kind).saturating_add(beneath as u16)
    }

    /// Those that can still be loaded.
    pub(super) fn loose(&self, kind: u8) -> u16 {
        self.shells.get(usize::from(kind)).copied().unwrap_or(0)
    }
}

/// Its barrel without a round.
fn empty(weapon: &Weapon) -> super::Magazine {
    debug_assert!(matches!(weapon.loading, Loading::Shells { .. }));
    super::Magazine {
        rounds: 0,
        id: None,
        ..weapon.magazine
    }
}
