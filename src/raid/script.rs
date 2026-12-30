//! Playing by itself, for pictures and tests: what to press, and at which step.

use backup_sim::player::Posture;
use backup_sim::protocol::Command;

/// Steps for which a key is held, if it is not said, and to check what is loaded.
const SHORT: u64 = 3;
const LONG: u64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Fire,
    Mode,
    Reload,
    Aim,
    LookOver,
    /// Switch what shines on or off.
    Light,
    /// Turn the goggles down or up.
    Goggles,
    LeanLeft,
    LeanRight,
    /// Count what is in the magazine, and look into the chamber.
    Count,
    Chamber,
    Sight,
    Throw,
    Choose,
    Under,
    /// Aim with the other sight.
    Canted,
    /// Swing the magnifier aside, or back.
    Magnifier,
    /// A notch of the wheel for each step that it is held.
    WheelUp,
    WheelDown,
    /// The scope is set further, or nearer, by one step for each step that it is held.
    Further,
    Nearer,
    Fold,
    Strike,
    /// The other weapon comes out.
    Change,
    /// Ahead.
    Walk,
    Sprint,
    Jump,
    Crouch,
    Prone,
    /// Begin to search a body, or stop.
    Search,
    /// Open what one has, or close it.
    Inventory,
    /// Take everything that was found, as far as there is room.
    Take,
    /// Put down one thing in every step.
    Drop,
    /// Look at the nearest enemy, or at the way out once they are dead.
    Follow,
    /// Shoot at the nearest enemy in sight.
    Fight,
    /// Not be hurt, and not run out of rounds in magazines.
    Proof,
}

