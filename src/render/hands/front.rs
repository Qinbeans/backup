//! Where the other hand holds the front of a gun, the same for the one who has it and for their
//! friends: around a grip under it, if an arm gets there, and else at a spot of the handguard that
//! nothing is in the way of.

use anyhow::{Context, Result};
use backup_sim::stash::{Side, Slots};
use backup_sim::utils::vec3::Vec3;

use super::arms::{self, grasp::Pose};
use crate::content::kit::Gun;
use crate::content::models::{Shape, rails};
use crate::render::body::{Body, held_at, reaches};

/// The places below and beside a barrel, where something may be in the way of a hand.
const BESIDE: [&str; 6] = ["under", "under_2", "left", "left_2", "right", "right_2"];
/// How far the hand is tried from where it would be, behind and ahead, in voxels, and in what steps.
const FREE: (i32, f32) = (12, 4.0);
/// Beside and below where it would be, in voxels, if no spot along the barrel is free.
const ASIDE: [[f32; 2]; 5] = [
    [0.0, 0.0],
    [-4.0, 0.0],
    [-8.0, 0.0],
    [-8.0, 4.0],
    [-12.0, 4.0],
];
/// So near to the grip, in voxels, there is no room for it.
const NEAR: f32 = 36.0;

/// The slots of its rail in which what is at this place below the barrel can be, whatever else is there,
/// from the rearmost.
pub fn places_of(gun: &Gun, place: &str) -> Result<Vec<u8>> {
    let Some(part) = gun.fitted.get(place) else {
        return Ok(Vec::new());
    };
    let Some(reach) = rails::reach(part)? else {
        return Ok(Vec::new());
    };
    let rail = Shape::of_gun(gun)?.slots_on(gun.folder, Side::Below)?;
    let fits = |slot: &u8| reach.fits(*slot, rail, Slots::NONE);
    Ok((0..Slots::MOST).filter(fits).collect())
}

/// The farthest slot in which the other hand still gets to the grip that is at this place. None if the
/// part there is not held, or not in any.
pub fn farthest_reached(gun: &Gun, place: &str) -> Result<Option<u8>> {
    for slot in places_of(gun, place)?.into_iter().rev() {
        let shape = Shape::of_gun(&gun.clone().in_slot(place, slot))?;
        if is_in_reach(&shape, "fore")? {
            return Ok(Some(slot));
        }
    }
    Ok(None)
}

/// Whether the other hand gets to what is at this place, as it is there now. It does not have to if nobody
/// holds that.
pub fn is_reached(gun: &Gun, place: &str) -> Result<bool> {
    let without = Gun {
        fitted: (gun.fitted.iter())
            .filter(|(at, _)| *at != place)
            .map(|(at, on)| (at.clone(), *on))
            .collect(),
        ..gun.clone()
    };
    let is_held = |gun: &Gun| Ok::<_, anyhow::Error>(Shape::of_gun(gun)?.point("fore").is_some());
    Ok(!is_held(gun)? || is_held(&without)? || is_in_reach(&Shape::of_gun(gun)?, "fore")?)
}

/// Whether the other hand of a friend gets to a point, which the one who has the gun then does too, as
/// their shoulder comes along further.
fn is_in_reach(shape: &Shape, point: &str) -> Result<bool> {
    let (Some(at), Some(grip)) = (shape.point(point), shape.point("grip")) else {
        return Ok(false);
    };
    let [x, y, z] = std::array::from_fn(|i| at[i] - grip[i]);
    reaches(held_at(Body::on_gun(Vec3::new(x, y, z))))
}

