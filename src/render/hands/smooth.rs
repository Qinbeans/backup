//! Nothing that is held may jump, whatever is broken off for whatever else. The real rules
//! are played for every gun, a frame for every step, and what is shown is compared from
//! frame to frame.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use backup_sim::STEP;
use backup_sim::health::{Limb, Medicine};
use backup_sim::injuries::Sway;
use backup_sim::level::rooms::test_room;
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

use super::arms::grasp::{Grasp, Hand, Pose, Shown};
use super::arms::{self, COARSE};
use super::carry::{Carried, Carry, Moment, SELECTOR, in_hand};
use super::clear::{BEGINS, is_cut, outside};
use super::motion::{Belongs, CHAMBERS_APART, DRUM, Motion};
use super::plan::tests::{each_gun, each_of, magnified, with_second_sights};
use super::plan::{Plan, VOXEL};
use super::{FIELD_OF_VIEW, Holding, Through, moment};
use crate::content::kit::{self, Kit};
use crate::content::models::{Piece, Placed};
use crate::content::pack::{CANTED, MAGNIFIER};

/// How far a gun may turn in a sixtieth of a second, in degrees, and how far it may move, in
/// metres. The same goes for each part of it, seen from the gun.
const TURNS: f32 = 16.0;
const MOVES: f32 = 0.08;

/// Steps after which any gun is out.
const DRAWN: u16 = 60;

const MEDKIT: Medicine = Medicine {
    heals: 500,
    mends: true,
    takes: 30,
};

/// What is held down, from this step on.
type Then = (u16, fn(&mut Command));

/// Every change from one movement to another that a player can make.
const PLAYED: [(&str, &[Then]); 28] = [
    ("struck", &[(20, strike), (22, nothing), (130, nothing)]),
    (
        "aimed, struck and aimed on",
        &[(10, aim), (50, strike_aiming), (52, aim), (180, nothing)],
    ),
    (
        "struck twice, then fired",
        &[
            (20, strike),
            (22, nothing),
            (65, strike),
            (67, nothing),
            (110, fire),
            (112, nothing),
            (220, nothing),
        ],
    ),
    (
        "reloaded, looked over and struck in the middle of both",
        &[
            (20, fire),
            (22, nothing),
            (40, reload),
            (43, nothing),
            (75, strike),
            (77, nothing),
            (170, look),
            (172, nothing),
            (240, strike),
            (242, nothing),
            (330, nothing),
        ],
    ),
    (
        "sprinted, struck, then changed in the middle of another",
        &[
            (10, sprint),
            (60, strike),
            (62, sprint),
            (180, strike),
            (200, other),
            (300, nothing),
        ],
    ),
    (
        "folded, struck and aimed",
        &[
            (20, fold),
            (22, nothing),
            (90, strike),
            (92, aim),
            (200, nothing),
        ],
    ),
    (
        "ran up to a wall, reloaded there, aimed and turned around",
        &[
            (20, sprint),
            (260, reload),
            (262, nothing),
            (400, aim),
            (430, turned_aiming),
            (470, nothing),
            (490, look),
            (492, nothing),
            (640, nothing),
        ],
    ),
    (
        "turned its selector twice in a row",
        &[
            (20, mode),
            (22, nothing),
            (32, mode),
            (34, nothing),
            (45, fire),
            (47, nothing),
            (90, nothing),
        ],
    ),
    (
        "turned its selector, then aimed and reloaded",
        &[
            (20, mode),
            (22, aim),
            (60, mode),
            (62, aim),
            (70, reload),
            (73, nothing),
            (260, nothing),
        ],
    ),
    ("sprinted", &[(20, sprint), (60, nothing), (100, nothing)]),
    (
        "sprinted, then fired and aimed",
        &[
            (20, sprint),
            (50, fire),
            (52, sprint),
            (90, aim),
            (140, nothing),
        ],
    ),
    (
        "looked over, then sprinted, then changed and reloaded",
        &[
            (20, look),
            (22, nothing),
            (60, sprint),
            (65, nothing),
            (72, sprint),
            (90, sprint_other),
            (170, fire),
            (172, reload),
            (175, sprint),
            (300, nothing),
        ],
    ),
    ("looked over", &[(20, look), (22, nothing), (200, nothing)]),
    (
        "looked over, then aimed",
        &[
            (20, look),
            (22, nothing),
            (50, aim),
            (90, nothing),
            (130, nothing),
        ],
    ),
    (
        "looked over, then fired",
        &[
            (20, look),
            (22, nothing),
            (50, fire),
            (52, nothing),
            (130, nothing),
        ],
    ),
    (
        "turning, then aimed",
        &[(20, look), (22, nothing), (95, aim), (140, nothing)],
    ),
    (
        "turning, then fired",
        &[
            (20, look),
            (22, nothing),
            (95, fire),
            (97, nothing),
            (170, nothing),
        ],
    ),
    (
        "looked over, then changed",
        &[(20, look), (22, nothing), (60, other), (170, nothing)],
    ),
    ("checked", &[(20, reload), (50, nothing), (190, nothing)]),
    ("counted", &[(20, count), (22, nothing), (220, nothing)]),
    ("chamber", &[(20, chamber), (22, nothing), (150, nothing)]),
    (
        "chamber, then counted, then aimed",
        &[
            (20, chamber),
            (22, nothing),
            (60, count),
            (62, nothing),
            (100, chamber),
            (102, nothing),
            (140, aim),
            (190, nothing),
        ],
    ),
    (
        "chamber, then fired",
        &[
            (20, chamber),
            (22, nothing),
            (55, fire),
            (57, nothing),
            (130, nothing),
        ],
    ),
    (
        "checked, then aimed",
        &[
            (20, reload),
            (70, reload_aiming),
            (72, aim),
            (120, nothing),
            (150, nothing),
        ],
    ),
    (
        "checked, then fired",
        &[
            (20, reload),
            (70, reload_firing),
            (72, nothing),
            (150, nothing),
        ],
    ),
    (
        "checked, then looked over",
        &[
            (20, reload),
            (60, nothing),
            (70, look),
            (72, nothing),
            (250, nothing),
        ],
    ),
    (
        "reloaded, aiming and firing",
        &[
            (20, fire),
            (22, nothing),
            (50, reload),
            (53, nothing),
            (80, aim),
            (110, fire),
            (112, aim),
            (300, nothing),
        ],
    ),
    (
        "looked over, then reloaded, then changed",
        &[
            (20, fire),
            (22, nothing),
            (50, look),
            (52, nothing),
            (90, reload),
            (93, nothing),
            (120, other),
            (200, nothing),
        ],
    ),
];

