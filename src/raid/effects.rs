//! What is seen of handling a weapon beside the weapon itself, worked out from events.

use std::borrow::Cow;

use backup_sim::STEP;
use backup_sim::player::{Fullness, Magazine, Stage};
use backup_sim::protocol::{Event, Harm, Why};

use crate::content::words;

/// Steps for which the muzzle flashes.
const FLASHES: u64 = 3;
/// Seconds until something that snapped into place is still again.
const NUDGING: f32 = 0.12;
/// Seconds that knees take to give way and straighten, and how fast one has to come down for
/// them to give way all the way, in metres a second.
const LANDING: f32 = 0.28;
const HARD: f32 = 9.0;
/// Seconds for which words stay.
const SAID_FOR: f32 = 1.6;
/// What whoever walks on two broken legs is told, once until they are mended, and for how long.
/// The game puts in the key.
const HOBBLES: &str = "Both legs are broken: walking hurts. [Lie down] to crawl";
const HOBBLES_FOR: f32 = 5.0;

#[derive(Clone, Copy, Debug)]
struct Shot {
    number: u32,
    step: u64,
    weapon: u8,
    last: bool,
}

#[derive(Debug, Default)]
pub struct Effects {
    shot: Option<Shot>,
    shots: u32,
    /// Seconds left, and how strong it is.
    nudged: (f32, f32),
    /// The same for coming down from a jump.
    landed: (f32, f32),
    said: Option<(Cow<'static, str>, f32)>,
    /// They know why walking hurts.
    has_hobbled: bool,
    /// How many ways out are open, or were when there were some.
    ways_out: usize,
}

impl Effects {
    /// So many ways out are open now.
    pub fn count_ways_out(&mut self, open: usize) {
        if open > 0 {
            self.ways_out = open;
        }
    }

    /// Take in what happened at a step.
    pub fn follow(&mut self, event: &Event, step: u64) {
        match *event {
            Event::Fired { weapon, last, .. } => {
                self.shots += 1;
                self.shot = Some(Shot {
                    number: self.shots,
                    step,
                    weapon,
                    last,
                });
            }
            Event::Landed { speed, .. } => {
                self.landed = (LANDING, (speed / HARD).min(1.0));
            }
            Event::Hurt {
                how: Harm::Quake, ..
            } => self.landed = (LANDING, 1.0),
            Event::DryFired => self.nudged = (NUDGING, -0.3),
            // The gun meets something.
            Event::Knocked { .. }
            | Event::Wounded {
                how: Harm::Blow, ..
            } => self.nudged = (NUDGING, 1.0),
            Event::Handled { stage } => match stage {
                Stage::MagazineIn => self.nudged = (NUDGING, 1.0),
                Stage::SlideForward => self.nudged = (NUDGING, -1.0),
                Stage::Shell => self.nudged = (NUDGING, 0.7),
                Stage::MagazineOut
                | Stage::Pump
                | Stage::Check
                | Stage::LookOver
                | Stage::Count
                | Stage::Chamber
                | Stage::Adjust
                | Stage::Cant
                | Stage::Swing
                | Stage::Fold
                | Stage::Strike => {}
            },
            Event::Checked { magazine } => self.say(match magazine {
                None => "No magazine",
                Some(Fullness::Empty) => "Empty",
                Some(Fullness::NearlyEmpty) => "Nearly empty",
                Some(Fullness::AboutHalf) => "About half",
                Some(Fullness::NearlyFull) => "Nearly full",
                Some(Fullness::Full) => "Full",
            }),
            Event::Counted { magazine } => match magazine {
                None => self.say("No magazine"),
                Some(Magazine { rounds, holds, .. }) => self.say(format!("{rounds} of {holds}")),
            },
            Event::ChamberSeen { round, spent } => match round {
                Some(kind) => self.say(format!("Chamber: {}", words::round(kind))),
                None if spent => self.say("Chamber: empty case"),
                None => self.say("Chamber: empty"),
            },
            Event::Beneath { is_under } => self.say(match is_under {
                true => "Launcher",
                false => "Rifle",
            }),
            Event::ModeChanged { mode } => self.say(words::mode(mode)),
            // Nothing at all would look like a fault.
            Event::Refused { why } => {
                if why == Why::OnSafe {
                    self.nudged = (NUDGING, -0.3);
                }
                self.say(match why {
                    Why::NoWeapon => "No weapon",
                    Why::Incomplete => "A part is missing",
                    Why::OnSafe => "On safe",
                    Why::NoRoom => "Too close",
                    Why::Empty => "Empty",
                    Why::NoMagazine => "No magazine",
                    Why::SlideBack => "Not loaded",
                    Why::Reloading => "Reloading",
                    Why::Full => "Full",
                    Why::NoSpare => "No spare magazine",
                    Why::NoGrenades => "No grenades in your vest or backpack",
                    Why::NoShells => "No shells",
                    Why::NoLauncher => "No launcher under this gun",
                    Why::NothingToSet => "Nothing to set on this sight",
                    Why::NothingToFold => "This stock does not fold",
                    Why::Lying => "Not while lying down",
                })
            }
            // Only the drawn gun knows what its sight has: the scene says it.
            Event::SightSet { .. } => {}
            // It stands in the glass.
            Event::Ranged { .. } => {}
            Event::PortalOpened => self.say(match self.ways_out {
                2 => "Two ways out have opened",
                3 => "Three ways out have opened",
                4 => "Four ways out have opened",
                5 => "Five ways out have opened",
                _ => "A way out has opened",
            }),
            Event::WaveComes { number } => self.say(match number {
                1 => "Wave 1",
                2 => "Wave 2",
                3 => "Wave 3",
                4 => "Wave 4",
                5 => "Wave 5",
                6 => "Wave 6",
                7 => "Wave 7",
                8 => "Wave 8",
                9 => "Wave 9",
                10 => "Wave 10",
                _ => "The next wave",
            }),
            // The scene knows their name.
            Event::BossComes { .. } => {}
            Event::PortalCloses => self.say(match self.ways_out {
                0 | 1 => "The way out is closing",
                _ => "The ways out are closing",
            }),
            Event::PortalClosed => self.say(match self.ways_out {
                0 | 1 => "The way out has closed",
                _ => "The ways out have closed",
            }),
            Event::FloodComes => self.say("They are all coming"),
            Event::Treated => {
                self.has_hobbled = false;
                self.say("That helped");
            }
            Event::Hobbled { .. } if !self.has_hobbled => {
                self.has_hobbled = true;
                self.said = Some((HOBBLES.into(), HOBBLES_FOR));
            }
            Event::GrenadeChosen { kind, left } => {
                self.say(format!("{} x{left}", words::grenade(kind)));
            }
            Event::Cooks { .. } => self.say("The lever is off"),
            Event::Unpinned { .. } => self.say("The pin is back in"),
            Event::Pinned { kind } => self.say(words::grenade(kind)),
            Event::Thrown { .. }
            | Event::Bounced { .. }
            | Event::Rolled { .. }
            | Event::Exploded { .. }
            | Event::Enemy { .. }
            | Event::Wounded { .. }
            | Event::Crossfire { .. }
            | Event::Hurt { .. }
            | Event::Hobbled { .. }
            | Event::Fell { .. }
            | Event::Escaped
            | Event::Swung
            | Event::Footstep { .. }
            | Event::Jumped
            | Event::Bumped { .. }
            | Event::Lobbed { .. }
            | Event::Burst { .. }
            | Event::Struck { .. }
            | Event::Traced { .. }
            | Event::Ejected => {}
        }
    }

