//! What happens in a raid from outside: the commands of each step, and calls between them.

use backup_sim::explosives::GRENADES;
use backup_sim::health::{Armour, Limb, Medicine, PLATES};
use backup_sim::player::{KINDS, Loaded, Magazine, Posture};
use backup_sim::protocol::Command;

use crate::begin::{self, Gun};
use crate::bytes::{Reader, difference, number};
use crate::{Ending, Outcome, Wrong};

/// Something that is done to a raid beside its steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    Restock {
        magazines: Vec<Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
        /// The kinds of rounds that are ready to fire.
        chambers: [Option<u8>; 2],
    },
    Carry {
        place: u8,
        carried: Option<(Gun, Loaded)>,
    },
    Wear {
        armour: [Armour; 4],
        plates: [Armour; PLATES],
    },
    Burden(u32),
    /// So many grenades of each kind.
    Grenades([u8; GRENADES]),
    Treat(Medicine),
    /// The player goes through the things of this enemy, or through their own.
    Search(Option<u8>),
    /// The same with the container of this number in the level.
    Open(u16),
    /// And no longer does.
    Close,
}

/// One entry of a recording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// So many steps with the same command as before.
    Same(u32),
    /// One step with a new one.
    Step(Command),
    Call(Box<Call>),
    End(Ending),
}

// The lower half of the first byte of an entry.
const SAME: u8 = 0;
const STEP: u8 = 1;
const RESTOCK: u8 = 2;
const CARRY: u8 = 3;
const WEAR: u8 = 4;
const BURDEN: u8 = 5;
const TREAT: u8 = 6;
const SEARCH: u8 = 7;
const CLOSE: u8 = 8;
const END: u8 = 9;
const OPEN: u8 = 10;
const GRENADED: u8 = 11;

// The upper half, for a step: what is different from the one before.
const YAW: u8 = 0x10;
const PITCH: u8 = 0x20;
const WAYS: u8 = 0x40;
const KEYS: u8 = 0x80;

const POSTURES: [Posture; 3] = [Posture::Standing, Posture::Crouching, Posture::Prone];

/// Where to go, how to stand and which weapon to have out, as one byte.
fn ways(command: &Command) -> u8 {
    let way = |way: i8| (way.signum() + 1) as u8;
    let posture = POSTURES.iter().position(|p| *p == command.posture);
    let low = way(command.forward) + 3 * way(command.right) + 9 * way(command.lean);
    low + 27 * posture.unwrap_or(0) as u8 + 81 * command.weapon.min(1)
}

fn read_ways(ways: u8, command: &mut Command) -> Result<(), Wrong> {
    if ways >= 162 {
        return Err(Wrong::Broken("nobody can go that way"));
    }
    let way = |by: u8| (ways / by % 3) as i8 - 1;
    (command.forward, command.right, command.lean) = (way(1), way(3), way(9));
    command.posture = POSTURES[usize::from(ways / 27 % 3)];
    command.weapon = ways / 81;
    Ok(())
}

/// What is done to the sight comes after the keys: turned up or down, or set further or nearer.
/// One hand can only do one of them at a time.
const SIGHT: u8 = 13;
/// And after that, whether the key for the other sight is held.
const CANTED: u8 = 16;
/// And the one for the magnifier.
const MAGNIFIER: u8 = 17;
/// And the one for the goggles.
const GOGGLES: u8 = 18;
/// And those to throw a grenade, for another kind of them, and for the launcher under the gun.
const THROW: u8 = 19;
const CHOOSE: u8 = 20;
const UNDER: u8 = 21;
const SIGHTS: [(i8, i8); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];

fn sight(command: &Command) -> usize {
    let wanted = (command.turn.signum(), command.elevate.signum());
    let is = |sight: (i8, i8)| SIGHTS.iter().position(|other| *other == sight);
    is(wanted).or(is((wanted.0, 0))).unwrap_or(0)
}

/// Every key that is held, as one bit each, and what is done to the sight.
fn keys(command: &Command) -> u32 {
    let Command {
        forward: _,
        right: _,
        yaw: _,
        pitch: _,
        lean: _,
        posture: _,
        sprint,
        jump,
        aiming,
        fire,
        mode,
        reload,
        look_over,
        light,
        goggles,
        count,
        chamber,
        adjust,
        canted,
        magnifier,
        fold,
        strike,
        throw,
        choose,
        under,
        turn: _,
        elevate: _,
        weapon: _,
    } = *command;
    let all = [
        sprint, jump, aiming, fire, mode, reload, look_over, light, count, chamber, adjust, fold,
        strike,
    ];
    let held: u32 = (0..).zip(all).map(|(bit, on)| u32::from(on) << bit).sum();
    held | (sight(command) as u32) << SIGHT
        | u32::from(canted) << CANTED
        | u32::from(magnifier) << MAGNIFIER
        | u32::from(goggles) << GOGGLES
        | u32::from(throw) << THROW
        | u32::from(choose) << CHOOSE
        | u32::from(under) << UNDER
}

