//! Firing, reloading and checking the magazine.

use super::weapon::Action;
use super::{Hands, Loaded, Magazine, Shot};
use crate::protocol::{Command, Event};

/// The key to reload checks the magazine instead when it is held for this many steps.
const CHECK_AFTER: u16 = 18;

/// The parts of a reload, and looking at the magazine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    MagazineOut,
    MagazineIn,
    SlideForward,
    Check,
}

/// A stage that has begun. Nothing about the gun changes until it is finished, so if it is
/// interrupted, the gun stays as the last finished stage left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Doing {
    pub stage: Stage,
    /// Steps it has taken so far, and will take in all.
    pub done: u16,
    pub takes: u16,
}

impl Loaded {
    /// The first round comes out of the magazine.
    pub(super) fn with(magazine: Magazine) -> Self {
        let mut loaded = Self {
            chambered: false,
            magazine: Some(magazine),
        };
        loaded.chamber();
        loaded
    }

    fn chamber(&mut self) {
        self.chambered = false;
        if let Some(magazine) = self.magazine.as_mut().filter(|m| m.rounds > 0) {
            magazine.rounds -= 1;
            self.chambered = true;
        }
    }
}

impl Hands {
    /// Do with the weapon what the command says. `ready` is whether it is out.
    pub(super) fn handle(
        &mut self,
        command: &Command,
        ready: bool,
        events: &mut Vec<Event>,
    ) -> Option<Shot> {
        self.waiting |= command.fire && !self.trigger;
        self.trigger = command.fire;
        self.cooling = self.cooling.saturating_sub(1);
        let above = self.recovering;
        self.recovering = self.recovering.saturating_sub(1);

        let action = self.weapon(self.out).and_then(|weapon| weapon.action);
        let Some(action) = action.filter(|_| ready) else {
            self.doing = None;
            self.waiting = false;
            // A key that is held already does nothing once the weapon is out.
            self.held = if command.reload { CHECK_AFTER } else { 0 };
            return None;
        };
        let shot = self.fire(&action, above, events);
        self.go_on(&action, events);
        self.begin(command, &action, events);
        shot
    }

    fn inside(&mut self) -> &mut Loaded {
        &mut self.loaded[usize::from(self.out)]
    }

    fn fire(&mut self, action: &Action, above: u16, events: &mut Vec<Event>) -> Option<Shot> {
        if !self.waiting || self.cooling > 0 {
            return None;
        }
        self.waiting = false;
        if !self.inside().chambered {
            // It does not break off a reload: that is what is needed now.
            if self.doing.is_none() {
                events.push(Event::DryFired);
            }
            return None;
        }
        self.doing = None;
        let inside = self.inside();
        inside.chamber();
        let last = !inside.chambered;
        self.cooling = action.between_shots;
        self.recovering = action.recoil.recover;
        self.shots = self.shots.wrapping_add(1);
        let [hip, aimed] = action.spread.map(u32::from);
        let steps = u32::from(self.weapon(self.out)?.aim_steps.max(1));
        let near = u32::from(self.aimed).min(steps);
        let recover = u32::from(action.recoil.recover.max(1));
        Some(Shot {
            number: self.shots,
            weapon: self.out,
            recoil: action.recoil,
            above: (u32::from(action.recoil.up) * u32::from(above) / recover) as u16,
            spread: ((hip * (steps - near) + aimed * near) / steps) as u16,
            last,
        })
    }

    /// Let what is being done take one more step.
    fn go_on(&mut self, action: &Action, events: &mut Vec<Event>) {
        let Some(doing) = &mut self.doing else { return };
        doing.done += 1;
        let Doing { stage, done, takes } = *doing;
        if stage == Stage::Check && done == takes.div_ceil(2) {
            let magazine = self.inside().magazine;
            events.push(Event::Checked {
                magazine: magazine.map(Magazine::fullness),
            });
        }
        if done < takes {
            return;
        }
        events.push(Event::Handled { stage });
        let next = match stage {
            Stage::MagazineOut => {
                if let Some(magazine) = self.inside().magazine.take() {
                    self.magazines.put(magazine);
                }
                Some(Stage::MagazineIn)
            }
            Stage::MagazineIn => {
                self.inside().magazine = self.magazines.take(action.magazine.kind);
                (!self.inside().chambered).then_some(Stage::SlideForward)
            }
            Stage::SlideForward => {
                self.inside().chamber();
                None
            }
            Stage::Check => None,
        };
        self.doing = next.map(|stage| Doing::new(stage, action));
    }

