//! Striking somebody with the gun itself, or with what is made for that: how long it takes, and how hard it
//! hits.

use super::{Hands, Stage, Weapon};
use crate::wire::wire;

/// What the lightest and the heaviest gun weigh that make a difference, in grams.
const LIGHT: u16 = 600;
const HEAVY: u16 = 3_600;
/// Steps that a strike takes in all with either. It lands halfway.
const TAKES: [u16; 2] = [54, 72];
/// What it does to a torso.
const DAMAGE: [u16; 2] = [25, 31];
/// How far from the eye it reaches, in centimetres.
const REACH: u16 = 130;
/// How hard it pushes whoever is hit, whatever they wear. To compare with what it takes to make
/// them stagger.
const PUSHES: [u16; 2] = [44, 60];
/// The breath it takes. Whoever is rested has 5400, and more with more stamina.
const BREATH: [u16; 2] = [900, 1200];
/// Without that breath: how much longer it takes, and how much it still does, in percent.
const SLOWER: u16 = 150;
const WEAKER: u16 = 50;
/// How many steps before it lands one hears it coming.
const SWINGS: u16 = 8;

/// Whether somebody can strike as they are now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strength {
    #[default]
    Full,
    /// They are out of breath.
    Spent,
    /// They lie on the floor, where there is no room to swing a gun.
    Lying,
}

/// What a strike does when it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Strike {
    pub damage: u16,
    pub pushes: u16,
    /// How far from the eye it reaches, in centimetres.
    pub reach: u16,
}

impl Weapon {
    /// Between two numbers, by what it weighs.
    fn by_weight(&self, [light, heavy]: [u16; 2]) -> u16 {
        let over = u32::from(self.grams.clamp(LIGHT, HEAVY) - LIGHT);
        light + (u32::from(heavy - light) * over / u32::from(HEAVY - LIGHT)) as u16
    }

    /// Steps that a strike with it takes in all.
    pub(super) fn strikes_for(&self, is_weak: bool) -> u16 {
        let takes = self.swing.map_or(self.by_weight(TAKES), |own| own.takes);
        match is_weak {
            false => takes,
            true => takes * SLOWER / 100,
        }
    }

    /// The breath that a strike with it takes.
    fn strains(&self) -> u16 {
        self.swing.map_or(self.by_weight(BREATH), |own| own.breath)
    }

    /// What a strike with it does.
    fn strikes(&self) -> Strike {
        match self.swing {
            Some(own) => Strike {
                damage: own.damage,
                pushes: own.pushes,
                reach: own.reach,
            },
            None => Strike {
                damage: self.by_weight(DAMAGE),
                pushes: self.by_weight(PUSHES),
                reach: REACH,
            },
        }
    }
}

impl Hands {
    pub(crate) fn is_striking(&self) -> bool {
        self.doing.is_some_and(|d| d.stage == Stage::Strike)
    }

    /// How somebody could strike from now on.
    pub(crate) fn feel(&mut self, breath: u16, lies: bool) {
        let strains = self.weapon(self.out).map_or(0, |weapon| weapon.strains());
        self.strength = match (lies, breath < strains) {
            (true, _) => Strength::Lying,
            (_, true) => Strength::Spent,
            _ => Strength::Full,
        };
    }

    /// The breath it takes, in the step in which a strike has begun.
    pub(crate) fn strained(&self) -> Option<u16> {
        let begins = self.doing.is_some_and(|d| d.done == 0) && self.is_striking();
        let weapon = self.weapon(self.out).filter(|_| begins)?;
        Some(weapon.strains())
    }

    /// Whether the gun comes down in this very step.
    pub(super) fn swings(&self) -> bool {
        let doing = self.doing.filter(|_| self.is_striking());
        doing.is_some_and(|d| d.done + SWINGS == d.lands())
    }

