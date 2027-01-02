//! Guns and somebody to try them out, for tests.

use super::{
    Again, Hands, Loading, Loadout, Magazine, Magazines, Mixed, Mode, Recoil, Round, Shot, Weapon,
};
use crate::protocol::{Command, Event};
use crate::utils::angle::Turn;

const MAGAZINE: Magazine = Magazine {
    kind: 0,
    holds: 5,
    rounds: 5,
    round: 0,
    mixed: Mixed::NONE,
    change: 100,
    raise: 100,
    id: None,
};
pub const BALL: Round = Round {
    kind: 0,
    pellets: 1,
    pattern: [0; 2],
    damage: 40,
    penetration: 20,
    kick: 100,
    speed: 360,
    noise: 36,
    muffled: false,
    slows: 0,
    traces: [0; 2],
    bursts: None,
};
pub const PISTOL: Weapon = Weapon {
    aim_steps: 10,
    draw: 11,
    stow: 11,
    magazine: MAGAZINE,
    loading: Loading::Magazines {
        out: 30,
        back_in: 40,
        slide_forward: 20,
    },
    selector: [Some(Mode::Semi), None, None, None],
    between_shots: 9,
    recoil: Recoil {
        up: 200,
        side: 50,
        recover: 10,
    },
    spread: [300, 20],
    rounds: [Some(BALL), None, None, None, None, None, None, None],
    check: 50,
    settings: 1,
    ranges: 1,
    finds: 0,
    seen: 100,
    grip: 0,
    barrel: 0,
    is_whole: true,
    fold: None,
    again: None,
    canted: None,
    magnifier: None,
    swing: None,
    grams: 900,
};
pub const AUTOMATIC: Weapon = Weapon {
    selector: [Some(Mode::Auto), Some(Mode::Semi), None, None],
    between_shots: 4,
    ..PISTOL
};
/// Whoever keeps pulling its trigger on semi fires again, not as fast as on auto.
pub const DOUBLE: Weapon = Weapon {
    selector: [
        Some(Mode::Semi),
        Some(Mode::Auto),
        Some(Mode::Burst(2)),
        Some(Mode::Safe),
    ],
    again: Some(Again {
        between_shots: 6,
        recoil: 150,
        spread: [120, 200],
    }),
    ..AUTOMATIC
};
/// Its bolt is worked by hand after each shot.
pub const BOLT: Weapon = Weapon {
    selector: [Some(Mode::Safe), Some(Mode::Bolt), None, None],
    ..PISTOL
};
pub const PUMP: Weapon = Weapon {
    magazine: Magazine {
        kind: 0,
        holds: 3,
        rounds: 3,
        round: 0,
        mixed: Mixed::NONE,
        change: 100,
        raise: 100,
        id: None,
    },
    loading: Loading::Shells { each: 15, pump: 24 },
    selector: [Some(Mode::Pump), None, None, None],
    rounds: [
        Some(Round {
            pellets: 9,
            pattern: [100; 2],
            ..BALL
        }),
        // A slug, which kicks more.
        Some(Round {
            kind: 1,
            kick: 120,
            ..BALL
        }),
        None,
        None,
        None,
        None,
        None,
        None,
    ],
    ..PISTOL
};

pub const NOTHING: Command = Command {
    forward: 0,
    right: 0,
    yaw: Turn(0),
    pitch: Turn(0),
    lean: 0,
    posture: crate::player::Posture::Standing,
    sprint: false,
    jump: false,
    light: false,
    goggles: false,
    aiming: false,
    fire: false,
    mode: false,
    reload: false,
    look_over: false,
    count: false,
    chamber: false,
    adjust: false,
    canted: false,
    magnifier: false,
    turn: 0,
    elevate: 0,
    fold: false,
    strike: false,
    throw: false,
    choose: false,
    under: false,
    weapon: 0,
};
pub const FIRE: Command = Command {
    fire: true,
    ..NOTHING
};
pub const RELOAD: Command = Command {
    reload: true,
    ..NOTHING
};
pub const AIM: Command = Command {
    aiming: true,
    ..NOTHING
};
pub const OTHER: Command = Command {
    weapon: 1,
    ..NOTHING
};

pub struct Range {
    pub hands: Hands,
    pub shots: Vec<Shot>,
    pub events: Vec<Event>,
}

impl Range {
    /// With two pistols, and magazines with this many rounds.
    pub fn new(spares: &[u8]) -> Self {
        Self::with([PISTOL; 2], spares)
    }

    /// There are four shells too.
    pub fn with(weapons: [Weapon; 2], spares: &[u8]) -> Self {
        let spares = spares.iter().map(|&rounds| Magazine { rounds, ..MAGAZINE });
        let hands = Hands::new(&Loadout {
            weapons: weapons.map(Some),
            magazines: Magazines::new(spares),
            shells: std::array::from_fn(|kind| if kind == 0 { 4 } else { 0 }),
            ..Loadout::default()
        });
        let mut range = Self {
            hands,
            shots: Vec::new(),
            events: Vec::new(),
        };
        range.go(NOTHING, 20);
        range
    }

    pub fn go(&mut self, command: Command, steps: u16) {
        for _ in 0..steps {
            let shot = self.hands.step(&command, &mut self.events);
            self.shots.extend(shot);
        }
    }

    pub fn click(&mut self) {
        self.go(FIRE, 2);
        self.go(NOTHING, 10);
    }

    pub fn tap(&mut self) {
        self.go(RELOAD, 3);
        self.go(NOTHING, 1);
    }

    /// Whether the first weapon has a round to fire, and how many are in its magazine.
    pub fn inside(&self) -> (bool, Option<u8>) {
        let loaded = self.hands.loaded(0).unwrap();
        (loaded.chambered, loaded.magazine.map(|m| m.rounds))
    }

    pub fn spares(&self) -> Vec<u8> {
        let mut all: Vec<_> = self.hands.magazines().iter().map(|m| m.rounds).collect();
        all.sort_unstable();
        all
    }
}
