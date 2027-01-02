//! How a raid begins.

use backup_sim::character::Stats;
use backup_sim::explosives::{GRENADES, Grenades};
use backup_sim::health::Armour;
use backup_sim::player::{Begins, KINDS, Loaded, Loadout, MOST, Magazine, Magazines, Mixed};
use backup_sim::time::{DAY, Time};

use crate::bytes::{Reader, name, number};
use crate::{FORMAT, RULES, Wrong};

const MARK: [u8; 4] = *b"BKRC";
/// How much can be on a gun.
const MOST_FITTED: usize = 32;
/// The most magazines at once, with the ones in the guns.
const MOST_MAGAZINES: usize = Magazines::MOST + 2;

/// A gun and what is on it, by their names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gun {
    pub name: String,
    /// What is at each named place.
    pub fitted: Vec<(String, String)>,
    /// The slot of its rail that something is in, by its place.
    pub slots: Vec<(String, u8)>,
}

/// Everything that a raid depends on before its first step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Begin {
    /// A hash over the numbers of the pack.
    pub pack: u64,
    pub map: String,
    /// What the level is made from, and what happens by chance.
    pub seed: u64,
    pub chance: u64,
    /// The time of the day at its first step.
    pub time: Time,
    /// How many waves are left out.
    pub skipped: u8,
    /// The weapons in the loadout.
    pub guns: [Option<Gun>; 2],
    /// What its weapons and grenades are like is not written down.
    pub loadout: Loadout,
}

impl Begin {
    pub(crate) fn write(&self, to: &mut Vec<u8>) {
        let Self {
            pack,
            map,
            seed,
            chance,
            time,
            skipped,
            guns,
            loadout,
        } = self;
        let Loadout {
            weapons: _,
            // It is known by what is on the gun.
            under: _,
            grenades,
            begins,
            dials,
            magazines,
            shells,
            armour,
            plates,
            stats,
            grams,
        } = loadout;
        to.extend(MARK);
        to.push(FORMAT);
        for number in [RULES, *pack] {
            to.extend(number.to_le_bytes());
        }
        name(to, map);
        for number in [seed, chance] {
            to.extend(number.to_le_bytes());
        }
        number(to, u64::from(time.steps()));
        to.push(*skipped);
        for one in guns {
            gun(to, one.as_ref());
        }
        for one in begins {
            match one {
                Begins::Full => to.push(0),
                Begins::With(magazine) => {
                    to.push(1);
                    in_a_gun(to, *magazine);
                }
                Begins::Ready(magazine, round) => {
                    to.extend([2, *round]);
                    in_a_gun(to, *magazine);
                }
            }
        }
        to.extend(dials.as_flattened());
        write_magazines(to, magazines.iter());
        write_shells(to, shells);
        to.extend(grenades.all());
        write_armour(to, armour);
        write_armour(to, plates);
        to.extend(stats.all());
        number(to, u64::from(*grams));
    }

    pub(crate) fn read(from: &mut Reader) -> Result<Self, Wrong> {
        if from.array()? != MARK {
            return Err(Wrong::Broken("it is no recording"));
        }
        if from.byte()? != FORMAT || from.u64()? != RULES {
            return Err(Wrong::OtherVersion);
        }
        let (pack, map) = (from.u64()?, from.name()?);
        let (seed, chance) = (from.u64()?, from.u64()?);
        let time = from.number()?;
        if time >= DAY {
            return Err(Wrong::Broken("no day is that long"));
        }
        let skipped = from.byte()?;
        let guns = [read_gun(from)?, read_gun(from)?];
        let mut begins = [Begins::Full; 2];
        for one in &mut begins {
            *one = match from.byte()? {
                0 => Begins::Full,
                1 => Begins::With(read_in_a_gun(from)?),
                2 => {
                    let round = from.byte()?;
                    Begins::Ready(read_in_a_gun(from)?, round)
                }
                _ => return Err(Wrong::Broken("no raid begins like this")),
            };
        }
        let loadout = Loadout {
            weapons: [None; 2],
            under: [None; 2],
            begins,
            dials: [from.array()?, from.array()?],
            magazines: Magazines::new(read_magazines(from)?),
            shells: read_shells(from)?,
            grenades: Grenades::new([None; GRENADES], from.array()?),
            armour: read_armour(from)?,
            plates: read_armour(from)?,
            stats: Stats::new(from.array()?).ok_or(Wrong::Broken("nobody has such stats"))?,
            grams: from.number()?,
        };
        Ok(Self {
            pack,
            map,
            seed,
            chance,
            time: Time::from_steps(time),
            skipped,
            guns,
            loadout,
        })
    }
}

pub fn gun(to: &mut Vec<u8>, gun: Option<&Gun>) {
    to.push(gun.is_some().into());
    if let Some(gun) = gun {
        name(to, &gun.name);
        let fitted = &gun.fitted[..gun.fitted.len().min(MOST_FITTED)];
        number(to, fitted.len() as u64);
        for (place, on) in fitted {
            name(to, place);
            name(to, on);
        }
        let slots = &gun.slots[..gun.slots.len().min(MOST_FITTED)];
        number(to, slots.len() as u64);
        for (place, slot) in slots {
            name(to, place);
            to.push(*slot);
        }
    }
}