fn nothing(_: &mut Command) {}
fn sprint(command: &mut Command) {
    (command.forward, command.sprint) = (1, true);
}
fn strike(command: &mut Command) {
    command.strike = true;
}
fn strike_aiming(command: &mut Command) {
    (command.strike, command.aiming) = (true, true);
}
fn fold(command: &mut Command) {
    command.fold = true;
}
fn turned_aiming(command: &mut Command) {
    aim(command);
    command.yaw = Turn::from_degrees(180.0);
}
fn sprint_other(command: &mut Command) {
    sprint(command);
    command.weapon = 1;
}
fn mode(command: &mut Command) {
    command.mode = true;
}
fn look(command: &mut Command) {
    command.look_over = true;
}
fn count(command: &mut Command) {
    command.count = true;
}
fn chamber(command: &mut Command) {
    command.chamber = true;
}
fn aim(command: &mut Command) {
    command.aiming = true;
}
fn fire(command: &mut Command) {
    command.fire = true;
}
fn reload(command: &mut Command) {
    command.reload = true;
}
fn reload_aiming(command: &mut Command) {
    (command.reload, command.aiming) = (true, true);
}
fn reload_firing(command: &mut Command) {
    (command.reload, command.fire) = (true, true);
}
fn other(command: &mut Command) {
    command.weapon = 1;
}

/// The gun twice, with something to load it with, whatever it takes.
fn kit(gun: &kit::Gun) -> Kit {
    Kit {
        goggles: None,
        gloves: None,
        looks: Default::default(),
        weapons: [Some(gun.clone()), Some(gun.clone())],
        magazines: vec![
            ("core:g9_magazine", "core:9mm"),
            ("core:smg9_magazine", "core:9mm"),
            ("core:saba_magazine", "core:00_buck"),
            ("core:stanag_magazine", "core:5_56"),
            ("core:stanag_magazine", "core:300_blk"),
            ("core:k47_magazine", "core:7_62x39"),
            ("core:k74_magazine", "core:5_45x39"),
            ("core:k9_magazine", "core:9x39"),
            ("core:mk7_magazine", "core:6_8_spicy"),
            ("core:mk7_magazine", "core:7_62"),
            ("core:mk7_magazine", "core:8_6_blk_subsonic"),
            ("core:jukebox_magazine", "core:8_6_blk_subsonic"),
            ("core:xrc_magazine", "core:7_62"),
            ("core:huntx_magazine", "core:7_62"),
            ("core:huntx_magazine", "core:6_8_spicy"),
            ("core:shaft_magazine", "core:9x39"),
            ("core:threadcutter_magazine", "core:9x39"),
            ("core:thunderstorm_magazine", "core:9x39"),
            ("core:c11_drum_magazine", "core:35mm_he"),
        ],
        shells: vec!["core:00_buck", "core:40mm_he"],
        armour: Default::default(),
    }
}

