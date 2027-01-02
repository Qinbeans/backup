//! Where the places of a gun are marked: on the rail that each is for.

use std::collections::{BTreeMap, BTreeSet};

use backup_sim::stash::{Id, Mount, Side};
use backup_sim::utils::vec3::Vec3;

use super::rails::{Line, Rails, clamped};
use crate::storage::stash::Locker;

/// The sides whose rails are seen in one line as the gun is seen first.
const IN_LINE: [&[Side]; 3] = [
    &[Side::Top],
    &[Side::Below, Side::LowerHoles],
    &[Side::Left, Side::Right, Side::LeftHoles, Side::RightHoles],
];

/// The middle of each of so many equal stretches of these slots.
fn spread(slots: &[u8], many: usize) -> impl Iterator<Item = u8> + '_ {
    (0..many).filter_map(move |i| slots.get((2 * i + 1) * slots.len() / (2 * many)).copied())
}

/// Where places are marked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    /// In metres from the middle of the gun.
    pub at: BTreeMap<u8, Vec3>,
    /// The second places of a rail for nothing that the first one is not for. That has a mark for both.
    pub without: BTreeSet<u8>,
}

/// Where the places are that something is clamped to: a part has its own slot, and the empty ones
/// are spread over what is free of their rail, the rearmost first and so many metres apart.
pub fn marks(locker: &Locker, gun: Id, rails: &Rails, apart: f32) -> Marks {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let kind = stash.get(gun).and_then(|gun| all.kind(&gun.item));
    let mounts = kind.map_or(&[][..], |kind| &kind.mounts);
    let mut marks = Marks::default();
    for part in clamped(locker, gun) {
        let point = rails.on(part.side).and_then(|line| line.at(part.slot));
        marks.at.extend(point.map(|point| (part.at, point)));
    }
    let free = |line: &Line| -> Vec<u8> {
        let taken = stash.taken(gun, line.side, None, all);
        let on: Vec<u8> = line.slots.each().collect();
        let is_free = |slot: &u8| !taken.each().any(|one| one == *slot);
        let free: Vec<u8> = on.iter().copied().filter(is_free).collect();
        if free.is_empty() { on } else { free }
    };
    let is_empty = |at: u8| stash.fitted(gun).all(|(place, ..)| place != at);
    let empty = || (0..).zip(mounts).filter(|(at, _)| is_empty(*at));
    for (at, mount) in empty() {
        let first = mount.name.strip_suffix("_2");
        let is_for_both = |other: &Mount| {
            let is_first = first == Some(other.name.as_str());
            is_first && mount.takes.iter().all(|kind| other.takes.contains(kind))
        };
        if empty().any(|(_, other)| is_for_both(other)) {
            marks.without.insert(at);
        }
    }
    // The shortest first, as those have the least choice.
    let mut lines = IN_LINE;
    lines.sort_by_key(|sides| {
        let here = sides.iter().filter_map(|side| rails.on(*side));
        here.map(|line| free(line).len()).sum::<usize>()
    });
    // All of them, and how far apart the nearest two are, if that is not enough.
    let placed = |is_tight: bool| -> (Vec<(u8, Vec3)>, f32) {
        let (mut there, mut least) = (Vec::<(u8, Vec3)>::new(), apart);
        for sides in &lines {
            let here = empty().filter_map(|(at, mount): (u8, &Mount)| {
                let side = mount.side.filter(|side| sides.contains(side))?;
                let is_one = !marks.without.contains(&at);
                Some((at, mount.is_rear, rails.on(side).filter(|_| is_one)?))
            });
            let mut here: Vec<_> = here.collect();
            here.sort_by_key(|(_, is_rear, _)| !is_rear);
            for (i, (at, _, line)) in here.iter().enumerate() {
                let free = free(line);
                let wanted = match is_tight {
                    true => free.first().copied(),
                    false => spread(&free, here.len()).nth(i),
                };
                let Some(wanted) = wanted else { continue };
                // As they are seen from the side, so that none is on one of another rail.
                let near = |slot: &u8| {
                    let point = line.at(*slot).unwrap_or_default();
                    let off = { there.iter() }
                        .map(|(_, one)| (one.y - point.y).abs().max((one.z - point.z).abs()));
                    off.fold(apart, f32::min)
                };
                let best = free.iter().copied().max_by(|a, b| {
                    let far = near(a).total_cmp(&near(b));
                    far.then(b.abs_diff(wanted).cmp(&a.abs_diff(wanted)))
                });
                let best = best.and_then(|slot| Some((near(&slot), line.at(slot)?)));
                if let Some((off, point)) = best {
                    least = least.min(off);
                    there.push((*at, point));
                }
            }
        }
        (there, least)
    };
    let (mut there, least) = placed(false);
    if least < apart {
        // Without room for that they begin at the rear, one right after the other.
        let (tight, is_better) = placed(true);
        if is_better > least {
            there = tight;
        }
    }
    marks.at.extend(there);
    marks
}
