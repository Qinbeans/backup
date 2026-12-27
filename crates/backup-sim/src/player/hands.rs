//! What the player has in their hands: which weapon, and whether the eye is at its sights.

use crate::protocol::Command;

/// To put a weapon away, and as many again to take out another.
const CHANGE_STEPS: u16 = 11;

/// What the rules have to know about a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weapon {
    /// From the hip to the eye. Bigger guns take longer.
    pub aim_steps: u16,
}

/// Everything is counted in steps, so that nothing is ever rounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hands {
    weapons: [Option<Weapon>; 2],
    pub(crate) out: u8,
    pub(crate) raised: u16,
    pub(crate) aimed: u16,
}

impl Hands {
    /// The first weapon there is comes out.
    pub fn new(weapons: [Option<Weapon>; 2]) -> Self {
        let first = weapons.iter().position(Option::is_some).unwrap_or(0);
        Self {
            weapons,
            out: first as u8,
            raised: 0,
            aimed: 0,
        }
    }

    fn weapon(&self, index: u8) -> Option<Weapon> {
        *self.weapons.get(usize::from(index))?
    }

    /// The weapon that is out, or is being put away.
    pub fn out(&self) -> u8 {
        self.out
    }

    /// How far it has been taken out, from 0 to 1.
    pub fn raised(&self) -> f32 {
        f32::from(self.raised) / f32::from(CHANGE_STEPS)
    }

    /// How near the eye is to its sights, from 0, at the hip, to 1.
    pub fn aimed(&self) -> f32 {
        let steps = self.weapon(self.out).map_or(1, |w| w.aim_steps.max(1));
        f32::from(self.aimed) / f32::from(steps)
    }

    pub(crate) fn step(&mut self, command: &Command) {
        let other = command.weapon != self.out && self.weapon(command.weapon).is_some();
        if other {
            self.raised = self.raised.saturating_sub(1);
        } else {
            self.raised = (self.raised + 1).min(CHANGE_STEPS);
        }
        let ready = !other && self.raised == CHANGE_STEPS;
        match self.weapon(self.out) {
            Some(weapon) if command.aiming && ready => {
                self.aimed = (self.aimed + 1).min(weapon.aim_steps.max(1));
            }
            _ => self.aimed = self.aimed.saturating_sub(1),
        }
        if other && self.raised == 0 {
            self.out = command.weapon;
            self.aimed = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: Option<Weapon> = Some(Weapon { aim_steps: 10 });
    const HEAVY: Option<Weapon> = Some(Weapon { aim_steps: 20 });

    fn steps(hands: &mut Hands, count: u16, weapon: u8, aiming: bool) {
        for _ in 0..count {
            hands.step(&Command {
                weapon,
                aiming,
                ..Default::default()
            });
        }
    }

    #[test]
    fn bigger_guns_take_longer_to_aim() {
        for (weapon, needed) in [(LIGHT, 10), (HEAVY, 20)] {
            let mut hands = Hands::new([weapon, None]);
            steps(&mut hands, CHANGE_STEPS, 0, false);
            steps(&mut hands, needed - 1, 0, true);
            assert!(hands.aimed() < 1.0);
            steps(&mut hands, 5, 0, true);
            assert_eq!(hands.aimed(), 1.0);
            steps(&mut hands, needed, 0, false);
            assert_eq!(hands.aimed(), 0.0);
        }
    }

    #[test]
    fn changing_weapons_ends_aiming() {
        let mut hands = Hands::new([HEAVY, LIGHT]);
        steps(&mut hands, 60, 0, true);
        steps(&mut hands, CHANGE_STEPS, 1, true);
        assert_eq!((hands.out(), hands.raised(), hands.aimed()), (1, 0.0, 0.0));
        steps(&mut hands, CHANGE_STEPS - 1, 1, true);
        assert_eq!(hands.aimed(), 0.0, "not before it is out");
        steps(&mut hands, 10, 1, true);
        assert_eq!(hands.aimed(), 1.0);
    }

    #[test]
    fn what_is_not_there_cannot_be_used() {
        let mut empty = Hands::new([None, None]);
        steps(&mut empty, 60, 1, true);
        assert_eq!((empty.out(), empty.aimed()), (0, 0.0));
        let mut one = Hands::new([None, LIGHT]);
        assert_eq!(one.out(), 1);
        for weapon in [0, 2, 255] {
            steps(&mut one, 60, weapon, false);
            assert_eq!((one.out(), one.raised()), (1, 1.0));
        }
    }
}