struct Frame {
    out: u8,
    /// Steps since the last shot, if there was one.
    since: Option<u16>,
    carried: Carried,
    now: Moment,
}

/// What is shown at every step.
fn play(gun: &kit::Gun, plan: &Plan, played: &[Then]) -> Vec<Frame> {
    let raid = Raid::new(test_room(1), 1, &kit(gun).rules().unwrap());
    played_in(raid, plan, played, None)
}

/// The same in a raid that has begun, with a medkit used at this step.
fn played_in(mut raid: Raid, plan: &Plan, played: &[Then], treated: Option<u16>) -> Vec<Frame> {
    let mut carries = [Carry::default(), Carry::default()];
    // It has to be out first.
    for _ in 0..DRAWN {
        raid.step(&Command::default());
    }
    let mut fired = None;
    let mut before = raid.snapshot().players[0].hands;
    let mut frames = Vec::new();
    for step in 0..played.last().unwrap().0 {
        let mut command = Command::default();
        let held = played.iter().rev().find(|(from, _)| *from <= step);
        if let Some((_, press)) = held {
            press(&mut command);
        }
        if treated == Some(step) {
            assert!(raid.treat(MEDKIT));
        }
        for event in raid.step(&command) {
            if let Event::Fired { last, .. } = event {
                fired = Some((step, last));
            }
        }
        let player = raid.snapshot().players[0];
        let (hands, heaving) = (player.hands, player.injuries.heaving);
        let doing = hands.doing();
        let doing = doing.map(|d| (d.stage, f32::from(d.done) / f32::from(d.takes)));
        let since = fired.map(|(at, last)| (step - at, last));
        let ago = since.map(|(steps, last)| (u64::from(steps), last));
        let holding = Holding {
            throwing: None,
            under: false,
            out: hands.out().into(),
            raised: hands.raised(),
            lowered: hands.lowered(),
            crowded: hands.crowded(),
            aimed: hands.aimed(),
            canted: hands.canted(),
            aside: hands.aside(),
            setting: hands.setting(),
            through: Through::default(),
            field: 70.0,
            aiming: hands.aimed() > before.aimed(),
            goggled: 0.0,
            walked: 0.0,
            swing: 0.0,
            heaved: heaving.risen() * heaving.much(),
            trembles: player.trembles(),
            thrown: hands.recoiling(),
            above: hands.above(),
            doing,
            nudged: 0.0,
            motion: Motion::of(&hands, ago, doing),
            flash: None,
            ejects: None,
            shots: 0,
            looks: [0.0; 2],
        };
        let out = hands.out();
        if out != before.out() {
            carries[usize::from(before.out())].put_away();
        }
        frames.push(Frame {
            out,
            since: since.map(|(steps, _)| steps),
            carried: carries[usize::from(out)].follow(plan, &moment(&holding), STEP),
            now: moment(&holding),
        });
        before = hands;
    }
    frames
}

#[test]
fn no_part_jumps_from_one_frame_to_the_next() {
    each_gun(|gun| {
        let (plan, middle) = (Plan::new(&gun).unwrap(), middle(&gun));
        for (name, played) in PLAYED {
            let frames = play(&gun, &plan, played);
            for (step, pair) in frames.windows(2).enumerate() {
                let [before, now] = pair else { unreachable!() };
                if before.out == now.out {
                    let shot = now.since.is_some_and(|since| since < 8);
                    let what = format!("{gun:?} {name}, step {}", step + 1);
                    compare(&plan, middle, &before.carried, &now.carried, shot, &what);
                }
            }
        }
    });
}

/// Going over to a second sight and back is one movement, whatever comes in between.
#[test]
fn a_gun_with_a_second_sight_does_not_jump_either() {
    fn canted(command: &mut Command) {
        aim(command);
        command.canted = true;
    }
    fn canted_firing(command: &mut Command) {
        aim(command);
        command.fire = true;
    }
    let played: [&[Then]; 3] = [
        &[
            (10, aim),
            (50, canted),
            (52, aim),
            (90, canted_firing),
            (92, aim),
            (130, canted),
            (132, aim),
            (180, nothing),
        ],
        &[
            (10, aim),
            (50, canted),
            (52, aim),
            (90, reload),
            (93, aim),
            (320, nothing),
            (360, aim),
            (420, nothing),
        ],
        &[
            (10, aim),
            (50, canted),
            (52, aim),
            (56, nothing),
            (90, sprint),
            (130, aim),
            (200, nothing),
        ],
    ];
    for folder in [
        "weapons/mk4",
        "weapons/mk7",
        "weapons/huntx",
        "weapons/smg9",
    ] {
        let gun = kit::Gun::new(folder).with(CANTED, "items/side_eye");
        let (plan, middle) = (Plan::new(&gun).unwrap(), middle(&gun));
        for (which, played) in played.into_iter().enumerate() {
            let frames = play(&gun, &plan, played);
            for (step, pair) in frames.windows(2).enumerate() {
                let [before, now] = pair else { unreachable!() };
                let shot = now.since.is_some_and(|since| since < 8);
                let what = format!("{folder} with a second sight, {which}, step {}", step + 1);
                compare(&plan, middle, &before.carried, &now.carried, shot, &what);
            }
            assert!(
                frames.iter().any(|frame| frame.now.canted == 1.0),
                "{folder}"
            );
        }
    }
}