/// Move the points of `shape`, which is that of this gun, to where a hand can be: one below the barrel
/// that no arm gets to is not held, and the spot on the handguard is one that is free.
pub fn hold(shape: &mut Shape, gun: &Gun) -> Result<()> {
    if shape.point("fore").is_some() && !is_in_reach(shape, "fore")? {
        shape.forget_point("fore");
    }
    let (Some(support), Some(grip)) = (shape.point("support"), shape.point("grip")) else {
        return Ok(());
    };
    // One that has no room for it goes around the first hand anyway.
    if grip[2] - support[2] < NEAR {
        return Ok(());
    }
    let beside: Vec<&str> = BESIDE
        .iter()
        .flat_map(|place| {
            let folder = gun.fitted.get(*place).copied();
            folder.into_iter().chain([*place])
        })
        .collect();
    let hand = hand_cells()?;
    // How many voxels of the hand are in what is beside the barrel, and in the rest of the gun.
    let at = |spot: [f32; 3]| {
        let (mut in_the_way, mut on_the_gun) = (0, 0);
        for piece in &shape.pieces {
            let is_beside = beside.contains(&piece.name.as_str());
            let inside = |cell: &&Vec3| {
                let cell = [cell.x, cell.y, cell.z];
                let own = std::array::from_fn(|i| (spot[i] + cell[i]).floor() as i32 - piece.at[i]);
                piece.model.at(own).is_some()
            };
            let cells = hand.iter().filter(inside).count();
            match is_beside {
                true => in_the_way += cells,
                false => on_the_gun += cells,
            }
        }
        (in_the_way, on_the_gun)
    };
    let (steps, long) = FREE;
    // Where it would be first, then further from there, behind before ahead. Without a free spot along
    // the barrel it comes round to the side, and then below.
    let along = [0.0]
        .into_iter()
        .chain((1..=steps).flat_map(|step| [step as f32 * long, -step as f32 * long]));
    let spots = ASIDE.iter().flat_map(|&[right, up]| {
        along
            .clone()
            .map(move |by| [support[0] + right, support[1] + up, support[2] + by])
    });
    let mut best = (at(support).0, support);
    for spot in spots {
        if best.0 == 0 {
            break;
        }
        let (in_the_way, on_the_gun) = at(spot);
        let [x, y, z] = std::array::from_fn(|i| spot[i] - grip[i]);
        let is_there = reaches(held_at(Body::on_gun(Vec3::new(x, y, z))))?;
        if in_the_way < best.0 && on_the_gun > 0 && grip[2] - spot[2] >= NEAR && is_there {
            best = (in_the_way, spot);
        }
    }
    shape.move_point("support", best.1);
    Ok(())
}

/// Where the voxels of a hand under a handguard are from the point that it holds, in voxels of a gun.
fn hand_cells() -> Result<Vec<Vec3>> {
    let shape = arms::posed("bare_hands", Pose::Guard)?;
    let hold = shape.point("hold").context("a hand holds nothing")?;
    let model = &shape.pieces.first().context("a hand has no model")?.model;
    let [wide, high, long] = model.size();
    let across = (0..wide).flat_map(|x| (0..high).map(move |y| (x, y)));
    let cells = across.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
    let solid = cells.filter(|cell| model.at(*cell).is_some());
    // A voxel of a hand is two of a gun each way, and its middle counts.
    let own = |cell: [i32; 3]| {
        let [x, y, z] = std::array::from_fn(|i| (cell[i] as f32 + 0.5 - hold[i]) * 2.0);
        Vec3::new(x, y, z)
    };
    Ok(solid.map(own).collect())
}

#[cfg(test)]
mod tests {
    use super::super::VOXEL;
    use super::*;
    use crate::content::models::bolted;
    use crate::content::pack::Weapon;
    use crate::content::placeholders;
    use crate::render::body::{Front, misses};
    use crate::render::hands::arms::grasp::{Grasp, Shown};
    use crate::render::hands::carry::{Carry, Moment, in_hand};
    use crate::render::hands::motion::Motion;
    use crate::render::hands::plan::Plan;
    use crate::render::hands::plan::tests::{each_of, guns};

