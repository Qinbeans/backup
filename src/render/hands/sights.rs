//! That the ring of a scope is turned as far as it says, and that irons are out of the way.

use backup_sim::utils::vec3::Vec3;

use super::CANTED_BY;
use super::carry::{Carry, Moment};
use super::motion::Motion;
use super::plan::Plan;
use super::plan::tests::{guns, with_second_sights};
use crate::content::kit::Gun;
use crate::content::models::{Placed, Shape, ZOOM};
use crate::render::body::Front;
use crate::utils::rotation::Rotation;

fn set(setting: u8) -> Moment {
    Moment {
        aimed: 0.0,
        canted: 0.0,
        aside: 0.0,
        setting,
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

/// By so many degrees in all does the ring of each turn, and as far as the step says.
#[test]
fn the_ring_is_turned_as_far_as_its_step_says() {
    let scopes = [
        ("items/maelstrom_hit_eagle", 150.0),
        ("items/maelstrom_rasor", 120.0),
        ("items/nightfarce_attacker", 150.0),
    ];
    for (scope, whole) in scopes {
        let has_it = |gun: &Gun| gun.fitted.values().any(|on| *on == scope);
        let gun = guns().into_iter().find(has_it).unwrap();
        let (plan, front) = (Plan::new(&gun).unwrap(), Front::of(&gun).unwrap());
        let dot = plan.dot.as_ref().unwrap();
        let ring = plan.shape.piece_with(ZOOM).unwrap();
        let [x, y, z] = plan.shape.point(ZOOM).unwrap();
        let least = plan.shape.lever(0.0).unwrap();
        let mut carry = Carry::default();
        // Up, and from the last step round to the first.
        for setting in (0..dot.zoom.len() as u8).chain([0]) {
            carry.follow(&plan, &set(setting), 0.0);
            let carried = carry.follow(&plan, &set(setting), 1.0);
            let part = f32::from(setting) / (dot.zoom.len() - 1) as f32;
            assert_eq!(front.zoomed(setting), part);
            let [lever, axis] = plan.shape.lever(part).unwrap();
            let shown = carried.placed[ring].put(Vec3::new(x, y, z));
            assert!((shown - lever).length() < 0.01, "{scope} at {setting}");
            let out = |[lever, axis]: [Vec3; 2]| (lever - axis).normalized();
            let turned = out(least).dot(out([lever, axis])).clamp(-1.0, 1.0);
            let turned = turned.acos().to_degrees();
            assert!((turned - part * whole).abs() < 0.5, "{scope}: {turned}");
        }
    }
}

/// The middles of all voxels of the leaves of the irons that are at rest in `shape`, moved so.
fn leaves<'a>(shape: &'a Shape, moved: &[Placed]) -> Vec<(&'a str, Vec3)> {
    let placed = shape.placed(moved);
    let pieces = shape.pieces.iter().zip(placed);
    let leaves = pieces.filter(|(piece, _)| piece.name.ends_with("_leaf"));
    let all = leaves.flat_map(|(piece, placed)| {
        let [wide, high, long] = piece.model.size();
        let across = (0..wide).flat_map(move |x| (0..high).map(move |y| (x, y)));
        let cells = across.flat_map(move |(x, y)| (0..long).map(move |z| [x, y, z]));
        let solid = cells.filter(|cell| piece.model.at(*cell).is_some());
        solid.map(move |cell| {
            let [x, y, z] = std::array::from_fn(|i| (piece.at[i] + cell[i]) as f32 + 0.5);
            (piece.name.as_str(), placed.put(Vec3::new(x, y, z)))
        })
    });
    all.collect()
}

/// So many voxels from the middle of a sight, nothing is in front of it any more.
const BESIDE: f32 = 8.0;

/// Irons that are not aimed with are below the line of sight of the sight that is, or beside it.
#[test]
fn irons_lie_flat_out_of_the_way_of_the_other_sight() {
    let mut all = with_second_sights();
    all.extend(guns());
    let (mut seen, mut pairs) = (std::collections::BTreeSet::new(), 0);
    for gun in all {
        let Some(&second) = gun.fitted.get("canted") else {
            continue;
        };
        let Some(&first) = gun.fitted.get("sight") else {
            continue;
        };
        let irons = |part: &str| part.ends_with("_irons");
        let is_new = (irons(first) || irons(second)) && seen.insert((gun.folder, first, second));
        if !is_new {
            continue;
        }
        pairs += 1;
        let shape = Shape::of_gun(&gun).unwrap();
        for other in [0.0, 1.0] {
            let mut moved = vec![Placed::AT_REST; shape.pieces.len()];
            shape.turn_sights(&mut moved, [0.0, other]);
            let (point, over) = match other == 0.0 {
                true => ("aim", 0.0),
                false => ("aim_canted", CANTED_BY),
            };
            let [x, y, z] = shape.point(point).unwrap();
            let up = Rotation::about(2, over)
                .back()
                .turn(Vec3::new(0.0, 1.0, 0.0));
            let across = Rotation::about(2, over)
                .back()
                .turn(Vec3::new(1.0, 0.0, 0.0));
            for (name, at) in leaves(&shape, &moved) {
                let is_second = name.starts_with(second);
                if is_second == (other == 1.0) {
                    continue;
                }
                let off = at - Vec3::new(x, y, z);
                let (above, beside) = (off.dot(up), off.dot(across));
                // A bead is so low that the others are beside it, not below.
                let is_beside = beside.abs() > BESIDE;
                assert!(
                    above < 0.0 || is_beside,
                    "{gun:?} {other}: {name} is {above} above"
                );
            }
        }
    }
    assert!(pairs >= 5, "{pairs}");
}

#[test]
fn irons_stand_alone_on_a_gun() {
    for (gun, irons) in [
        ("weapons/mk4", "items/mk4_irons"),
        ("weapons/novacain", "items/novacain_irons"),
        ("weapons/giselle", "items/giselle_irons"),
        ("weapons/smg9", "items/smg9_irons"),
    ] {
        let shape = Shape::of_gun(&crate::content::kit::Gun::new(gun).with("sight", irons));
        let shape = shape.unwrap();
        let mut moved = vec![Placed::AT_REST; shape.pieces.len()];
        shape.turn_sights(&mut moved, [0.0, 1.0]);
        assert!(moved.iter().all(|moved| *moved == Placed::AT_REST), "{gun}");
        assert!(!leaves(&shape, &moved).is_empty(), "{gun}");
    }
}