/// Nor when a magnifier is swung aside and back, with the eye at it or not.
#[test]
fn a_gun_with_a_magnifier_does_not_jump_either() {
    fn swing(command: &mut Command) {
        command.magnifier = true;
    }
    fn swing_aiming(command: &mut Command) {
        aim(command);
        swing(command);
    }
    let played: [&[Then]; 3] = [
        &[
            (10, aim),
            (70, swing_aiming),
            (72, aim),
            (110, swing_aiming),
            (112, aim),
            (170, nothing),
        ],
        &[(20, swing), (22, reload), (25, nothing), (300, aim)],
        // It is let go of in the middle.
        &[(20, swing), (28, sprint), (70, aim), (130, nothing)],
    ];
    for folder in ["weapons/mk4", "weapons/mk7", "weapons/smg9"] {
        let gun = kit::Gun::new(folder).with("sight", "items/eyeotek_holo");
        let gun = gun.with(MAGNIFIER, "items/eyeotek_g30");
        let (plan, middle) = (Plan::new(&gun).unwrap(), middle(&gun));
        for (which, played) in played.into_iter().enumerate() {
            let frames = play(&gun, &plan, played);
            for (step, pair) in frames.windows(2).enumerate() {
                let [before, now] = pair else { unreachable!() };
                let shot = now.since.is_some_and(|since| since < 8);
                let what = format!("{folder} with a magnifier, {which}, step {}", step + 1);
                compare(&plan, middle, &before.carried, &now.carried, shot, &what);
            }
            assert!(
                frames.iter().any(|f| f.now.aside == 1.0),
                "{folder} {which}"
            );
        }
    }
}

/// Heaving and shaking begin, go on and end as smoothly, wherever the gun is.
#[test]
fn a_gun_in_hurt_hands_does_not_jump_either() {
    each_gun(|gun| {
        let (plan, middle) = (Plan::new(&gun).unwrap(), middle(&gun));
        let hurt = || {
            let raid = Raid::new(test_room(1), 1, &kit(&gun).rules().unwrap());
            let raid = raid.with_hurt(Limb::Torso, 10);
            raid.with_hurt(Limb::LeftArm, 0)
                .with_hurt(Limb::RightArm, 0)
        };
        let played: [&[Then]; 2] = [
            &[(20, aim), (60, nothing), (90, aim), (300, nothing)],
            &[(30, reload), (33, nothing), (250, fire), (330, nothing)],
        ];
        for (played, treated) in played.into_iter().zip([Some(120), None]) {
            let frames = played_in(hurt(), &plan, played, treated);
            for (step, pair) in frames.windows(2).enumerate() {
                let [before, now] = pair else { unreachable!() };
                let shot = now.since.is_some_and(|since| since < 8);
                let what = format!("{gun:?} in hurt hands, step {}", step + 1);
                compare(&plan, middle, &before.carried, &now.carried, shot, &what);
            }
            // Only at the hip does the gun move beside the view.
            let off = |frame: &Frame| frame.now.off[0].abs() + frame.now.off[1].abs();
            assert!(frames.iter().any(|frame| off(frame) > 1.0), "{gun:?}");
            let at_eye = frames.iter().filter(|frame| frame.now.aimed == 1.0);
            assert!(at_eye.map(off).all(|off| off == 0.0), "{gun:?}");
            let last = frames.last().map(off);
            assert!(treated.is_none() || last == Some(0.0), "{gun:?}: {last:?}");
        }
    });
}

/// How far a wrist may go in a sixtieth of a second, in metres. The right one goes with the
/// gun, further from its middle than its own ends are.
const WRIST_MOVES: f32 = 0.13;

