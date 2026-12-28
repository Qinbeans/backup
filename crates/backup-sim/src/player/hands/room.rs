//! How a gun is kept out of what is right in front of it: it is pulled in, and its muzzle goes
//! up, just as far as it has to.

use super::{Hands, Weapon};
use crate::utils::angle::Turn;

/// From straight ahead to all the way up, in steps of the raid.
pub(super) const STEPS: u16 = 20;
/// It can still be aimed and fired when it is only so far up.
const FIRES: u16 = 4;
/// How far its muzzle goes up at most, in degrees, and how far it is pulled in, in metres,
/// which is done after this part of the way.
const TIPS: f32 = 86.0;
const PULLS: f32 = 0.12;
const PULLED_AT: f32 = 0.5;
/// What is left between the muzzle and a wall, in metres.
const GAP: f32 = 0.2;
/// How many steps it goes up at once: as fast as one walks up to a wall.
const HASTE: u16 = 2;
/// For so many steps after it was worked on it goes up slower, as it still comes back from
/// that.
const RETURNS: u16 = 12;

/// How many degrees up its muzzle is, `part` of the way from 0 to 1.
pub fn tipped(part: f32) -> f32 {
    part * TIPS
}

/// How far it is pulled in then, in metres.
pub fn pulled(part: f32) -> f32 {
    (part / PULLED_AT).min(1.0) * PULLS
}

impl Weapon {
    /// How many metres its muzzle is nearer to the eye then.
    fn saves(&self, steps: u16) -> f32 {
        let part = f32::from(steps) / f32::from(STEPS);
        let (_, cos) = Turn::from_degrees(tipped(part)).sin_cos();
        pulled(part) + metres(self.barrel) * (1.0 - cos)
    }
}

fn metres(mm: u16) -> f32 {
    f32::from(mm) / 1000.0
}

impl Hands {
    /// How far the gun is up because there is no room for it, from 0 to 1.
    pub fn crowded(&self) -> f32 {
        f32::from(self.crowded) / f32::from(STEPS)
    }

    pub(super) fn has_room(&self) -> bool {
        self.crowded <= FIRES
    }

    /// Go on by one step to where the gun fits, with so many metres from the eye to what is
    /// straight ahead.
    pub(crate) fn fit_into(&mut self, room: f32) {
        // Both hands are busy with it otherwise, and that already lifts the muzzle. A strike
        // goes ahead, and has to stay out of walls too.
        let aside = self.is_aside() && !self.is_striking();
        let weapon = self.weapon(self.out).filter(|_| !aside);
        let wanted = weapon.map_or(0, |weapon| {
            let over = metres(weapon.grip) + metres(weapon.barrel) + GAP - room;
            let mut steps = 0..STEPS;
            match weapon.barrel {
                0 => 0,
                _ => steps.find(|n| weapon.saves(*n) >= over).unwrap_or(STEPS),
            }
        });
        self.returning = match aside {
            true => RETURNS,
            false => self.returning.saturating_sub(1),
        };
        let up = if self.returning > 0 { 1 } else { HASTE };
        self.crowded = match self.crowded < wanted {
            true => (self.crowded + up).min(wanted),
            false => self.crowded.saturating_sub(1).max(wanted),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::range::PISTOL;
    use super::*;
    use crate::player::Loadout;
    use crate::protocol::{Command, Event, Why};

    fn long() -> Hands {
        let weapon = Weapon {
            grip: 330,
            barrel: 450,
            ..PISTOL
        };
        let weapons = [Some(weapon), None];
        let mut hands = Hands::new(&Loadout {
            weapons,
            ..Loadout::default()
        });
        for _ in 0..60 {
            hands.step(&Command::default(), &mut Vec::new());
        }
        hands
    }

    fn after(room: f32) -> Hands {
        let mut hands = long();
        for _ in 0..STEPS {
            let before = hands.crowded;
            hands.fit_into(room);
            assert!(hands.crowded.abs_diff(before) <= HASTE);
        }
        hands
    }

    #[test]
    fn it_goes_only_as_far_up_as_it_has_to() {
        assert_eq!(after(20.0).crowded, 0);
        assert_eq!(after(0.99).crowded, 0);
        let mut before = 0;
        for cm in (30..=98).rev() {
            let room = cm as f32 / 100.0;
            let hands = after(room);
            assert!(hands.crowded >= before, "{room}");
            before = hands.crowded;
            let part = hands.crowded();
            let (_, cos) = Turn::from_degrees(tipped(part)).sin_cos();
            let reach = 0.33 - pulled(part) + 0.45 * cos;
            assert!(reach <= room, "{room} m: it reaches {reach} m");
        }
        let mut hands = after(0.3);
        for _ in 0..STEPS {
            hands.fit_into(5.0);
        }
        assert_eq!(hands.crowded, 0);
    }

    #[test]
    fn it_does_not_fire_into_the_ceiling() {
        let command = Command {
            fire: true,
            aiming: true,
            ..Command::default()
        };
        let mut hands = after(0.4);
        let mut events = Vec::new();
        assert!(hands.step(&command, &mut events).is_none());
        assert_eq!(events, [Event::Refused { why: Why::NoRoom }]);
        // Nor later, for a pull that was refused, while that is still held.
        for _ in 0..30 {
            hands.fit_into(5.0);
            assert!(hands.step(&command, &mut events).is_none());
        }
        assert!(hands.aimed() > 0.0);
        hands.step(&Command::default(), &mut events);
        assert!(hands.step(&command, &mut events).is_some());
    }
}
