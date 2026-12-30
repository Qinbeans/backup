//! What comes back of a shot from the walls around whoever fired it. All guns share it.

use std::collections::BTreeMap;

use backup_sim::STEP_RATE;
use backup_sim::level::Level;
use backup_sim::utils::vec3::Vec3;

use super::bank::{Bank, loudness};
use crate::logging::events;
use space::{Kind, Space};

mod space;

/// Where its recordings are in the core pack. Each of them is heard once at a time.
pub const FOLDER: &str = "sounds/echo";
/// How many of them can be heard at once, and so how many recordings there are of each.
pub const MOST: usize = 4;
/// Steps that have to be between two of them, unless the later one is much louder.
const GAP: u64 = 5;
/// How loud one is at least beside its shot during a burst, when the last ones still ring.
const LEAST: f32 = 0.3;
/// How far in metres somebody has to go before it is looked again what is around them.
const MOVED: f32 = 1.0;
/// How quickly it gets quieter with the distance, beside the shot itself, which has a 1.
const SPREADS: f32 = 0.6;
/// How much of it gets out to somebody in the open.
const OUTSIDE: f32 = 0.35;
/// How loud it is after a silencer, beside that of an open shot which is as loud.
const SOFT: f32 = 0.25;

impl Kind {
    fn name(self, is_soft: bool) -> &'static str {
        match (self, is_soft) {
            (Self::Room, false) => "room",
            (Self::Room, true) => "room_soft",
            (Self::Tunnel, false) => "tunnel",
            (Self::Tunnel, true) => "tunnel_soft",
            (Self::Vault, false) => "vault",
            (Self::Vault, true) => "vault_soft",
            (Self::Hall, false) => "hall",
            (Self::Hall, true) => "hall_soft",
        }
    }

    /// How loud it is beside the shot.
    fn loud(self) -> f32 {
        match self {
            Self::Room => 0.40,
            Self::Tunnel => 0.42,
            Self::Vault => 0.42,
            Self::Hall => 0.45,
        }
    }

    /// Seconds until it is only a third as loud, as `art/sounds/source/echo.py` makes them.
    fn fades(self, is_soft: bool) -> f32 {
        let open = match self {
            Self::Room => 0.055,
            Self::Tunnel => 0.17,
            Self::Vault => 0.21,
            Self::Hall => 0.30,
        };
        if is_soft { open * 0.45 } else { open }
    }
}

/// One that was begun.
#[derive(Clone, Copy, Debug)]
struct Tail {
    begun: u64,
    loud: f32,
    /// In steps.
    fades: f32,
}

impl Tail {
    fn left(&self, step: u64) -> f32 {
        self.loud * (-(step.saturating_sub(self.begun) as f32) / self.fades).exp()
    }
}

/// Those that can still be heard. In a burst a new one only makes up for what has faded of the
/// others, so that together they are never much louder than one.
#[derive(Default)]
struct Ringing {
    tails: [Option<Tail>; MOST],
    next: usize,
}

impl Ringing {
    /// How loud all of them are together.
    fn left(&self, step: u64) -> f32 {
        let all = self.tails.iter().flatten().map(|tail| tail.left(step));
        all.map(|left| left * left).sum::<f32>().sqrt()
    }

    /// How loud one more is to be that would be so loud by itself, if it is to be heard at all.
    fn begin(&mut self, step: u64, loud: f32, fades: f32) -> Option<f32> {
        let left = self.left(step);
        let last = self.tails.iter().flatten().map(|tail| tail.begun).max();
        let is_soon = last.is_some_and(|last| step < last + GAP);
        // What is so much quieter than the rest would only push one of them out.
        if loud <= 0.0 || (is_soon && loud < left * 2.0) || loud < left * LEAST {
            return None;
        }
        let loud = (loud * loud - left * left)
            .max(0.0)
            .sqrt()
            .max(loud * LEAST);
        self.tails[self.next] = Some(Tail {
            begun: step,
            loud,
            fades: fades * STEP_RATE as f32,
        });
        self.next = (self.next + 1) % MOST;
        Some(loud)
    }
}

/// Who fires, by their number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shooter {
    Player(u8),
    Enemy(u8),
}

/// A shot that may have an echo.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub step: u64,
    pub by: Shooter,
    /// Where the head of whoever fires is.
    pub at: Vec3,
    /// From where it is heard, to the right, up and ahead. Without it, it is the player's own.
    pub from: Option<Vec3>,
    /// How loud the shot is right beside it, with everything else at 1.
    pub loud: f32,
    pub is_soft: bool,
}

#[derive(Default)]
pub struct Echoes {
    /// For the player's own shots, and for those of all others, so that neither pushes the other out.
    banks: [Bank; 2],
    ringing: [Ringing; 2],
    /// What was around somebody, and where they were then.
    known: BTreeMap<Shooter, (Vec3, Option<Space>)>,
}

impl Echoes {
    pub fn new(banks: [Bank; 2]) -> Self {
        Self {
            banks,
            ..Self::default()
        }
    }

    fn around(&mut self, level: &Level, who: Shooter, at: Vec3) -> Option<Space> {
        if let Some((then, space)) = self.known.get(&who)
            && (*then - at).length() < MOVED
        {
            return *space;
        }
        let space = Space::around(level, at);
        self.known.insert(who, (at, space));
        space
    }