    /// What it does, in the step in which a strike lands.
    pub(crate) fn strike(&self) -> Option<Strike> {
        let doing = self.doing.filter(|_| self.is_striking())?;
        let weapon = self
            .weapon(self.out)
            .filter(|_| doing.done == doing.lands())?;
        let left = |much: u16| match self.is_weak {
            false => much,
            true => much * WEAKER / 100,
        };
        let whole = weapon.strikes();
        Some(Strike {
            damage: left(whole.damage),
            pushes: left(whole.pushes),
            ..whole
        })
    }
}

wire!(
    enum Strength {
        Full,
        Spent,
        Lying,
    }
);

#[cfg(test)]
mod tests {
    use super::super::Swing;
    use super::super::range::*;
    use super::*;
    use crate::protocol::{Command, Event, Why};

    const STRIKE: Command = Command {
        strike: true,
        ..NOTHING
    };

    /// Go on until it lands, and until it is over. How many steps each took, and what it did.
    fn struck(range: &mut Range, command: Command) -> (u16, u16, Strike) {
        let (mut steps, mut landed) = (0, None);
        while steps == 0 || range.hands.is_striking() {
            range.go(command, 1);
            steps += 1;
            if let Some(strike) = range.hands.strike() {
                assert!(landed.is_none(), "it lands once");
                landed = Some((steps, strike));
            }
            assert!(steps < 200, "it never ends");
        }
        let (lands, strike) = landed.expect("it never landed");
        (lands, steps, strike)
    }

    #[test]
    fn a_heavier_gun_is_slower_and_hits_harder() {
        let with = |grams| Range::with([Weapon { grams, ..PISTOL }; 2], &[]);
        let light = struck(&mut with(630), STRIKE);
        let heavy = struck(&mut with(4_000), STRIKE);
        let both = [light, heavy].map(|(lands, all, strike)| (lands, all, strike.damage));
        assert_eq!(both, [(28, 55, 25), (37, 73, 31)]);
    }

    #[test]
    fn without_breath_it_is_slow_and_weak() {
        let mut range = Range::new(&[]);
        let rested = struck(&mut range, STRIKE);
        range.go(NOTHING, 20);
        range.hands.feel(100, false);
        let spent = struck(&mut range, STRIKE);
        assert!(spent.1 > rested.1 * 4 / 3, "{spent:?}");
        assert_eq!(spent.2.damage, rested.2.damage / 2);
        range.go(NOTHING, 20);
        range.hands.feel(5_000, true);
        range.events.clear();
        range.go(STRIKE, 5);
        let why = Why::Lying;
        assert_eq!(range.events, [Event::Refused { why }]);
        assert!(!range.hands.is_striking());
    }

    #[test]
    fn each_strike_takes_a_press_and_one_near_the_end_is_not_lost() {
        let count = |range: &Range| {
            let swings = range.events.iter().filter(|e| **e == Event::Swung);
            swings.count()
        };
        let mut range = Range::new(&[]);
        range.go(STRIKE, 300);
        assert_eq!(count(&range), 1, "held");
        range.go(NOTHING, 1);
        // At once again is too soon, and in the second half it follows.
        range.go(STRIKE, 5);
        range.go(NOTHING, 5);
        range.go(STRIKE, 5);
        range.go(NOTHING, 200);
        assert_eq!(count(&range), 2);
        range.go(STRIKE, 5);
        range.go(NOTHING, 35);
        range.go(STRIKE, 5);
        range.go(NOTHING, 200);
        assert_eq!(count(&range), 4);
    }

