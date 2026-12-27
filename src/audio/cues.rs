//! When a raid makes which sound, worked out from the rules. Nothing here plays any, so all
//! of it is tested without a window.

use backup_sim::STEP_RATE;
use backup_sim::level::Surface;
use backup_sim::player::Stage;
use backup_sim::protocol::{Event, Snapshot};

/// Milliseconds from a shot, or a pump, until its case hits the floor.
const FALLS: u32 = 550;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The first weapon or the second.
    Gun(u8),
    Cases,
    Steps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cue {
    pub source: Source,
    pub name: &'static str,
}

/// A moment in a stage of handling a gun, in milliseconds.
#[derive(Clone, Copy)]
enum At {
    AfterStart(u32),
    /// So that the loudest part of a sound falls together with the end of the movement.
    BeforeEnd(u32),
}

#[derive(Debug, Default)]
pub struct Cues {
    /// Each with the step it is due at.
    waiting: Vec<(u64, Cue)>,
    /// The trigger is still back since the last shot, and clicks when it is let go.
    pulled: bool,
}

fn steps(ms: u32) -> u16 {
    ((ms * STEP_RATE + 500) / 1000) as u16
}

/// What is heard while hands do something. `shells` is whether they go in one by one.
fn during(stage: Stage, shells: bool) -> &'static [(&'static str, At)] {
    use At::{AfterStart, BeforeEnd};
    match stage {
        Stage::MagazineOut => &[("magazine_out", AfterStart(50))],
        Stage::MagazineIn => &[("magazine_in", BeforeEnd(132))],
        // Only those with a charging handle have the first of these.
        Stage::SlideForward => &[
            ("slide_back", BeforeEnd(204)),
            ("slide_forward", BeforeEnd(50)),
        ],
        Stage::Shell => &[("shell_in", BeforeEnd(128))],
        Stage::Pump => &[("pump", AfterStart(100))],
        Stage::Check if shells => &[("look_over", AfterStart(50))],
        Stage::Check => &[
            ("magazine_out", AfterStart(80)),
            ("magazine_in", BeforeEnd(200)),
        ],
        Stage::LookOver => &[("look_over", AfterStart(50))],
    }
}

