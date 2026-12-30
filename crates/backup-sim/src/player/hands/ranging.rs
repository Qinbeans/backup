//! For how far off a scope is set. Beyond that a shot falls below where it points, and nearer
//! than that it is above.

use super::{Hands, Weapon};
use crate::STEP_RATE;
use crate::protocol::{Command, Event};
use crate::wire::wire;

/// Metres for which every sight is set, unless it is a scope that was set for more.
pub const NEAREST: u16 = 50;
/// Metres from one distance to the next.
pub const APART: u16 = 50;
/// Steps from one time that a sight measures to the next.
const MEASURES: u8 = (STEP_RATE / 4) as u8;

/// What a sight is doing that measures how far off something is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Finder {
    /// Steps until it does so again.
    waits: u8,
    /// Whether there was nothing the last time, or only something too far off.
    is_lost: bool,
}

impl Finder {
    pub fn number(self) -> u32 {
        u32::from(self.waits) | u32::from(self.is_lost) << 8
    }
}

impl Weapon {
    /// How far off its scope is set after so many steps from the nearest, or after it has measured so
    /// many metres, in metres.
    fn range(&self, set: u16) -> u16 {
        match (self.finds, set) {
            (0, _) => NEAREST + APART * set.min(u16::from(self.ranges.saturating_sub(1))),
            (_, 0) => NEAREST,
            _ => set,
        }
    }
}

impl Hands {
    /// How far off the sight of the weapon that is out is set, in metres.
    pub(super) fn zero(&self) -> u16 {
        let steps = self.ranged[usize::from(self.out)];
        self.weapon(self.out)
            .map_or(NEAREST, |weapon| weapon.range(steps))
    }

    /// The same, if that can be changed.
    pub fn range(&self) -> Option<u16> {
        let weapon = self.weapon(self.out)?;
        (weapon.ranges > 1 || weapon.finds > 0).then(|| self.zero())
    }

    /// How far its sight measures, if it does.
    pub(super) fn finds(&self) -> Option<u16> {
        let finds = self.weapon(self.out)?.finds;
        (finds > 0).then_some(finds)
    }

    /// Whether its sight sets itself.
    pub fn has_finder(&self) -> bool {
        self.finds().is_some()
    }

    /// Whether that sight finds nothing where it points, and stays as it was set.
    pub fn is_lost(&self) -> bool {
        self.finder.is_lost
    }

    /// Let such a sight measure, once the eye is at it. `ahead` says how far off there is something, in
    /// metres.
    pub(crate) fn find(&mut self, ahead: impl FnOnce() -> Option<f32>) {
        let looks = self.aimed() >= 1.0 && !self.is_aside() && !self.is_striking();
        let Some(finds) = self.finds().filter(|_| looks) else {
            self.finder = Finder::default();
            return;
        };
        self.finder.waits = self.finder.waits.saturating_sub(1);
        if self.finder.waits > 0 {
            return;
        }
        let metres = ahead().map(|away| away.round() as u16);
        let metres = metres.filter(|metres| (1..=finds).contains(metres));
        self.finder = Finder {
            waits: MEASURES,
            is_lost: metres.is_none(),
        };
        if let Some(metres) = metres {
            self.ranged[usize::from(self.out)] = metres;
        }
    }

    /// Set it one step further, or nearer. That only takes a finger, with the eye at the glass,
    /// and nothing at all beyond the last one or without a scope.
    pub(super) fn elevate(&mut self, command: &Command, weapon: &Weapon, events: &mut Vec<Event>) {
        let looks = command.aiming && self.aimed > 0 && !self.is_aside() && !self.is_striking();
        if command.elevate == 0 || !looks || weapon.ranges < 2 {
            return;
        }
        let last = u16::from(weapon.ranges.saturating_sub(1));
        let steps = &mut self.ranged[usize::from(self.out)];
        let now = steps
            .saturating_add_signed(command.elevate.signum().into())
            .min(last);
        if now != *steps {
            *steps = now;
            let metres = weapon.range(now);
            events.push(Event::Ranged { metres });
        }
    }
}