#[test]
fn no_hand_jumps_from_one_frame_to_the_next() {
    let wrists = arms::wrists().unwrap();
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        for (name, played) in PLAYED {
            let mut grasp = Grasp::default();
            let mut before: Option<(u8, Shown)> = None;
            for (step, frame) in play(&gun, &plan, played).iter().enumerate() {
                let shown = grasp.follow(&plan, &wrists, &frame.carried, &frame.now, STEP);
                let same = before.filter(|(out, _)| *out == frame.out);
                for (from, to) in same
                    .iter()
                    .flat_map(|(_, b)| b.hands.iter().zip(&shown.hands))
                {
                    let moved = (to.wrist.by - from.wrist.by).length();
                    let pose = to.pose;
                    // Below the view one magazine takes the place of another, and the hand
                    // comes back from out of the way. Fingers are above a wrist.
                    let half = (FIELD_OF_VIEW[0] / 2.0).to_radians().tan();
                    let hidden = |hand: &Hand| {
                        let Vec3 { y, z, .. } = hand.wrist.by;
                        let fingers = if hand.pose == Pose::Hold { 0.04 } else { 0.2 };
                        y + fingers < z * half
                    };
                    assert!(
                        moved < WRIST_MOVES || (hidden(from) && hidden(to)),
                        "{gun:?} {name}, step {step}: {pose:?} moved {moved}"
                    );
                }
                before = Some((frame.out, shown));
            }
        }
    });
}

/// Aimed and at rest, both hands are below what one aims at.
#[test]
fn no_hand_is_in_front_of_the_sights() {
    let wrists = arms::wrists().unwrap();
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        // In the glass of a scope is a picture of its own, without any hands.
        if plan.dot.as_ref().is_some_and(|dot| dot.is_scope()) {
            return;
        }
        let frames = play(&gun, &plan, &[(0, aim), (80, nothing)]);
        let frame = frames.last().unwrap();
        let shown = Grasp::default().follow(&plan, &wrists, &frame.carried, &frame.now, STEP);
        for hand in shown.hands {
            let shape = arms::posed("bare_hands", hand.pose).unwrap();
            let wrist = shape.point("wrist").unwrap();
            for arrays in shape.pieces[0].model.whole(COARSE, wrist) {
                for corner in arrays.vertices.chunks_exact(3) {
                    let at = hand.wrist.put(Vec3::new(corner[0], corner[1], corner[2]));
                    let hides = at.z < 0.0 && at.x.abs() < -at.z * 0.05 && at.y > at.z * 0.029;
                    assert!(!hides, "{gun:?}: {:?} at {at:?}", hand.pose);
                }
            }
        }
    });
}

/// The left hand is where the work is: at the magazine, at the slide, and back at the gun.
#[test]
fn a_reload_takes_the_other_hand_along() {
    let wrists = arms::wrists().unwrap();
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        let mut grasp = Grasp::default();
        let played: &[Then] = &[
            (5, fire),
            (7, nothing),
            // By then a bolt has been worked after the shot.
            (80, reload),
            (82, nothing),
            (340, nothing),
        ];
        let frames = play(&gun, &plan, played);
        let poses = frames.iter().map(|frame| {
            let shown = grasp.follow(&plan, &wrists, &frame.carried, &frame.now, STEP);
            (shown.hands[1].pose, shown.shell.is_some())
        });
        let poses: Vec<_> = poses.collect();
        let held = poses.iter().filter(|(pose, _)| *pose == Pose::Hold).count();
        assert!(held > 20, "{gun:?}: {held}");
        let shells = poses.iter().any(|(_, shell)| *shell);
        // The gate of a launcher under a rifle is not for the rifle's own rounds.
        let by_round = plan.gate.is_some() && plan.magazine.is_none();
        assert_eq!(shells, by_round, "{gun:?}");
        assert_eq!(poses[0], *poses.last().unwrap(), "{gun:?}");
    });
}

/// One gun is only swapped for the other where nobody can see it.
#[test]
fn a_gun_is_out_of_sight_before_the_other_comes() {
    let half = (FIELD_OF_VIEW[0] / 2.0).to_radians().tan();
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        let frames = play(&gun, &plan, &[(5, other), (140, nothing)]);
        let hidden = |frame: &Frame| {
            let corners = plan.corners().into_iter();
            let corners = corners.map(|corner| frame.carried.held.put(corner));
            corners
                .map(|seen| seen.y - seen.z * half)
                .fold(f32::MIN, f32::max)
                < 0.0
        };
        let change = frames
            .windows(2)
            .position(|pair| pair[0].out != pair[1].out);
        let change = change.expect("it is changed");
        let gone = frames.iter().filter(|frame| hidden(frame)).count();
        assert!(
            hidden(&frames[change]) && hidden(&frames[change + 1]),
            "{gun:?}"
        );
        assert!((3..30).contains(&gone), "{gun:?} is gone for {gone} steps");
    });
}