    /// A short press of the key goes on with a reload, or begins one, and a long one checks
    /// the magazine.
    fn begin(&mut self, command: &Command, action: &Action, events: &mut Vec<Event>) {
        let before = self.held;
        self.held = match command.reload {
            // Whatever is being done has to end first, and takes the press.
            true if self.doing.is_some() => CHECK_AFTER,
            true => (before + 1).min(CHECK_AFTER),
            false => 0,
        };
        if self.doing.is_some() {
            return;
        }
        let stage = if command.reload {
            let long = before < CHECK_AFTER && self.held == CHECK_AFTER;
            long.then_some(Stage::Check)
        } else {
            let short = (1..CHECK_AFTER).contains(&before);
            let next = short.then(|| self.next(action));
            if next == Some(None) {
                events.push(Event::NoMagazine);
            }
            next.flatten()
        };
        self.doing = stage.map(|stage| Doing::new(stage, action));
    }

    /// What a reload has to do now, from however the gun was left.
    fn next(&self, action: &Action) -> Option<Stage> {
        let inside = self.loaded[usize::from(self.out)];
        let has_spare = self.magazines.fullest(action.magazine.kind).is_some();
        match inside.magazine {
            Some(magazine) if !inside.chambered && magazine.rounds > 0 => Some(Stage::SlideForward),
            Some(_) => has_spare.then_some(Stage::MagazineOut),
            None => has_spare.then_some(Stage::MagazineIn),
        }
    }
}