fn read_keys(keys: u32, command: &mut Command) -> Result<(), Wrong> {
    let sight = SIGHTS.get((keys >> SIGHT & 7) as usize);
    let sight = sight.filter(|_| keys >> CANTED < 1 << (UNDER + 1 - CANTED));
    let sight = sight.ok_or(Wrong::Broken("there is no such key"))?;
    let on = |bit: u8| keys & 1 << bit != 0;
    command.sprint = on(0);
    command.jump = on(1);
    command.aiming = on(2);
    command.fire = on(3);
    command.mode = on(4);
    command.reload = on(5);
    command.look_over = on(6);
    command.light = on(7);
    command.count = on(8);
    command.chamber = on(9);
    command.adjust = on(10);
    command.fold = on(11);
    command.strike = on(12);
    command.canted = on(CANTED);
    command.magnifier = on(MAGNIFIER);
    command.goggles = on(GOGGLES);
    command.throw = on(THROW);
    command.choose = on(CHOOSE);
    command.under = on(UNDER);
    (command.turn, command.elevate) = *sight;
    Ok(())
}

/// The command as it can be written down: with nothing in it that no key can do.
pub fn plain(command: &Command) -> Command {
    let mut plain = *command;
    // Whatever `ways` writes can be read.
    let _ = read_ways(ways(command), &mut plain);
    (plain.turn, plain.elevate) = SIGHTS[sight(command)];
    plain
}

pub fn write_same(to: &mut Vec<u8>, steps: u32) {
    to.push(SAME);
    number(to, u64::from(steps));
}

pub fn write_step(to: &mut Vec<u8>, before: &Command, now: &Command) {
    let changed = |bit: u8, is: bool| if is { bit } else { 0 };
    let what = changed(YAW, before.yaw != now.yaw)
        | changed(PITCH, before.pitch != now.pitch)
        | changed(WAYS, ways(before) != ways(now))
        | changed(KEYS, keys(before) != keys(now));
    to.push(STEP | what);
    if what & YAW != 0 {
        difference(to, before.yaw.0, now.yaw.0);
    }
    if what & PITCH != 0 {
        difference(to, before.pitch.0, now.pitch.0);
    }
    if what & WAYS != 0 {
        to.push(ways(now));
    }
    if what & KEYS != 0 {
        number(to, u64::from(keys(now)));
    }
}

fn read_chamber(from: &mut Reader) -> Result<Option<u8>, Wrong> {
    let kind = from.number::<u16>()?.checked_sub(1).map(u8::try_from);
    kind.transpose()
        .map_err(|_| Wrong::Broken("there is no such round"))
}

pub fn write_call(to: &mut Vec<u8>, call: &Call) {
    match call {
        Call::Restock {
            magazines,
            shells,
            inside,
            chambers,
        } => {
            to.push(RESTOCK);
            begin::write_magazines(to, magazines.iter().copied());
            begin::write_shells(to, shells);
            for inside in inside {
                begin::in_a_gun(to, *inside);
            }
            for chamber in chambers {
                number(to, chamber.map_or(0, |kind| u64::from(kind) + 1));
            }
        }
        Call::Carry { place, carried } => {
            to.extend([CARRY, *place]);
            begin::gun(to, carried.as_ref().map(|(gun, _)| gun));
            if let Some((_, loaded)) = carried {
                begin::loaded(to, *loaded);
            }
        }
        Call::Wear { armour, plates } => {
            to.push(WEAR);
            begin::write_armour(to, armour);
            begin::write_armour(to, plates);
        }
        Call::Burden(grams) => {
            to.push(BURDEN);
            number(to, u64::from(*grams));
        }
        Call::Grenades(left) => {
            to.push(GRENADED);
            to.extend(left);
        }
        Call::Treat(Medicine {
            heals,
            mends,
            takes,
        }) => {
            to.extend([TREAT, u8::from(*mends)]);
            number(to, u64::from(*heals));
            number(to, u64::from(*takes));
        }
        Call::Search(who) => {
            to.push(SEARCH);
            number(to, who.map_or(0, |who| u64::from(who) + 1));
        }
        Call::Open(number) => {
            to.push(OPEN);
            to.extend(number.to_le_bytes());
        }
        Call::Close => to.push(CLOSE),
    }
}

/// With a hash over everything before it, to tell a damaged one at once.
pub fn write_end(to: &mut Vec<u8>, ending: &Ending) {
    let Ending {
        outcome,
        steps,
        kills,
        health,
        trail,
    } = *ending;
    let outcome = match outcome {
        Outcome::Escaped => 0,
        Outcome::Died => 1,
        Outcome::Left => 2,
    };
    to.extend([END, outcome]);
    number(to, u64::from(steps));
    number(to, u64::from(kills));
    for left in health {
        number(to, u64::from(left));
    }
    to.extend(trail.to_le_bytes());
    let seal = crate::hash(to.iter().copied());
    to.extend(seal.to_le_bytes());
}