    #[test]
    fn it_breaks_off_a_reload_and_a_look_and_aiming() {
        for before in [
            RELOAD,
            Command {
                look_over: true,
                ..NOTHING
            },
            Command {
                count: true,
                ..NOTHING
            },
            AIM,
        ] {
            let mut range = Range::new(&[5]);
            range.click();
            range.go(before, 3);
            range.go(if before.aiming { AIM } else { NOTHING }, 10);
            let inside = range.inside();
            range.go(
                Command {
                    strike: true,
                    ..before
                },
                1,
            );
            assert!(range.hands.is_striking(), "{before:?}");
            range.go(before, 20);
            assert_eq!(range.hands.aimed(), 0.0);
            range.go(NOTHING, 200);
            assert_eq!(range.inside(), inside, "the magazine stays in it");
        }
    }

    #[test]
    fn a_shot_waits_for_it_and_an_empty_gun_strikes_too() {
        let mut range = Range::new(&[]);
        for _ in 0..4 {
            range.click();
        }
        range.go(STRIKE, 5);
        range.go(FIRE, 1);
        range.go(NOTHING, 40);
        assert_eq!(range.shots.len(), 4);
        range.go(NOTHING, 40);
        assert_eq!(range.shots.len(), 5, "it is not lost");
        struck(&mut range, STRIKE);
        // Whoever pumps does that first.
        let mut range = Range::with([PUMP; 2], &[]);
        range.go(FIRE, 1);
        range.go(NOTHING, 5);
        range.go(STRIKE, 1);
        range.go(NOTHING, 10);
        assert_eq!(range.hands.doing().map(|d| d.stage), Some(Stage::Pump));
        range.go(NOTHING, 20);
        assert!(range.hands.is_striking() && range.inside().0);
    }

    const HAMMER: Swing = Swing {
        takes: 96,
        reach: 200,
        damage: 110,
        pushes: 160,
        breath: 1_700,
    };

    #[test]
    fn a_hammer_is_slower_than_any_gun_and_hits_much_harder() {
        let gun = struck(
            &mut Range::with(
                [Weapon {
                    grams: 4_000,
                    ..PISTOL
                }; 2],
                &[],
            ),
            STRIKE,
        );
        let mut range = Range::with([Weapon::to_swing(HAMMER, 40, 40); 2], &[]);
        range.go(NOTHING, 60);
        let hammer = struck(&mut range, STRIKE);
        assert!(hammer.0 > gun.0 && hammer.1 > gun.1);
        assert!(hammer.2.damage > gun.2.damage * 3 && hammer.2.reach > gun.2.reach);
        range.go(NOTHING, 20);
        range.hands.feel(1_000, false);
        let spent = struck(&mut range, STRIKE);
        assert_eq!(spent.2.damage, hammer.2.damage / 2);
        assert!(spent.1 > hammer.1);
    }

    #[test]
    fn nothing_goes_into_a_hammer_and_nothing_comes_out() {
        let mut range = Range::with([Weapon::to_swing(HAMMER, 40, 40); 2], &[5]);
        range.go(NOTHING, 60);
        assert!(range.hands.is_swung());
        let all = Command {
            fire: true,
            ..RELOAD
        };
        range.go(all.with_a_swing(), 30);
        assert!(range.hands.is_striking(), "the trigger swings it");
        range.go(NOTHING, 200);
        range.go(FIRE.with_a_swing(), 1);
        range.go(NOTHING, 200);
        assert!(range.shots.is_empty());
        let loaded = range.hands.loaded(0).unwrap();
        assert_eq!((loaded.chambered, loaded.magazine), (false, None));
        let swung = range.events.iter().filter(|e| **e == Event::Swung).count();
        assert_eq!(swung, 2);
        let refused = |event: &Event| matches!(event, Event::Refused { .. });
        assert!(
            !range.events.iter().any(refused),
            "it says nothing of rounds"
        );
    }

    #[test]
    fn without_a_gun_there_is_nothing_to_strike_with() {
        let mut hands = Hands::new(&crate::player::Loadout::default());
        let mut events = Vec::new();
        for _ in 0..60 {
            hands.step(&STRIKE, &mut events);
        }
        let why = Why::NoWeapon;
        assert_eq!(events, [Event::Refused { why }]);
    }
}