impl Doing {
    fn new(stage: Stage, action: &Action) -> Self {
        let takes = match stage {
            Stage::MagazineOut => action.reload.magazine_out,
            Stage::MagazineIn => action.reload.magazine_in,
            Stage::SlideForward => action.reload.slide_forward,
            Stage::Check => action.reload.check,
        };
        Self {
            stage,
            done: 0,
            takes: takes.max(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Fullness, Loadout, Magazines, Recoil, Reload, Weapon};
    use super::*;

    const MAGAZINE: Magazine = Magazine {
        kind: 0,
        holds: 5,
        rounds: 5,
    };
    const GUN: Weapon = Weapon {
        aim_steps: 10,
        action: Some(Action {
            magazine: MAGAZINE,
            between_shots: 9,
            recoil: Recoil {
                up: 200,
                side: 50,
                recover: 10,
            },
            spread: [300, 20],
            reload: Reload {
                magazine_out: 30,
                magazine_in: 40,
                slide_forward: 20,
                check: 50,
            },
        }),
    };
    const NOTHING: Command = Command {
        forward: 0,
        right: 0,
        yaw: crate::utils::angle::Turn(0),
        pitch: crate::utils::angle::Turn(0),
        aiming: false,
        fire: false,
        reload: false,
        weapon: 0,
    };
    const FIRE: Command = Command {
        fire: true,
        ..NOTHING
    };
    const RELOAD: Command = Command {
        reload: true,
        ..NOTHING
    };

    struct Range {
        hands: Hands,
        shots: Vec<Shot>,
        events: Vec<Event>,
    }

    impl Range {
        fn new(spares: &[u8]) -> Self {
            let spares = spares.iter().map(|&rounds| Magazine { rounds, ..MAGAZINE });
            let hands = Hands::new(&Loadout {
                weapons: [Some(GUN), Some(GUN)],
                magazines: Magazines::new(spares),
            });
            let mut range = Self {
                hands,
                shots: Vec::new(),
                events: Vec::new(),
            };
            range.go(NOTHING, 20);
            range
        }

        fn go(&mut self, command: Command, steps: u16) {
            for _ in 0..steps {
                let shot = self.hands.step(&command, &mut self.events);
                self.shots.extend(shot);
            }
        }

        fn click(&mut self) {
            self.go(FIRE, 2);
            self.go(NOTHING, 10);
        }

        fn tap(&mut self) {
            self.go(RELOAD, 3);
            self.go(NOTHING, 1);
        }

        /// Whether there is a round to fire, and how many are in the magazine.
        fn inside(&self) -> (bool, Option<u8>) {
            let loaded = self.hands.loaded(0).unwrap();
            (loaded.chambered, loaded.magazine.map(|m| m.rounds))
        }

        fn spares(&self) -> Vec<u8> {
            let mut all: Vec<_> = self.hands.magazines().iter().map(|m| m.rounds).collect();
            all.sort_unstable();
            all
        }
    }

    #[test]
    fn one_shot_a_click_until_it_is_empty() {
        let mut range = Range::new(&[]);
        range.go(FIRE, 100);
        assert_eq!(range.shots.len(), 1, "held");
        range.go(NOTHING, 1);
        for _ in 0..4 {
            range.click();
        }
        let last: Vec<_> = range.shots.iter().map(|shot| shot.last).collect();
        assert_eq!(last, [false, false, false, false, true]);
        assert_eq!(range.inside(), (false, Some(0)));
        range.click();
        assert_eq!(range.shots.len(), 5);
        assert_eq!(range.events, [Event::DryFired]);
    }

    #[test]
    fn a_click_that_comes_too_soon_is_not_lost() {
        let mut range = Range::new(&[]);
        for _ in 0..2 {
            range.go(FIRE, 1);
            range.go(NOTHING, 1);
        }
        assert_eq!(range.shots.len(), 1);
        range.go(NOTHING, 5);
        assert_eq!(range.shots.len(), 1);
        range.go(NOTHING, 1);
        assert_eq!(range.shots.len(), 2);
        assert!(range.shots[1].above > 0, "the gun was not back in line");
    }

    #[test]
    fn aiming_shoots_straighter() {
        let mut range = Range::new(&[]);
        let aiming = |command| Command {
            aiming: true,
            ..command
        };
        range.click();
        range.go(aiming(NOTHING), 10);
        range.go(aiming(FIRE), 1);
        let spread: Vec<_> = range.shots.iter().map(|shot| shot.spread).collect();
        assert_eq!(spread, [300, 20]);
    }

    #[test]
    fn a_reload_swaps_magazines_and_keeps_what_is_left() {
        let mut range = Range::new(&[2, 5]);
        range.click();
        assert_eq!(range.inside(), (true, Some(3)));
        range.tap();
        range.go(NOTHING, 29);
        assert_eq!(
            range.inside(),
            (true, Some(3)),
            "not before the stage is over"
        );
        range.go(NOTHING, 1);
        assert_eq!(range.inside(), (true, None));
        let coming = range.hands.magazine().map(|m| m.rounds);
        assert_eq!(coming, Some(5), "in the hand");
        range.go(NOTHING, 40);
        assert_eq!(range.inside(), (true, Some(5)));
        assert_eq!(range.spares(), [2, 3]);
        assert_eq!(range.hands.doing(), None, "the slide was not back");
    }

    #[test]
    fn an_empty_gun_needs_its_slide_let_forward() {
        let mut range = Range::new(&[5]);
        for _ in 0..5 {
            range.click();
        }
        range.tap();
        range.go(NOTHING, 70);
        assert_eq!(range.inside(), (false, Some(5)));
        range.click();
        assert_eq!(range.shots.len(), 5, "clicking does not break it off");
        range.go(NOTHING, 20);
        assert_eq!(range.inside(), (true, Some(4)));
        assert_eq!(range.spares(), [0]);
        range.tap();
        assert_eq!(range.events.last(), Some(&Event::NoMagazine));
    }

    #[test]
    fn an_interrupted_reload_stays_where_it_was() {
        let mut range = Range::new(&[5]);
        range.click();
        range.tap();
        range.go(NOTHING, 50);
        assert_eq!(range.inside(), (true, None));
        // The round that is ready can still be fired, and breaks it off.
        range.click();
        assert_eq!((range.shots.len(), range.inside()), (2, (false, None)));
        assert_eq!(range.hands.doing(), None);
        range.go(NOTHING, 200);
        assert_eq!(range.inside(), (false, None));
        // The other weapon does too.
        range.tap();
        range.go(NOTHING, 41);
        assert_eq!(range.inside(), (false, Some(5)));
        let other = Command {
            weapon: 1,
            ..NOTHING
        };
        range.go(other, 60);
        range.go(NOTHING, 60);
        assert_eq!(range.inside(), (false, Some(5)));
        range.tap();
        let stage = range.hands.doing().map(|doing| doing.stage);
        assert_eq!(stage, Some(Stage::SlideForward));
        range.go(NOTHING, 20);
        assert_eq!(range.inside(), (true, Some(4)));
    }

    #[test]
    fn holding_the_key_checks_and_does_not_reload() {
        let mut range = Range::new(&[5]);
        range.click();
        range.click();
        range.go(RELOAD, 300);
        range.go(NOTHING, 100);
        let magazine = Some(Fullness::AboutHalf);
        let stage = Stage::Check;
        assert_eq!(
            range.events,
            [Event::Checked { magazine }, Event::Handled { stage }]
        );
        assert_eq!(range.inside(), (true, Some(2)));
    }

    #[test]
    fn it_cannot_be_aimed_while_it_is_reloaded() {
        let mut range = Range::new(&[5]);
        let aiming = Command {
            aiming: true,
            ..NOTHING
        };
        range.go(aiming, 20);
        range.tap();
        range.go(aiming, 20);
        assert_eq!(range.hands.aimed(), 0.0);
        range.go(aiming, 100);
        assert_eq!(range.hands.aimed(), 1.0);
    }
}