/// Each with its name, and the steps for which it is held.
const ACTS: [(&str, Act, u64); 37] = [
    ("fire", Act::Fire, SHORT),
    ("mode", Act::Mode, SHORT),
    ("reload", Act::Reload, SHORT),
    ("check", Act::Reload, LONG),
    ("aim", Act::Aim, LONG),
    ("look", Act::LookOver, SHORT),
    ("count", Act::Count, SHORT),
    ("chamber", Act::Chamber, SHORT),
    ("sight", Act::Sight, SHORT),
    ("canted", Act::Canted, SHORT),
    ("magnifier", Act::Magnifier, SHORT),
    ("wheel_up", Act::WheelUp, 1),
    ("wheel_down", Act::WheelDown, 1),
    ("further", Act::Further, 1),
    ("nearer", Act::Nearer, 1),
    ("fold", Act::Fold, SHORT),
    ("throw", Act::Throw, LONG),
    ("choose", Act::Choose, SHORT),
    ("under", Act::Under, SHORT),
    ("strike", Act::Strike, SHORT),
    ("light", Act::Light, SHORT),
    ("goggles", Act::Goggles, SHORT),
    ("left", Act::LeanLeft, LONG),
    ("right", Act::LeanRight, LONG),
    ("change", Act::Change, SHORT),
    ("walk", Act::Walk, LONG),
    ("sprint", Act::Sprint, LONG),
    ("jump", Act::Jump, SHORT),
    ("crouch", Act::Crouch, LONG),
    ("prone", Act::Prone, LONG),
    ("search", Act::Search, SHORT),
    ("inventory", Act::Inventory, SHORT),
    ("take", Act::Take, SHORT),
    ("drop", Act::Drop, 1),
    ("follow", Act::Follow, LONG),
    ("fight", Act::Fight, LONG),
    ("proof", Act::Proof, LONG),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Press {
    from: u64,
    act: Act,
    until: u64,
}

/// Such as `20:fire,40:fire*30,90:reload`, where the last number is how long it is held.
/// While there is one, every frame is one step, so that a picture of a frame is always the
/// same.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script(Vec<Press>);

impl Script {
    /// Add what is pressed at `step` to a command. The wheel turns a sight up with 1.
    pub fn press(&self, step: u64, command: &mut Command) {
        let (mut changes, mut switched, mut turned) = (0, 0, 0);
        for press in self.0.iter().filter(|press| press.from <= step) {
            let on = step < press.until;
            match press.act {
                Act::Fire => command.fire |= on,
                Act::Mode => command.mode |= on,
                Act::Reload => command.reload |= on,
                Act::Aim => command.aiming |= on,
                Act::LookOver => command.look_over |= on,
                Act::Count => command.count |= on,
                Act::Chamber => command.chamber |= on,
                Act::Sight => command.adjust |= on,
                Act::Canted => command.canted |= on,
                Act::Magnifier => command.magnifier |= on,
                Act::WheelUp => command.turn += i8::from(on),
                Act::WheelDown => command.turn -= i8::from(on),
                Act::Further => command.elevate += i8::from(on),
                Act::Nearer => command.elevate -= i8::from(on),
                Act::Fold => command.fold |= on,
                Act::Throw => command.throw |= on,
                Act::Choose => command.choose |= on,
                Act::Under => command.under |= on,
                Act::Strike => command.strike |= on,
                Act::LeanLeft => command.lean -= i8::from(on),
                Act::LeanRight => command.lean += i8::from(on),
                Act::Change => changes += 1,
                Act::Light => switched += 1,
                Act::Goggles => turned += 1,
                Act::Walk => command.forward |= i8::from(on),
                Act::Sprint => {
                    command.forward |= i8::from(on);
                    command.sprint |= on;
                }
                Act::Crouch if on => command.posture = Posture::Crouching,
                Act::Prone if on => command.posture = Posture::Prone,
                Act::Crouch | Act::Prone => {}
                Act::Jump => command.jump |= on,
                // Those are not for the rules.
                Act::Search
                | Act::Inventory
                | Act::Take
                | Act::Drop
                | Act::Follow
                | Act::Fight
                | Act::Proof => {}
            }
        }
        command.weapon ^= changes % 2;
        command.light ^= switched % 2 == 1;
        command.goggles ^= turned % 2 == 1;
    }

    /// Whether to look at whatever matters most at `step`.
    pub fn follows(&self, step: u64) -> bool {
        self.is_down(Act::Follow, step)
    }

    /// Whether to shoot at who is in sight.
    pub fn fights(&self, step: u64) -> bool {
        self.is_down(Act::Fight, step)
    }

    /// Whether nothing can happen to the player.
    pub fn is_proof(&self, step: u64) -> bool {
        self.is_down(Act::Proof, step)
    }

    fn is_down(&self, act: Act, step: u64) -> bool {
        let on = |press: &Press| (press.from..press.until).contains(&step);
        let mut presses = self.0.iter();
        presses.any(|press| press.act == act && on(press))
    }

    /// Whether the key for searching goes down at `step`.
    pub fn searches(&self, step: u64) -> bool {
        self.goes_down(Act::Search, step)
    }

    /// The same for the inventory.
    pub fn opens(&self, step: u64) -> bool {
        self.goes_down(Act::Inventory, step)
    }

    /// Whether to take what was found at `step`.
    pub fn takes(&self, step: u64) -> bool {
        self.goes_down(Act::Take, step)
    }

    /// Whether to put down something at `step`, while one looks at what one has.
    pub fn drops(&self, step: u64) -> bool {
        self.is_down(Act::Drop, step)
    }

    fn goes_down(&self, act: Act, step: u64) -> bool {
        let mut presses = self.0.iter();
        presses.any(|press| press.act == act && press.from == step)
    }
}

fn press(text: &str) -> Option<Press> {
    let (from, act) = text.trim().split_once(':')?;
    let (act, held) = match act.split_once('*') {
        Some((act, held)) => (act, Some(held.parse().ok()?)),
        None => (act, None),
    };
    let from = from.parse().ok()?;
    let (_, act, usual) = ACTS.into_iter().find(|(name, ..)| *name == act)?;
    Some(Press {
        from,
        act,
        until: held.unwrap_or(usual).checked_add(from)?,
    })
}

impl std::str::FromStr for Script {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let presses = text.split(',').map(|part| {
            press(part).ok_or_else(|| {
                let names = ACTS.map(|(name, ..)| name).join(", ");
                format!("{part:?} is not a step and one of {names}, as in 20:fire or 20:fire*30")
            })
        });
        presses.collect::<Result<_, _>>().map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presses_at_the_steps_it_says() {
        let script: Script = "5:fire, 10:check,50:change".parse().unwrap();
        let at = |step| {
            let mut command = Command::default();
            script.press(step, &mut command);
            (command.fire, command.reload, command.weapon)
        };
        assert_eq!((at(4), at(5)), ((false, false, 0), (true, false, 0)));
        assert_eq!((at(8), at(39)), ((false, false, 0), (false, true, 0)));
        assert_eq!((at(40), at(50)), ((false, false, 0), (false, false, 1)));
        let script: Script = "5:fire*20,10:left".parse().unwrap();
        let mut command = Command::default();
        script.press(24, &mut command);
        assert_eq!((command.fire, command.lean), (true, -1));
        script.press(25, &mut Command::default());
        let script: Script = "5:drop*3".parse().unwrap();
        let drops: Vec<u64> = (0..20).filter(|step| script.drops(*step)).collect();
        assert_eq!(drops, [5, 6, 7]);
        for wrong in ["fire", "x:fire", "5:dance", "5:fire,", "5:fire*x"] {
            assert!(wrong.parse::<Script>().is_err(), "{wrong}");
        }
    }
}