pub fn read_gun(from: &mut Reader) -> Result<Option<Gun>, Wrong> {
    if !from.is()? {
        return Ok(None);
    }
    let name = from.name()?;
    let fitted = (0..from.count(MOST_FITTED)?).map(|_| Ok((from.name()?, from.name()?)));
    let fitted = fitted.collect::<Result<_, _>>()?;
    let slots = (0..from.count(MOST_FITTED)?).map(|_| Ok((from.name()?, from.byte()?)));
    let slots = slots.collect::<Result<_, _>>()?;
    Ok(Some(Gun {
        name,
        fitted,
        slots,
    }))
}

fn magazine(to: &mut Vec<u8>, magazine: Magazine) {
    let Magazine {
        kind,
        holds,
        rounds,
        round,
        mixed,
        change,
        raise,
        id,
    } = magazine;
    to.extend([kind, holds, rounds, round, change, raise]);
    let is_mixed = mixed != Mixed::NONE;
    to.push(is_mixed.into());
    if is_mixed {
        to.extend(magazine.kinds());
    }
    number(to, id.map_or(0, |id| u64::from(id) + 1));
}

fn read_magazine(from: &mut Reader) -> Result<Magazine, Wrong> {
    let [kind, holds, rounds, round, change, raise] = from.array()?;
    if rounds > holds {
        return Err(Wrong::Broken("a magazine holds more than it can"));
    }
    let mixed = match from.is()? {
        true if usize::from(rounds) > MOST => {
            return Err(Wrong::Broken("no magazine holds so many kinds"));
        }
        true => Some(from.take(rounds.into())?),
        false => None,
    };
    let id = from.number::<u64>()?.checked_sub(1);
    let id = id.map(u32::try_from).transpose();
    let one = Magazine {
        kind,
        holds,
        rounds,
        round,
        mixed: Mixed::NONE,
        change,
        raise,
        id: id.map_err(|_| Wrong::Broken("a number is too large"))?,
    };
    Ok(mixed.map_or(one, |kinds| one.filled(kinds.iter().copied())))
}

pub fn in_a_gun(to: &mut Vec<u8>, inside: Option<Magazine>) {
    to.push(inside.is_some().into());
    if let Some(inside) = inside {
        magazine(to, inside);
    }
}

pub fn read_in_a_gun(from: &mut Reader) -> Result<Option<Magazine>, Wrong> {
    from.is()?.then(|| read_magazine(from)).transpose()
}

pub fn write_magazines(to: &mut Vec<u8>, all: impl Iterator<Item = Magazine>) {
    let all: Vec<_> = all.take(MOST_MAGAZINES).collect();
    number(to, all.len() as u64);
    for one in all {
        magazine(to, one);
    }
}

pub fn read_magazines(from: &mut Reader) -> Result<Vec<Magazine>, Wrong> {
    let count = from.count(MOST_MAGAZINES)?;
    (0..count).map(|_| read_magazine(from)).collect()
}

pub fn write_shells(to: &mut Vec<u8>, shells: &[u16; KINDS]) {
    for shells in shells {
        number(to, u64::from(*shells));
    }
}

pub fn read_shells(from: &mut Reader) -> Result<[u16; KINDS], Wrong> {
    let mut shells = [0; KINDS];
    for shells in &mut shells {
        *shells = from.number()?;
    }
    Ok(shells)
}

pub fn write_armour(to: &mut Vec<u8>, armour: &[Armour]) {
    for Armour { holds, rating } in armour {
        to.push(*rating);
        number(to, u64::from(*holds));
    }
}

pub fn read_armour<const N: usize>(from: &mut Reader) -> Result<[Armour; N], Wrong> {
    let mut armour = [Armour::default(); N];
    for one in &mut armour {
        let rating = from.byte()?;
        let holds = from.number()?;
        *one = Armour { holds, rating };
    }
    Ok(armour)
}

pub fn loaded(to: &mut Vec<u8>, loaded: Loaded) {
    to.extend(loaded.to_bytes());
    in_a_gun(to, loaded.magazine);
}

pub fn read_loaded(from: &mut Reader) -> Result<Loaded, Wrong> {
    let bytes = from.array()?;
    let inside = read_in_a_gun(from)?;
    Loaded::from_bytes(bytes, inside).ok_or(Wrong::Broken("nothing is loaded like this"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Magazines were written otherwise before, and what is in them would be read wrongly.
    #[test]
    fn a_recording_of_an_older_format_is_refused() {
        for (format, rules) in [(FORMAT - 1, RULES), (FORMAT, !RULES)] {
            let mut bytes = MARK.to_vec();
            bytes.push(format);
            bytes.extend(rules.to_le_bytes());
            bytes.extend([0; 64]);
            let read = Begin::read(&mut Reader::new(&bytes));
            assert_eq!(read.err(), Some(Wrong::OtherVersion), "{format}");
        }
    }

    /// Also a section of rail, whose slot is a hole.
    #[test]
    fn what_is_on_a_gun_is_read_in_its_slots() {
        let of = |place: &str, on: &str| (place.to_owned(), on.to_owned());
        let carried = Gun {
            name: "weapons/rifle".into(),
            fitted: vec![of("left", "items/torch"), of("left_mount", "items/rail")],
            slots: vec![("left".into(), 6), ("left_mount".into(), 3)],
        };
        let mut bytes = Vec::new();
        gun(&mut bytes, Some(&carried));
        assert_eq!(read_gun(&mut Reader::new(&bytes)).unwrap(), Some(carried));
    }
}
