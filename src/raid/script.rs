//! Playing by itself, for pictures and tests: what to press, and at which step.

use backup_sim::protocol::Command;

/// Steps for which a key is held, for a short press and a long one.
const SHORT: u64 = 3;
const LONG: u64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Fire,
    Reload,
    Check,
    /// The other weapon comes out.
    Change,
}

/// Such as `20:fire,40:fire,60:reload`. While there is one, every frame is one step, so that
/// a picture of a frame is always the same.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script(Vec<(u64, Act)>);

impl Script {
    /// Add what is pressed at `step` to a command.
    pub fn press(&self, step: u64, command: &mut Command) {
        let pressed = |wanted, during: u64| {
            let mut acts = self.0.iter();
            acts.any(|(at, act)| *act == wanted && (*at..at + during).contains(&step))
        };
        command.fire |= pressed(Act::Fire, SHORT);
        command.reload |= pressed(Act::Reload, SHORT) || pressed(Act::Check, LONG);
        let changes = self
            .0
            .iter()
            .filter(|(at, act)| *act == Act::Change && *at <= step);
        if changes.count() % 2 == 1 {
            command.weapon ^= 1;
        }
    }
}

impl std::str::FromStr for Script {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let act = |part: &str| {
            let (step, act) = part.trim().split_once(':')?;
            let act = match act {
                "fire" => Act::Fire,
                "reload" => Act::Reload,
                "check" => Act::Check,
                "change" => Act::Change,
                _ => return None,
            };
            Some((step.parse().ok()?, act))
        };
        let acts = text.split(',').map(|part| {
            act(part).ok_or_else(|| {
                format!("{part:?} is not a step and fire, reload, check or change, as in 20:fire")
            })
        });
        acts.collect::<Result<_, _>>().map(Self)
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
        for wrong in ["fire", "x:fire", "5:jump", "5:fire,"] {
            assert!(wrong.parse::<Script>().is_err(), "{wrong}");
        }
    }
}