/// Out of a look or a check, the sights come straight up to the eye.
#[test]
fn aiming_does_not_go_by_way_of_the_hip() {
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        for (name, from) in [("looked over, then aimed", 50), ("checked, then aimed", 70)] {
            let (_, played) = PLAYED.into_iter().find(|(n, _)| *n == name).unwrap();
            let frames = play(&gun, &plan, played);
            let start = frames[from - 1].carried.held.by.x;
            // With a magnifier it comes up slower, and drifts a little further on the way.
            let drift = if plan.magnifier.is_some() { 0.03 } else { 0.02 };
            let furthest = start.max(plan.at_eye.x) + drift;
            for frame in &frames[from..from + 30] {
                let side = frame.carried.held.by.x;
                assert!(side < furthest, "{gun:?} {name}: {side} m, from {start} m");
            }
        }
    });
}

/// A shot leaves a gun that points ahead, apart from its own jump.
#[test]
fn nothing_is_fired_from_a_gun_that_is_turned_aside() {
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        for (name, played) in PLAYED.iter().filter(|(name, _)| name.ends_with("fired")) {
            let frames = play(&gun, &plan, played);
            let shot = frames.iter().find(|frame| frame.since == Some(0));
            let turn = shot.expect("the click is not lost").carried.held.turn;
            let off = turn.as_one().length();
            assert!(off <= plan.jump.up + 0.1, "{gun:?} {name}: {off}");
        }
    });
}

/// The middle of a gun as it comes, from its grip. A long can on it is swung no faster, though its
/// end goes further.
fn middle(gun: &kit::Gun) -> Vec3 {
    Plan::new(&kit::Gun::new(gun.folder)).unwrap().middle
}

fn compare(plan: &Plan, middle: Vec3, before: &Carried, now: &Carried, shot: bool, what: &str) {
    // Of its own middle: turned around the grip, that goes further.
    let check = |name: &str, from: Placed, to: Placed| {
        let turned = from.turn.back().then(to.turn).as_one().length();
        assert!(turned < TURNS, "{what}: {name} turned {turned}");
        let moved = (to.put(middle) - from.put(middle)).length();
        assert!(moved < MOVES, "{what}: {name} moved {moved}");
    };
    check("all of it", before.held, now.held);
    // A slide is thrown back by a shot at once, as it should be.
    if shot {
        return;
    }
    // The rules swap one magazine for another where the player cannot see it.
    // A bolt that is worked by hand takes a round from the one that stays in.
    let fed = matches!((before.magazine, now.magazine), (Some(from), Some(to))
        if from.kind == to.kind && from.rounds == to.rounds + 1);
    let swapped = before.magazine != now.magazine && !fed;
    for (i, piece) in plan.shape.pieces.iter().enumerate() {
        let belongs = Belongs::of(piece);
        if !(belongs.is_seen(before.magazine) && belongs.is_seen(now.magazine)) {
            continue;
        }
        let places = [before, now].map(|c| in_hand(&plan.shape, c.held, c.placed[i]));
        if swapped && belongs != Belongs::ToGun {
            for (at, when) in places.into_iter().zip(["before", "after"]) {
                let above = above_the_edge(plan, piece, at);
                assert!(
                    above < 0.0,
                    "{what}: {} is {above} m in view {when}",
                    piece.name
                );
            }
        } else {
            let [from, to] =
                [before, now].map(|c| in_hand(&plan.shape, Placed::AT_REST, c.placed[i]));
            if piece.name == DRUM {
                // Nobody sees which of its chambers is on top.
                let turned = from.turn.back().then(to.turn).as_one().length();
                let turned = turned - (turned / CHAMBERS_APART).round() * CHAMBERS_APART;
                assert!(turned.abs() < TURNS, "{what}: drum turned {turned}");
            } else if piece.name != SELECTOR {
                // A small lever snaps over.
                check(&piece.name, from, to);
            }
        }
    }
}

/// How far the highest corner of a piece is above the lower edge of the view, in metres.
fn above_the_edge(plan: &Plan, piece: &Piece, placed: Placed) -> f32 {
    let grip = plan.shape.point("grip").unwrap();
    let half = (FIELD_OF_VIEW[0] / 2.0).to_radians().tan();
    let above = (0..8).map(|corner| {
        let size = piece.model.size();
        let at: [f32; 3] = std::array::from_fn(|i| {
            let end = if corner >> i & 1 == 1 { size[i] } else { 0 };
            ((piece.at[i] + end) as f32 - grip[i]) * VOXEL
        });
        let seen = placed.put(Vec3::new(at[0], at[1], at[2]));
        seen.y - seen.z * half
    });
    above.fold(f32::MIN, f32::max)
}

