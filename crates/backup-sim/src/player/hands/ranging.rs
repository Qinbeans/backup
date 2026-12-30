//! For how far off a scope is set. Beyond that a shot falls below where it points, and nearer
//! than that it is above.

use super::{Hands, Weapon};
use crate::protocol::{Command, Event};

/// Metres for which every sight is set, unless it is a scope that was set for more.
pub const NEAREST: u16 = 50;
/// Metres from one distance to the next.
pub const APART: u16 = 50;

impl Weapon {
    /// How far off its scope is set after so many steps from the nearest, in metres.
    fn range(&self, steps: u8) -> u16 {
        NEAREST + APART * u16::from(steps.min(self.ranges.saturating_sub(1)))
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
        (weapon.ranges > 1).then(|| self.zero())
    }

    /// Set it one step further, or nearer. That only takes a finger, with the eye at the glass,
    /// and nothing at all beyond the last one or without a scope.
    pub(super) fn elevate(&mut self, command: &Command, weapon: &Weapon, events: &mut Vec<Event>) {
        let looks = command.aiming && self.aimed > 0 && !self.is_aside() && !self.is_striking();
        if command.elevate == 0 || !looks || weapon.ranges < 2 {
            return;
        }
        let last = weapon.ranges.saturating_sub(1);
        let steps = &mut self.ranged[usize::from(self.out)];
        let now = steps
            .saturating_add_signed(command.elevate.signum())
            .min(last);
        if now != *steps {
            *steps = now;
            let metres = weapon.range(now);
            events.push(Event::Ranged { metres });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::range::{AIM, NOTHING, OTHER, PISTOL, Range};
    use super::*;

    const SCOPED: Weapon = Weapon {
        ranges: 4,
        ..PISTOL
    };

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