    /// Tell the player something for a moment.
    pub fn say(&mut self, words: impl Into<Cow<'static, str>>) {
        self.said = Some((words.into(), SAID_FOR));
    }

    /// Let `delta` seconds pass.
    pub fn update(&mut self, delta: f32) {
        self.nudged.0 = (self.nudged.0 - delta).max(0.0);
        self.landed.0 = (self.landed.0 - delta).max(0.0);
        let said = self.said.take().map(|(words, left)| (words, left - delta));
        self.said = said.filter(|(_, left)| *left > 0.0);
    }

    /// The number of the last shot.
    pub fn shots(&self) -> u32 {
        self.shots
    }

    /// Steps since the last shot from the weapon that is out, and whether that left the
    /// slide back.
    pub fn fired(&self, step: u64, out: u8) -> Option<(u64, bool)> {
        let shot = self.shot.filter(|shot| shot.weapon == out)?;
        Some((step.saturating_sub(shot.step), shot.last))
    }

    /// The number of the shot that flashes at this step.
    pub fn flash(&self, step: u64) -> Option<u32> {
        let shot = self.shot?;
        (step.saturating_sub(shot.step) < FLASHES).then_some(shot.number)
    }

    /// How brightly the flash lights the room, from 1 to 0.
    pub fn light(&self, step: u64) -> f32 {
        let ago = self
            .shot
            .map_or(FLASHES, |shot| step.saturating_sub(shot.step));
        1.0 - ago.min(FLASHES) as f32 / FLASHES as f32
    }

    pub fn nudged(&self) -> f32 {
        let (left, much) = self.nudged;
        left / NUDGING * much
    }

    /// How far the knees give way, from 0 to 1.
    pub fn dipped(&self) -> f32 {
        let (left, much) = self.landed;
        (left / LANDING * std::f32::consts::PI).sin().max(0.0) * much
    }

    pub fn said(&self) -> Option<&str> {
        self.said.as_ref().map(|(words, _)| words.as_ref())
    }
}

/// Never shorter than the flash of a shot, or a slow frame would hide it.
const _: () = assert!(FLASHES as f32 * STEP >= 1.0 / 30.0);