wire!(struct Finder { waits, is_lost });

#[cfg(test)]
mod tests {
    use super::super::range::{AIM, NOTHING, OTHER, PISTOL, Range};
    use super::*;

    const SCOPED: Weapon = Weapon {
        ranges: 4,
        ..PISTOL
    };

    /// It sets itself for what is there, and keeps that while there is nothing.
    #[test]
    fn one_that_measures_sets_itself_and_says_when_it_cannot() {
        let finds = Weapon {
            finds: 600,
            ..PISTOL
        };
        let mut range = Range::with([finds, SCOPED], &[]);
        let look = |range: &mut Range, command, away, steps| {
            for _ in 0..steps {
                range.hands.find(|| away);
                range.go(command, 1);
            }
            (range.hands.range(), range.hands.is_lost())
        };
        let hip = look(&mut range, NOTHING, Some(120.0), 40);
        assert_eq!(hip, (Some(50), false), "without an eye at it");
        assert_eq!(look(&mut range, AIM, Some(137.4), 60), (Some(137), false));
        for nothing in [None, Some(601.0)] {
            assert_eq!(look(&mut range, AIM, nothing, 20), (Some(137), true));
        }
        range.go(by(1), 1);
        assert_eq!(range.hands.range(), Some(137), "no key sets it");
        assert_eq!(look(&mut range, AIM, Some(16.0), 20), (Some(16), false));
        range.go(Command { fire: true, ..AIM }, 1);
        assert_eq!(range.shots[0].zero, 16);
        // The other scope is as it was.
        range.go(OTHER, 90);
        assert_eq!(look(&mut range, OTHER, Some(80.0), 60), (Some(50), false));
    }

    fn by(elevate: i8) -> Command {
        Command { elevate, ..AIM }
    }

    #[test]
    fn a_scope_is_set_step_by_step_and_stops_at_both_ends() {
        let mut range = Range::with([SCOPED, PISTOL], &[]);
        range.go(AIM, 30);
        assert_eq!(range.hands.range(), Some(50));
        range.go(by(-1), 1);
        assert_eq!((range.hands.range(), range.events.len()), (Some(50), 0));
        range.go(by(1), 1);
        assert_eq!(range.events, [Event::Ranged { metres: 100 }]);
        range.go(by(1), 9);
        assert_eq!((range.hands.range(), range.events.len()), (Some(200), 3));
        assert_eq!(range.hands.aimed(), 1.0, "the eye stays at it");
        range.go(Command { fire: true, ..AIM }, 1);
        assert_eq!(range.shots[0].zero, 200);
        range.go(by(-1), 1);
        assert_eq!(range.hands.range(), Some(150));
    }

    #[test]
    fn nothing_else_can_be_set() {
        let mut range = Range::with([SCOPED, PISTOL], &[]);
        // Not from the hip.
        range.go(NOTHING, 30);
        range.go(
            Command {
                elevate: 1,
                ..NOTHING
            },
            3,
        );
        assert_eq!((range.hands.range(), range.events.len()), (Some(50), 0));
        range.go(AIM, 30);
        range.go(by(1), 1);
        // The other one has no scope, and each keeps what is its own.
        range.go(OTHER, 60);
        let aims = Command {
            aiming: true,
            elevate: 1,
            ..OTHER
        };
        range.events.clear();
        range.go(aims, 30);
        assert_eq!((range.hands.range(), range.events.len()), (None, 0));
        range.go(
            Command {
                fire: true,
                ..OTHER
            },
            1,
        );
        assert_eq!(range.shots[0].zero, NEAREST);
        range.go(NOTHING, 60);
        assert_eq!(range.hands.range(), Some(100));
    }
}