    /// Every gun with every grip below its barrel that it can have, with whatever that takes.
    fn grips() -> Vec<(Gun, &'static str)> {
        let all_guns = guns();
        let catalogue = placeholders::catalogue().unwrap();
        let mut all: Vec<(Gun, &str)> = Vec::new();
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.unwrap();
            let places = Weapon::load(folder).unwrap().places;
            let mounts = &catalogue.kind(&catalogue.new_item(kind)).unwrap().mounts;
            for place in ["under", "under_2"] {
                if !mounts.iter().any(|mount| mount.name == place) {
                    continue;
                }
                let ids = places.get(place).or_else(|| places.get("under"));
                for id in ids.into_iter().flatten() {
                    let item = crate::content::pack::Item::folder(id).unwrap();
                    let item = placeholders::folder(&item).unwrap();
                    if !crate::content::models::points(item)
                        .is_ok_and(|points| points.iter().any(|point| point == "fore"))
                    {
                        continue;
                    }
                    let is_held = |gun: &Gun| {
                        Shape::of_gun(gun).is_ok_and(|shape| shape.point("fore").is_some())
                    };
                    // As it comes, or else with what another that has such a grip needs for it.
                    let plain = Gun::new(folder).with(place, item);
                    let mut with_more = all_guns.iter().filter(|gun| gun.folder == folder);
                    let gun = match is_held(&plain) {
                        true => Some(plain),
                        false => with_more
                            .find_map(|gun| {
                                gun.fitted
                                    .contains_key("under")
                                    .then(|| gun.clone().with(place, item))
                            })
                            .filter(is_held),
                    };
                    all.extend(gun.map(|gun| (gun, place)));
                }
            }
        }
        assert!(all.len() >= 40, "{}", all.len());
        all
    }

    fn still() -> Moment {
        Moment {
            aimed: 0.0,
            canted: 0.0,
            aside: 0.0,
            setting: 0,
            aiming: false,
            goggled: 0.0,
            moved: Vec3::ZERO,
            off: [0.0; 2],
            raised: 1.0,
            lowered: 0.0,
            crowded: 0.0,
            thrown: 0.0,
            above: 0.0,
            nudged: 0.0,
            doing: None,
            motion: Motion::default(),
            under: false,
        }
    }

    /// How far the left hand of the one who has it is from the grip under its barrel, in voxels of
    /// the gun: from the nearest voxel of the one to that of the other.
    fn own_misses(gun: &Gun) -> Result<f32> {
        let plan = Plan::new(gun)?;
        let wrists = arms::wrists()?;
        let now = still();
        let carried = Carry::default().follow(&plan, &now, 0.0);
        let Shown { hands, .. } = Grasp::default().follow(&plan, &wrists, &carried, &now, 0.0);
        let hand = hands[1];
        let shape = arms::posed("bare_hands", hand.pose)?;
        let wrist = shape.point("wrist").context("no wrist")?;
        let model = &shape.pieces[0].model;
        let grip = plan.shape.point("grip").context("no grip")?;
        // The one with the point that the hand goes to, which is the last grip if there are two.
        let number = plan.shape.piece_with("fore").context("nothing is held")?;
        let piece = &plan.shape.pieces[number];
        let at = in_hand(&plan.shape, carried.held, carried.placed[number]);
        let [wide, high, long] = model.size();
        let across = (0..wide).flat_map(|x| (0..high).map(move |y| (x, y)));
        let cells = across.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
        let seen: Vec<Vec3> = cells
            .filter(|cell| model.at(*cell).is_some())
            .map(|cell| {
                let [x, y, z] =
                    std::array::from_fn(|i| (cell[i] as f32 + 0.5 - wrist[i]) * arms::COARSE);
                let seen = hand.wrist.put(Vec3::new(x, y, z));
                let own = at.turn.back().turn(seen - at.by) * (1.0 / VOXEL);
                own + Vec3::new(grip[0], grip[1], grip[2])
            })
            .collect();
        let [wide, high, long] = piece.model.size();
        let across = (0..wide).flat_map(|x| (0..high).map(move |y| (x, y)));
        let cells = across.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
        let solid = cells.filter(|cell| piece.model.at(*cell).is_some());
        let mut least = f32::MAX;
        for cell in solid {
            let [x, y, z] = std::array::from_fn(|i| (piece.at[i] + cell[i]) as f32 + 0.5);
            for seen in &seen {
                least = least.min((*seen - Vec3::new(x, y, z)).length());
            }
        }
        // Middle to middle, and a voxel of a hand is twice as large.
        Ok((least - 1.5).max(0.0))
    }

    #[test]
    fn the_hand_is_on_every_grip_or_no_arm_gets_there() {
        let mut all = Vec::new();
        for (gun, place) in grips() {
            let slots = places_of(&gun, place).unwrap();
            let picked = [0, slots.len() / 2, slots.len().saturating_sub(1)];
            let mut picked: Vec<_> = picked.iter().filter_map(|n| slots.get(*n)).collect();
            picked.dedup();
            all.extend(
                picked
                    .into_iter()
                    .map(|slot| gun.clone().in_slot(place, *slot)),
            );
        }
        // The same on sections of rail that are in the first and the last holes, where the hand goes along.
        let moved = all.iter().filter_map(|gun| {
            gun.fitted.get("under_mount")?;
            Some([0, u8::MAX].map(|hole| gun.clone().in_slot("under_mount", hole)))
        });
        let moved: Vec<Gun> = moved.flatten().collect();
        assert!(moved.len() >= 20, "{}", moved.len());
        all.extend(moved);
        let refused = std::sync::Mutex::new(Vec::new());
        each_of(&all, |gun| {
            let place = ["under_2", "under"].into_iter();
            let place = place
                .into_iter()
                .find(|at| gun.fitted.contains_key(*at))
                .unwrap();
            let shape = Shape::of_gun(&gun).unwrap();
            let slot = gun.slots.get(place).copied();
            if !is_in_reach(&shape, "fore").unwrap() {
                let farthest = farthest_reached(&gun, place).unwrap();
                let nearer = |slot| farthest.is_none_or(|farthest| farthest < slot);
                assert!(slot.is_none_or(nearer), "{gun:?}");
                assert!(Plan::new(&gun).unwrap().point("fore").is_none(), "{gun:?}");
                let short = misses(Front::of(&gun).unwrap().support).unwrap();
                let grip = gun.fitted[place];
                let short = short / Body::on_gun(Vec3::new(1.0, 0.0, 0.0)).x;
                let what = format!(
                    "{} {grip} in {slot:?}, {farthest:?}, {short:.1}",
                    gun.folder
                );
                refused.lock().unwrap().push(what);
                return;
            }
            let miss = own_misses(&gun).unwrap();
            assert!(miss <= 2.0, "{gun:?}: {miss} from it in one's own view");
            let miss = misses(Front::of(&gun).unwrap().support).unwrap();
            let miss = miss / Body::on_gun(Vec3::new(1.0, 0.0, 0.0)).x;
            assert!(miss <= 2.0, "{gun:?}: {miss} from it for a friend");
        });
        let refused = refused.into_inner().unwrap();
        println!("{} held, refused: {refused:#?}", all.len() - refused.len());
    }

    /// A torch, a laser or a rail where the hand would be has it move along.
    #[test]
    fn without_a_grip_the_hand_is_not_in_what_is_beside_the_barrel() {
        let hand = hand_cells().unwrap();
        let lights = ["items/shurfire_torch", "items/lazer_box"];
        let mut moved = 0;
        for folder in [
            "weapons/mk4",
            "weapons/mk16",
            "weapons/mk7",
            "weapons/giselle",
        ] {
            for (place, light) in ["under", "left"].into_iter().zip(lights) {
                let mut plain = Gun::new(folder);
                // Handguards with holes need a section of rail first.
                if Shape::of_gun(&plain.clone().with(place, light)).is_err() {
                    let on_it = |(_, on): &&(&str, &str)| *on == place;
                    let (mount, _) = bolted::MOUNTS.iter().find(on_it).unwrap();
                    plain = plain.with(mount, "items/em_lock_long_rail");
                }
                let plain = plain.with(place, light);
                let bare = Shape::of_gun(&plain).unwrap();
                let side = if place == "under" {
                    Side::Below
                } else {
                    Side::Left
                };
                for slot in bare.slots_on(folder, side).unwrap().each().step_by(3) {
                    let gun = plain.clone().in_slot(place, slot);
                    let mut shape = Shape::of_gun(&gun).unwrap();
                    let was = shape.point("support").unwrap();
                    hold(&mut shape, &gun).unwrap();
                    let now = shape.point("support").unwrap();
                    moved += usize::from(was != now);
                    let piece = shape.pieces.iter().find(|piece| piece.name == light);
                    let Some(piece) =
                        piece.or_else(|| shape.pieces.iter().find(|piece| piece.name == place))
                    else {
                        continue;
                    };
                    let inside = hand.iter().filter(|cell| {
                        let cell = [cell.x, cell.y, cell.z];
                        let own = std::array::from_fn(|i| {
                            (now[i] + cell[i]).floor() as i32 - piece.at[i]
                        });
                        piece.model.at(own).is_some()
                    });
                    assert_eq!(inside.count(), 0, "{gun:?} from {was:?} to {now:?}");
                }
            }
        }
        assert!(moved > 0);
    }
}