fn read_end(from: &mut Reader) -> Result<Ending, Wrong> {
    let outcome = match from.byte()? {
        0 => Outcome::Escaped,
        1 => Outcome::Died,
        2 => Outcome::Left,
        _ => return Err(Wrong::Broken("no raid ends like this")),
    };
    let (steps, kills) = (from.number()?, from.number()?);
    let mut health = [0; Limb::COUNT];
    for left in &mut health {
        *left = from.number()?;
    }
    let trail = from.u64()?;
    let seal = crate::hash(from.read().iter().copied());
    if from.u64()? != seal || !from.is_done() {
        return Err(Wrong::Broken("it is not as it was written"));
    }
    Ok(Ending {
        outcome,
        steps,
        kills,
        health,
        trail,
    })
}

/// The next entry. `before` is the last command.
pub fn read(from: &mut Reader, before: &Command) -> Result<Entry, Wrong> {
    let first = from.byte()?;
    let (what, changed) = (first & 0x0f, first & 0xf0);
    if what != STEP && changed != 0 {
        return Err(Wrong::Broken("there is no such entry"));
    }
    Ok(Entry::Call(Box::new(match what {
        SAME => return Ok(Entry::Same(from.number()?)),
        STEP => {
            let mut command = *before;
            if changed & YAW != 0 {
                command.yaw.0 = from.difference(before.yaw.0)?;
            }
            if changed & PITCH != 0 {
                command.pitch.0 = from.difference(before.pitch.0)?;
            }
            if changed & WAYS != 0 {
                read_ways(from.byte()?, &mut command)?;
            }
            if changed & KEYS != 0 {
                read_keys(from.number()?, &mut command)?;
            }
            return Ok(Entry::Step(command));
        }
        RESTOCK => Call::Restock {
            magazines: begin::read_magazines(from)?,
            shells: begin::read_shells(from)?,
            inside: [begin::read_in_a_gun(from)?, begin::read_in_a_gun(from)?],
            chambers: [read_chamber(from)?, read_chamber(from)?],
        },
        CARRY => {
            let place = from.byte()?;
            let gun = begin::read_gun(from)?;
            let carried = gun.map(|gun| Ok((gun, begin::read_loaded(from)?)));
            Call::Carry {
                place,
                carried: carried.transpose()?,
            }
        }
        WEAR => Call::Wear {
            armour: begin::read_armour(from)?,
            plates: begin::read_armour(from)?,
        },
        BURDEN => Call::Burden(from.number()?),
        GRENADED => Call::Grenades(from.array()?),
        TREAT => {
            let mends = from.is()?;
            let (heals, takes) = (from.number()?, from.number()?);
            Call::Treat(Medicine {
                heals,
                mends,
                takes,
            })
        }
        SEARCH => {
            let who = from.number::<u16>()?.checked_sub(1);
            let who = who.map(u8::try_from).transpose();
            Call::Search(who.map_err(|_| Wrong::Broken("a number is too large"))?)
        }
        OPEN => Call::Open(u16::from_le_bytes(from.array()?)),
        CLOSE => Call::Close,
        END => return Ok(Entry::End(read_end(from)?)),
        _ => return Err(Wrong::Broken("there is no such entry")),
    })))
}

#[cfg(test)]
mod tests {
    use backup_sim::utils::angle::Turn;

    use super::*;

    #[test]
    fn every_command_comes_back() {
        let mut before = Command::default();
        let mut bytes = Vec::new();
        for ways in 0..162 {
            for keys in [
                0, 1, 0x80, 0xff, 0x155, 0x100, 0x200, 0x400, 0x800, 0xfff, 0x1000, 0x2000, 0x4000,
                0x3fff, 0x5fff, 0x6000, 0x7fff, 0x8000, 0x9fff, 0x1_0000, 0x1_9fff, 0x2_0000,
                0x3_9fff, 0x4_0000, 0x7_9fff, 0x8_0000, 0x10_0000, 0x20_0000, 0x3f_9fff,
            ] {
                let mut now = Command {
                    yaw: Turn(u16::from(ways) * 400),
                    pitch: Turn(61_000u16.wrapping_add(keys as u16)),
                    ..Command::default()
                };
                read_ways(ways, &mut now).unwrap();
                read_keys(keys, &mut now).unwrap();
                assert_eq!(plain(&now), now);
                bytes.clear();
                write_step(&mut bytes, &before, &now);
                let entry = read(&mut Reader::new(&bytes), &before);
                assert_eq!(entry, Ok(Entry::Step(now)));
                before = now;
            }
        }
    }

    #[test]
    fn there_are_no_other_keys() {
        for keys in [5 << 13, 7 << 13, u64::from(u16::MAX), 1 << 22] {
            let mut bytes = vec![STEP | KEYS];
            number(&mut bytes, keys);
            assert!(read(&mut Reader::new(&bytes), &Command::default()).is_err());
        }
    }

    #[test]
    fn nothing_is_faster_than_a_key() {
        let wild = Command {
            forward: 100,
            lean: -7,
            turn: 5,
            weapon: 9,
            ..Command::default()
        };
        let plain = plain(&wild);
        let all = (plain.forward, plain.lean, plain.weapon, plain.turn);
        assert_eq!(all, (1, -1, 1, 1));
        let both = Command { elevate: 9, ..wild };
        assert_eq!(super::plain(&both), plain, "one at a time");
    }
}