/// Nothing of a gun that is in view is nearer to the eye than the picture begins, or one sees into it.
#[test]
fn nothing_of_a_second_sight_or_a_magnifier_is_cut_open() {
    fn canted(command: &mut Command) {
        aim(command);
        command.canted = true;
    }
    fn swing(command: &mut Command) {
        command.magnifier = true;
    }
    fn swing_aiming(command: &mut Command) {
        aim(command);
        swing(command);
    }
    fn fire_aiming(command: &mut Command) {
        aim(command);
        command.fire = true;
    }
    // At the hip and up, to the second sight and back, and all of that once more with the magnifier aside.
    let played: &[Then] = &[
        (10, aim),
        (50, canted),
        (52, aim),
        (90, canted),
        (92, aim),
        (130, swing_aiming),
        (132, aim),
        (170, canted),
        (172, aim),
        (210, nothing),
        (250, aim),
        (290, canted),
        (292, aim),
        (330, swing_aiming),
        (332, aim),
        (370, nothing),
        (410, swing),
        (412, aim),
        (450, fire_aiming),
        (452, aim),
        (490, canted),
        (492, fire_aiming),
        (530, nothing),
        (570, nothing),
    ];
    let mut all = magnified();
    all.extend(magnified().into_iter().map(|mut gun| {
        gun.fitted.remove(CANTED);
        gun
    }));
    all.extend(with_second_sights());
    let wrong = Mutex::new(BTreeMap::new());
    each_of(&all, |gun| {
        let plan = Plan::new(&gun).unwrap();
        let outsides: Vec<_> = plan
            .parts
            .iter()
            .map(|part| outside(part, Vec3::ZERO, f32::MAX))
            .collect();
        let ends = |cells: &Vec<Vec3>| {
            let mut ends = [
                Vec3::new(f32::MAX, f32::MAX, f32::MAX),
                Vec3::new(f32::MIN, f32::MIN, f32::MIN),
            ];
            for at in cells {
                let [low, high] = ends;
                ends = [
                    Vec3::new(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z)),
                    Vec3::new(high.x.max(at.x), high.y.max(at.y), high.z.max(at.z)),
                ];
            }
            ends
        };
        let ends: Vec<_> = outsides.iter().map(ends).collect();
        for frame in play(&gun, &plan, played).iter().step_by(3) {
            let now = &frame.now;
            let [hip, eye] = FIELD_OF_VIEW;
            let half = ((hip + (eye - hip) * now.aimed) / 2.0).to_radians().tan();
            for (part_number, (part, cells)) in plan.parts.iter().zip(&outsides).enumerate() {
                if !part.belongs.is_seen(frame.carried.magazine) {
                    continue;
                }
                let placed = in_hand(
                    &plan.shape,
                    frame.carried.held,
                    frame.carried.placed[part.piece],
                );
                // Most of it is far ahead of the eye.
                let [low, high] = ends[part_number];
                let near = (0..8).any(|corner| {
                    let of =
                        |i: u8, low: f32, high: f32| if corner >> i & 1 == 1 { high } else { low };
                    let at = Vec3::new(
                        of(0, low.x, high.x),
                        of(1, low.y, high.y),
                        of(2, low.z, high.z),
                    );
                    -placed.put(at).z < BEGINS
                });
                for cell in cells.iter().filter(|_| near) {
                    let at = placed.put(*cell);
                    let away = -at.z;
                    // A thin wire goes past the cheek while that one is raised at an angle.
                    let is_wire = part.name == "items/mkgl_wire_stock" && now.aimed < 1.0;
                    if !is_wire && is_cut(at, half, BEGINS) {
                        let what = format!(
                            "{} {} {:?} {:?} canted {:.0} aside {:.0} aimed {:.0}",
                            gun.folder,
                            part.name,
                            gun.fitted.get("magnifier"),
                            gun.fitted.get("scope"),
                            now.canted * 2.0,
                            now.aside * 2.0,
                            now.aimed * 2.0
                        );
                        let mut wrong = wrong.lock().unwrap();
                        let nearest = wrong.entry(what).or_insert(away);
                        *nearest = nearest.min(away);
                    }
                }
            }
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Whatever is in front of somebody, and however long the gun is.
#[test]
fn no_muzzle_goes_into_a_wall() {
    use backup_sim::raid::ahead;
    each_gun(|gun| {
        let plan = Plan::new(&gun).unwrap();
        let muzzle = plan.point("muzzle").unwrap();
        let mut raid = Raid::new(test_room(1), 1, &kit(&gun).rules().unwrap());
        let mut carry = Carry::default();
        let (mut nearest, mut struck) = (f32::INFINITY, false);
        for step in 0..900 {
            let command = Command {
                forward: i8::from(step > 60),
                // From afar, on the way and right at the wall.
                strike: step % 70 == 0,
                ..Command::default()
            };
            raid.step(&command);
            let player = raid.snapshot().players[0];
            let hands = player.hands;
            let doing = hands.doing();
            let doing = doing.map(|d| (d.stage, f32::from(d.done) / f32::from(d.takes)));
            struck |= doing.is_some();
            let holding = Holding {
                throwing: None,
                under: false,
                out: 0,
                raised: hands.raised(),
                lowered: 0.0,
                crowded: hands.crowded(),
                aimed: 0.0,
                canted: 0.0,
                aside: 0.0,
                setting: 0,
                through: Through::default(),
                field: 70.0,
                aiming: false,
                goggled: 0.0,
                walked: 0.0,
                swing: 0.0,
                heaved: 0.0,
                trembles: Sway::default(),
                thrown: 0.0,
                above: 0.0,
                doing,
                nudged: 0.0,
                motion: Motion::of(&hands, None, doing),
                flash: None,
                ejects: None,
                shots: 0,
                looks: [0.0; 2],
            };
            let held = carry.follow(&plan, &moment(&holding), STEP).held;
            let ahead = ahead(command.yaw, command.pitch);
            let wall = raid.level().first_hit(player.eye(), ahead).at;
            let room = (wall - player.eye()).length();
            let reach = -held.put(muzzle).z;
            nearest = nearest.min(room);
            assert!(reach < room, "{gun:?}, step {step}: {reach} of {room} m");
        }
        assert!(struck);
        assert!(nearest < 0.35, "{gun:?} came no nearer than {nearest} m");
    });
}

/// The pieces of a gun that a hand goes into.
fn gone_into<'a>(plan: &'a Plan, carried: &Carried, hand: &Hand) -> BTreeSet<&'a str> {
    let shape = arms::posed("bare_hands", hand.pose).unwrap();
    let (wrist, fingers) = (shape.point("wrist").unwrap(), &shape.pieces[0].model);
    let grip = plan.shape.point("grip").unwrap();
    let [wide, high, long] = fingers.size();
    let across = (0..wide).flat_map(|x| (0..high).map(move |y| (x, y)));
    let cells = across.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
    let solid: Vec<_> = cells
        .filter(|cell| fingers.at(*cell).is_some())
        .map(|cell| {
            let [x, y, z] = std::array::from_fn(|i| (cell[i] as f32 + 0.5 - wrist[i]) * COARSE);
            hand.wrist.put(Vec3::new(x, y, z))
        })
        .collect();
    let pieces = plan.shape.pieces.iter().zip(&carried.placed);
    let into = pieces.filter(|(piece, placed)| {
        let at = in_hand(&plan.shape, carried.held, **placed);
        Belongs::of(piece).is_seen(carried.magazine)
            && solid.iter().any(|seen| {
                let Vec3 { x, y, z } = at.turn.back().turn(*seen - at.by) * (1.0 / VOXEL);
                let whole = [x + grip[0], y + grip[1], z + grip[2]];
                let cell = std::array::from_fn(|i| whole[i].floor() as i32 - piece.at[i]);
                piece.model.at(cell).is_some()
            })
    });
    into.map(|(piece, _)| piece.name.as_str()).collect()
}

/// The left hand holds a pump as it does at rest while that goes back and forth, and does
/// not go into the gun on the way.
#[test]
fn the_hand_at_a_pump_goes_with_it() {
    let wrists = arms::wrists().unwrap();
    for (gun, far) in [("weapons/bernard", 0.07), ("weapons/add", 0.06)] {
        let gun = kit::Gun::new(gun);
        let plan = Plan::new(&gun).unwrap();
        let pump = plan.shape.piece_with("support").unwrap();
        assert_eq!(plan.shape.pieces[pump].name, "pump");
        let holds = plan.point("support").unwrap() + wrists[Pose::Guard as usize];
        let mut grasp = Grasp::default();
        let mut furthest: f32 = 0.0;
        let frames = play(&gun, &plan, &[(5, fire), (7, nothing), (60, nothing)]);
        for (step, Frame { carried, now, .. }) in frames.iter().enumerate() {
            let [_, left] = grasp.follow(&plan, &wrists, carried, now, STEP).hands;
            let on = in_hand(&plan.shape, carried.held, carried.placed[pump]);
            let held = on.turn.back().turn(left.wrist.by - on.by);
            assert!((held - holds).length() < 0.0001, "{gun:?}, step {step}");
            let into = gone_into(&plan, carried, &left);
            assert!(into.is_empty(), "{gun:?}, step {step}: {into:?}");
            furthest = furthest.max(carried.placed[pump].by.z * VOXEL);
        }
        assert!((furthest - far).abs() < 0.001, "{gun:?}: {furthest}");
    }
}