impl Cues {
    /// What begins to sound at a step. `fire` is whether the trigger is held, and `shells`
    /// which guns throw those and not brass.
    pub fn step(
        &mut self,
        before: &Snapshot,
        now: &Snapshot,
        events: &[Event],
        fire: bool,
        shells: [bool; 2],
    ) -> Vec<Cue> {
        let hands = &now.player.hands;
        let out = hands.out();
        let shells = shells.get(usize::from(out)).is_some_and(|shells| *shells);
        let gun = |name| Cue {
            source: Source::Gun(out),
            name,
        };
        let mut cues = Vec::new();
        for event in events {
            match *event {
                Event::Footstep { surface } => cues.push(Cue {
                    source: Source::Steps,
                    name: match surface {
                        Surface::Concrete => "concrete_walk",
                        Surface::Metal => "metal_walk",
                        Surface::Wood => "wood_walk",
                    },
                }),
                Event::Fired { weapon, last, .. } => {
                    self.pulled = true;
                    cues.push(Cue {
                        source: Source::Gun(weapon),
                        // The slide stays back only where there is a magazine.
                        name: if last && !shells { "fire_last" } else { "fire" },
                    });
                }
                Event::DryFired => {
                    self.pulled = true;
                    cues.push(gun("dry_fire"));
                }
                Event::ModeChanged { .. } => cues.push(gun("selector")),
                Event::Ejected => {
                    let name = if shells { "shell" } else { "brass" };
                    let source = Source::Cases;
                    let due = now.step + u64::from(steps(FALLS));
                    self.waiting.push((due, Cue { source, name }));
                }
                // Heard while it happens, below, and not once it is done.
                Event::Handled { .. } => {}
                Event::Bumped { .. }
                | Event::Struck { .. }
                | Event::Checked { .. }
                | Event::Refused { .. } => {}
            }
        }
        if before.player.hands.out() != out && hands.loaded(out).is_some() {
            self.pulled = false;
            cues.push(gun("draw"));
        }
        if self.pulled && !fire {
            self.pulled = false;
            cues.push(gun("trigger"));
        }
        if let Some(doing) = hands.doing() {
            // `done` goes up by one with every step, so each is passed once.
            let last = doing.takes.saturating_sub(1);
            let is_now = |at: &At| {
                let at = match *at {
                    At::AfterStart(ms) => steps(ms),
                    At::BeforeEnd(ms) => doing.takes.saturating_sub(steps(ms)),
                };
                doing.done == at.clamp(1.min(last), last)
            };
            let due = during(doing.stage, shells).iter();
            cues.extend(due.filter(|(_, at)| is_now(at)).map(|(name, _)| gun(name)));
        }
        self.waiting.retain(|&(due, cue)| {
            if due <= now.step {
                cues.push(cue);
            }
            due > now.step
        });
        cues
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use backup_sim::level::rooms::test_room;
    use backup_sim::protocol::Command;
    use backup_sim::raid::Raid;

    use super::*;
    use crate::audio::bank::files;
    use crate::config::paths;
    use crate::content::kit::{Gun, Kit};

    /// What is heard, and at which step, when these commands are held for so many steps.
    fn hear(guns: [&'static str; 2], held: &[(Command, u64)]) -> Vec<(u64, Cue)> {
        let kit = Kit {
            weapons: guns.map(|gun| Some(Gun::plain(gun))),
            magazines: vec!["core:g9_magazine", "core:smg9_magazine"],
            shells: vec!["core:shells"],
        };
        let mut raid = Raid::new(test_room(1), 1, &kit.rules().unwrap());
        let shells = guns.map(|gun| gun.ends_with("bernard") || gun.ends_with("add"));
        let (mut cues, mut heard) = (Cues::default(), Vec::new());
        for (command, count) in held {
            for _ in 0..*count {
                let before = raid.snapshot();
                let events: Vec<_> = raid.step(command).into_iter().collect();
                let now = raid.snapshot();
                let new = cues.step(&before, &now, &events, command.fire, shells);
                heard.extend(new.into_iter().map(|cue| (now.step, cue)));
            }
        }
        heard
    }

    fn names(heard: &[(u64, Cue)]) -> Vec<&'static str> {
        heard.iter().map(|(_, cue)| cue.name).collect()
    }

    const NOTHING: Command = Command {
        forward: 0,
        right: 0,
        yaw: backup_sim::utils::angle::Turn(0),
        pitch: backup_sim::utils::angle::Turn(0),
        lean: 0,
        aiming: false,
        fire: false,
        mode: false,
        reload: false,
        look_over: false,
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

    #[test]
    fn a_shot_the_trigger_and_then_the_case() {
        // It has to be out first.
        let held = [(NOTHING, 60), (FIRE, 10), (NOTHING, 90)];
        let heard = hear(["weapons/g9", "weapons/smg9"], &held);
        assert_eq!(names(&heard), ["fire", "trigger", "brass"]);
        assert_eq!((heard[0].0, heard[1].0), (61, 71));
        assert_eq!(heard[2].0 - heard[0].0, 33);
    }

    #[test]
    fn an_empty_smg9_is_reloaded_with_everything_heard_once() {
        let held = [(FIRE, 200), (NOTHING, 60), (RELOAD, 5), (NOTHING, 200)];
        let heard = names(&hear(["weapons/smg9", "weapons/g9"], &held));
        let count = |name| heard.iter().filter(|heard| **heard == name).count();
        assert_eq!((count("fire"), count("fire_last")), (29, 1));
        let reload = ["magazine_out", "magazine_in", "slide_back", "slide_forward"];
        assert!(heard.ends_with(&reload), "{heard:?}");
        assert!(reload.iter().all(|name| count(name) == 1));
    }

    #[test]
    fn a_shotgun_is_pumped_and_filled_up() {
        let held = [(FIRE, 5), (NOTHING, 120), (RELOAD, 5), (NOTHING, 120)];
        let heard = names(&hear(["weapons/bernard", "weapons/add"], &held));
        // One takes the place of the shot, and one of the shell it began with in the barrel.
        for (name, expected) in [("fire", 1), ("pump", 1), ("shell", 1), ("shell_in", 2)] {
            let count = heard.iter().filter(|heard| **heard == name).count();
            assert_eq!(count, expected, "{name} in {heard:?}");
        }
    }

    #[test]
    fn nothing_is_asked_for_that_the_pack_does_not_have() {
        let pack = paths::core_pack().unwrap();
        let held = |command: Command| (command, 30);
        let all = [
            held(FIRE),
            (NOTHING, 90),
            (RELOAD, 5),
            (NOTHING, 200),
            (RELOAD, 40),
            (NOTHING, 100),
            held(Command {
                look_over: true,
                ..NOTHING
            }),
            (NOTHING, 160),
            held(Command {
                forward: 1,
                ..NOTHING
            }),
            held(Command {
                mode: true,
                ..NOTHING
            }),
            (
                Command {
                    fire: true,
                    weapon: 1,
                    ..NOTHING
                },
                90,
            ),
        ];
        let guns = ["g9", "smg9", "bernard", "add"];
        for (i, gun) in guns.iter().enumerate() {
            let other = guns[(i + 1) % 4];
            let folder = |name| match name {
                "g9" => "weapons/g9",
                "smg9" => "weapons/smg9",
                "bernard" => "weapons/bernard",
                _ => "weapons/add",
            };
            let heard = hear([folder(gun), folder(other)], &all);
            let in_folder = |name: &str| {
                let found = files(&pack.join(name)).unwrap();
                found.into_keys().collect::<BTreeSet<_>>()
            };
            let has = [gun, other].map(|name| in_folder(&format!("weapons/{name}/sounds")));
            let (cases, steps) = (in_folder("sounds/cases"), in_folder("sounds/steps"));
            assert!(names(&heard).contains(&"draw") && names(&heard).contains(&"look_over"));
            for (_, cue) in heard {
                let there = match cue.source {
                    Source::Gun(weapon) => &has[usize::from(weapon)],
                    Source::Cases => &cases,
                    Source::Steps => &steps,
                };
                // Only the SMG9 has a charging handle and a selector.
                let silent = matches!(cue.name, "slide_back" | "selector");
                assert!(silent || there.contains(cue.name), "{cue:?} of {gun}");
            }
        }
    }
}
