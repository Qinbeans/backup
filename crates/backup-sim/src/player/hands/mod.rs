//! What the player has in their hands: which weapon, whether the eye is at its sights, and
//! what they are doing with it.

mod handling;
mod magazines;
mod weapon;

use crate::protocol::{Command, Event};
use crate::utils::angle::Turn;

pub use handling::{Doing, Stage};
pub use magazines::{Fullness, Magazine, Magazines};
pub use weapon::{Action, Recoil, Reload, Weapon};

/// To put a weapon away, and as many again to take out another.
const CHANGE_STEPS: u16 = 11;

/// What somebody takes into a raid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    pub weapons: [Option<Weapon>; 2],
    /// Beside the ones in the weapons.
    pub magazines: Magazines,
}

/// What is in a weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loaded {
    /// Whether there is a round ready to fire. If not, the slide is locked back.
    pub chambered: bool,
    pub magazine: Option<Magazine>,
}

/// Everything is counted in steps, so that nothing is ever rounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hands {
    weapons: [Option<Weapon>; 2],
    loaded: [Loaded; 2],
    magazines: Magazines,
    out: u8,
    raised: u16,
    aimed: u16,
    doing: Option<Doing>,
    /// Whether the trigger was held in the last step, as each shot takes a new pull.
    trigger: bool,
    /// A pull that came before the gun was ready again.
    waiting: bool,
    /// Steps for which the key to reload has been held.
    held: u16,
    /// Steps until it can fire again.
    cooling: u16,
    /// Steps until it is back in line.
    recovering: u16,
    /// Shots fired in all.
    shots: u32,
}

/// A shot that has just been fired: what the raid needs to work out where it went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shot {
    /// How many have been fired with it.
    pub number: u32,
    pub weapon: u8,
    pub recoil: Recoil,
    /// How far the gun is still thrown up by the shot before.
    pub above: u16,
    /// How far off it can be.
    pub spread: u16,
    pub last: bool,
}

impl Hands {
    /// The first weapon there is comes out.
    pub fn new(loadout: &Loadout) -> Self {
        let Loadout { weapons, magazines } = *loadout;
        let first = weapons.iter().position(Option::is_some).unwrap_or(0);
        Self {
            weapons,
            loaded: weapons.map(|weapon| {
                let action = weapon.and_then(|weapon| weapon.action);
                action.map_or_else(Loaded::default, |action| Loaded::with(action.magazine))
            }),
            magazines,
            out: first as u8,
            raised: 0,
            aimed: 0,
            doing: None,
            trigger: false,
            waiting: false,
            held: 0,
            cooling: 0,
            recovering: 0,
            shots: 0,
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

    /// What is in one of the weapons, or none if it cannot be fired.
    pub fn loaded(&self, weapon: u8) -> Option<Loaded> {
        self.weapon(weapon)?.action?;
        Some(self.loaded[usize::from(weapon)])
    }

    pub fn magazines(&self) -> &Magazines {
        &self.magazines
    }

    /// The one that can be seen: in the weapon that is out or, while it is on its way in, in
    /// the hand.
    pub fn magazine(&self) -> Option<Magazine> {
        let action = self.weapon(self.out)?.action?;
        if self.doing.is_some_and(|d| d.stage == Stage::MagazineIn) {
            return self.magazines.fullest(action.magazine.kind);
        }
        self.loaded[usize::from(self.out)].magazine
    }

    pub fn doing(&self) -> Option<Doing> {
        self.doing
    }

    /// How much of the last shot's jump is left in the gun, from 1 to 0.
    pub fn recoiling(&self) -> f32 {
        let action = self.weapon(self.out).and_then(|weapon| weapon.action);
        action.map_or(0.0, |action| {
            f32::from(self.recovering) / f32::from(action.recoil.recover.max(1))
        })
    }

    /// How many degrees above the middle of the view the gun still points, and so shoots.
    pub fn above(&self) -> f32 {
        let action = self.weapon(self.out).and_then(|weapon| weapon.action);
        let up = action.map_or(0, |action| i32::from(action.recoil.up));
        Turn::degrees(up) * self.recoiling()
    }

    pub(crate) fn step(&mut self, command: &Command, events: &mut Vec<Event>) -> Option<Shot> {
        let other = command.weapon != self.out && self.weapon(command.weapon).is_some();
        if other {
            self.raised = self.raised.saturating_sub(1);
        } else {
            self.raised = (self.raised + 1).min(CHANGE_STEPS);
        }
        let ready = !other && self.raised == CHANGE_STEPS;
        let shot = self.handle(command, ready, events);
        match self.weapon(self.out) {
            // It takes both hands, and the eyes, to reload.
            Some(weapon) if command.aiming && ready && self.doing.is_none() => {
                self.aimed = (self.aimed + 1).min(weapon.aim_steps.max(1));
            }
            _ => self.aimed = self.aimed.saturating_sub(1),
        }
        if other && self.raised == 0 {
            self.out = command.weapon;
            self.aimed = 0;
            self.recovering = 0;
        }
        shot
    }

    /// Everything about them as numbers, to compare them by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self {
            weapons: _, // never changes
            loaded,
            magazines,
            out,
            raised,
            aimed,
            doing,
            trigger,
            waiting,
            held,
            cooling,
            recovering,
            shots,
        } = self;
        let loaded = loaded.iter().flat_map(|loaded| {
            let rounds = loaded.magazine.map_or(0, |m| u32::from(m.rounds) + 1);
            [u32::from(loaded.chambered), rounds]
        });
        let doing = doing.map_or([0; 2], |d| [d.stage as u32 + 1, u32::from(d.done)]);
        [*out, u8::from(*trigger), u8::from(*waiting)]
            .map(u32::from)
            .into_iter()
            .chain([*raised, *aimed, *held, *cooling, *recovering].map(u32::from))
            .chain([*shots])
            .chain(doing)
            .chain(loaded)
            .chain(magazines.numbers())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: Option<Weapon> = Some(Weapon {
        aim_steps: 10,
        action: None,
    });
    const HEAVY: Option<Weapon> = Some(Weapon {
        aim_steps: 20,
        action: None,
    });

    fn hands(weapons: [Option<Weapon>; 2]) -> Hands {
        Hands::new(&Loadout {
            weapons,
            ..Default::default()
        })
    }

    fn steps(hands: &mut Hands, count: u16, weapon: u8, aiming: bool) {
        for _ in 0..count {
            let command = Command {
                weapon,
                aiming,
                ..Default::default()
            };
            hands.step(&command, &mut Vec::new());
        }
    }

    #[test]
    fn bigger_guns_take_longer_to_aim() {
        for (weapon, needed) in [(LIGHT, 10), (HEAVY, 20)] {
            let mut hands = hands([weapon, None]);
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
        let mut hands = hands([HEAVY, LIGHT]);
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
        let mut empty = hands([None, None]);
        steps(&mut empty, 60, 1, true);
        assert_eq!((empty.out(), empty.aimed()), (0, 0.0));
        let mut one = hands([None, LIGHT]);
        assert_eq!(one.out(), 1);
        for weapon in [0, 2, 255] {
            steps(&mut one, 60, weapon, false);
            assert_eq!((one.out(), one.raised()), (1, 1.0));
        }
    }
}