    /// Which one a shot has and how loud, if any. `ears` are the player's, with their number.
    fn choose(
        &mut self,
        level: &Level,
        shot: &Shot,
        ears: (Shooter, Vec3),
    ) -> Option<(&'static str, f32)> {
        let space = self.around(level, shot.by, shot.at)?;
        let mut loud = shot.loud * space.kind.loud() * space.shut;
        if shot.is_soft {
            loud *= SOFT;
        }
        if let Some(from) = shot.from {
            loud *= loudness(from.length()).powf(SPREADS);
            if self.around(level, ears.0, ears.1).is_none() {
                loud *= OUTSIDE;
            }
        }
        let ringing = &mut self.ringing[usize::from(shot.from.is_some())];
        let loud = ringing.begin(shot.step, loud, space.kind.fades(shot.is_soft))?;
        Some((space.kind.name(shot.is_soft), loud))
    }

    /// Let the place answer to a shot. `volume` is how loud the player has set all sounds.
    pub fn answer(&mut self, level: &Level, shot: &Shot, ears: (Shooter, Vec3), volume: f32) {
        let Some((name, loud)) = self.choose(level, shot, ears) else {
            return;
        };
        let bank = &self.banks[usize::from(shot.from.is_some())];
        let played = match shot.from {
            Some(from) => bank.play_towards(name, volume * loud, from),
            None => bank.play(name, volume * loud),
        };
        if played {
            tracing::debug!(
                event = events::SOUND_PLAYED,
                sound = "echo",
                place = name,
                loud
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Block;

    use super::*;

    const ME: Shooter = Shooter::Player(0);

    /// A hall below the ground, and where one stands in it.
    fn hall() -> (Level, Vec3) {
        let mut level = Level::filled([80, 24, 60], Block::Concrete);
        level.fill([2, 2, 2], [78, 22, 58], Block::Air);
        (level, Vec3::new(20.0, 2.6, 15.0))
    }

    fn shot(step: u64, at: Vec3) -> Shot {
        Shot {
            step,
            by: ME,
            at,
            from: None,
            loud: 1.0,
            is_soft: false,
        }
    }

    #[test]
    fn a_burst_is_hardly_louder_than_a_shot() {
        let (level, at) = hall();
        let mut echoes = Echoes::default();
        let one = echoes.choose(&level, &shot(0, at), (ME, at)).unwrap().1;
        let mut begun = 1;
        // 900 rounds a minute, for five seconds.
        for step in (4..300).step_by(4) {
            let next = echoes.choose(&level, &shot(step, at), (ME, at));
            begun += usize::from(next.is_some());
            assert!(next.is_none_or(|(_, loud)| loud < one), "at {step}");
            let left = echoes.ringing[0].left(step);
            assert!(left < one * 1.1, "{left} beside {one} at {step}");
        }
        assert!((20..=300 / GAP as usize).contains(&begun), "{begun}");
        assert!(echoes.ringing[0].tails.len() <= MOST);
    }

    #[test]
    fn a_silenced_shot_has_only_a_little_of_it() {
        let (level, at) = hall();
        let open = Echoes::default().choose(&level, &shot(0, at), (ME, at));
        let soft = Shot {
            is_soft: true,
            ..shot(0, at)
        };
        let soft = Echoes::default().choose(&level, &soft, (ME, at));
        let ((open, loud), (soft, less)) = (open.unwrap(), soft.unwrap());
        assert_eq!((open, soft), ("hall", "hall_soft"));
        assert!(less < loud * 0.5, "{less} beside {loud}");
        assert!(Kind::Hall.fades(true) < Kind::Hall.fades(false) * 0.5);
    }

    #[test]
    fn those_of_others_are_quieter_from_afar() {
        let (level, at) = hall();
        let from = |away: f32| {
            let theirs = Shot {
                by: Shooter::Enemy(3),
                from: Some(Vec3::new(away, 0.0, 0.0)),
                ..shot(0, at)
            };
            let heard = Echoes::default().choose(&level, &theirs, (ME, at));
            heard.map_or(0.0, |(_, loud)| loud)
        };
        assert!(from(5.0) > from(15.0) && from(15.0) > from(30.0));
        assert!(from(30.0) > 0.0 && from(60.0) == 0.0);
    }

    #[test]
    fn outside_there_is_none() {
        let mut level = Level::filled([80, 24, 60], Block::Air);
        level.fill([0, 0, 0], [80, 2, 60], Block::Grass);
        level.has_sky = true;
        level.goes_on = true;
        let at = Vec3::new(20.0, 2.6, 15.0);
        let heard = Echoes::default().choose(&level, &shot(0, at), (ME, at));
        assert_eq!(heard, None);
    }

    #[test]
    fn there_are_as_many_recordings_as_may_ring() {
        let folder = crate::config::paths::core_pack().unwrap().join(FOLDER);
        let files = crate::audio::bank::files(&folder).unwrap();
        for kind in [Kind::Room, Kind::Tunnel, Kind::Vault, Kind::Hall] {
            for is_soft in [false, true] {
                let name = kind.name(is_soft);
                assert_eq!(files.get(name).map(Vec::len), Some(MOST), "{name}");
            }
        }
    }
}
