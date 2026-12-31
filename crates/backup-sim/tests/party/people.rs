//! Who is in these raids, and where.

use backup_sim::enemies::{Attack, HitBox, HitBoxes, Kind, Wits};
use backup_sim::health::{Armour, Health, Limb};
use backup_sim::level::collision::Body;
use backup_sim::level::{Block, Level};
use backup_sim::party::MOST_PLAYERS;
use backup_sim::player::{
    Loading, Loadout, Magazine, Magazines, Mixed, Mode, Recoil, Round, Weapon,
};
use backup_sim::protocol::{Command, Commands, Event, Told};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// The way that an enemy faces who looks towards +z, where the players are.
pub const SOUTH: Turn = Turn(1 << 15);

/// Somebody with a gun who belongs to nobody.
pub fn gunner() -> Kind {
    let part = |limb, low: f32, high: f32| {
        let (from, to) = (Vec3::new(-0.2, low, -0.2), Vec3::new(0.2, high, 0.2));
        HitBox::new(limb, from, to)
    };
    Kind {
        faction: None,
        body: Body {
            half_width: 0.3,
            height: 1.8,
        },
        eyes: 1.6,
        boxes: HitBoxes::new([
            part(Limb::Head, 1.5, 1.8),
            part(Limb::Torso, 0.8, 1.5),
            part(Limb::LeftLeg, 0.0, 0.8),
        ]),
        health: Health::new([35, 80, 30, 30, 35, 35], [Armour::default(); 4]),
        roams: 0.9,
        hunts: 2.4,
        turns: 730,
        strides: Kind::STRIDES,
        weaves: 0,
        flinches: 0,
        staggers: Kind::STAGGERS,
        sees: 30.0,
        sees_in_dark: false,
        hears: 6.0,
        tracks: false,
        startled: 20,
        flees: None,
        stalks: None,
        calls: None,
        air: 0,
        keeps: 0,
        wits: Wits::default(),
        mends: None,
        attack: Attack {
            reach: 20.0,
            wind_up: 30,
            recover: 45,
            damage: 4,
            limbs: Attack::LIMBS,
            penetration: 0,
            hits: Some(100),
            shots: 2,
            between: 8,
            noise: 36,
            is_muffled: false,
            holds: 0,
            reload: 0,
            pattern: [None; backup_sim::enemies::PATTERN],
            spray: None,
            charge: None,
            quake: None,
            stamp: None,
            current: None,
        },
    }
}

/// Somebody who comes near and hits.
pub fn brawler() -> Kind {
    let gunner = gunner();
    Kind {
        attack: Attack {
            reach: 1.4,
            hits: None,
            shots: 1,
            ..gunner.attack
        },
        ..gunner
    }
}

/// Somebody who neither sees nor hears.
pub fn dummy() -> Kind {
    Kind {
        sees: 0.0,
        sees_in_dark: false,
        hears: 0.0,
        roams: 0.0,
        ..brawler()
    }
}

/// With a gun that never misses and fires every four steps.
pub fn loadout(damage: u16) -> Loadout {
    let magazine = Magazine {
        kind: 0,
        holds: 30,
        rounds: 30,
        round: 0,
        mixed: Mixed::NONE,
        change: 100,
        raise: 100,
        id: None,
    };
    let round = Round {
        kind: 0,
        pellets: 1,
        pattern: [0; 2],
        damage,
        penetration: 20,
        kick: 100,
        speed: 360,
        noise: 36,
        muffled: false,
        slows: 0,
        traces: [0; 2],
        bursts: None,
    };
    let gun = Weapon {
        aim_steps: 10,
        draw: 1,
        stow: 1,
        magazine,
        loading: Loading::Magazines {
            out: 30,
            back_in: 42,
            slide_forward: 18,
        },
        selector: [Some(Mode::Auto), None, None, None],
        between_shots: 4,
        recoil: Recoil {
            up: 200,
            side: 80,
            recover: 5,
        },
        spread: [0, 0],
        rounds: [Some(round), None, None, None, None, None, None, None],
        seen: 200,
        grip: 0,
        barrel: 0,
        is_whole: true,
        fold: None,
        again: None,
        canted: None,
        magnifier: None,
        swing: None,
        grams: 900,
        check: 60,
        settings: 1,
        ranges: 1,
        finds: 0,
    };
    Loadout {
        weapons: [Some(gun), None],
        magazines: Magazines::new([magazine; 6]),
        ..Loadout::default()
    }
}

/// An open hall of 40 by 60 metres, with a wall across it that has a gap on the right.
pub fn hall() -> Level {
    let mut level = Level::filled([80, 8, 120], Block::Air);
    level.fill([0; 3], [80, 1, 120], Block::Concrete);
    level.fill([0, 1, 50], [70, 8, 51], Block::Concrete);
    level.spawn = Vec3::new(10.0, 0.5, 50.0);
    level
}

pub fn at(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.5, z)
}

/// So many players in the hall.
pub fn party(count: usize) -> Raid {
    let raid = Raid::new(hall(), 1, &loadout(20));
    (1..count).fold(raid, |raid, _| raid.with_player(&loadout(20)))
}

/// Nobody does anything.
pub const STILL: Commands = [Some(QUIET); MOST_PLAYERS];
const QUIET: Command = Command {
    forward: 0,
    right: 0,
    yaw: Turn(0),
    pitch: Turn(0),
    lean: 0,
    posture: backup_sim::player::Posture::Standing,
    sprint: false,
    jump: false,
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
    light: false,
    goggles: false,
    weapon: 0,
};

/// Only this one does something.
pub fn only(who: u8, command: Command) -> Commands {
    let mut all = STILL;
    all[usize::from(who)] = Some(command);
    all
}

pub fn watch(raid: &mut Raid, commands: &Commands, steps: u32) -> Vec<Told> {
    (0..steps).flat_map(|_| raid.step_all(commands)).collect()
}

/// Looking from the eye of a player to a place.
pub fn look(raid: &Raid, who: u8, to: Vec3) -> Command {
    let way = to - raid.state().players[who].eye();
    let flat = Vec3::new(way.x, 0.0, way.z).length();
    Command {
        yaw: Turn::towards(way.x, way.z).unwrap_or_default(),
        pitch: Turn::towards(way.y, -flat).unwrap_or_default(),
        ..Command::default()
    }
}

/// How often this happened to a player, or was done by them.
pub fn count(told: &[Told], who: u8, is: fn(&Event) -> bool) -> usize {
    let own = told.iter().filter(|told| told.who == Some(who));
    own.filter(|told| is(&told.event)).count()
}

pub fn hurt(event: &Event) -> bool {
    matches!(event, Event::Hurt { .. })
}

pub fn killed(event: &Event) -> bool {
    matches!(event, Event::Wounded { wound, .. } if wound.killed)
}
