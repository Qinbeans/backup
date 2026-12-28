//! Where the two hands are at a gun, and what they do there. Worked out without a window, so
//! that it can be tested that they never jump.

use backup_sim::player::Stage;
use backup_sim::utils::vec3::Vec3;

use super::super::blend::Blend;
use super::super::carry::{Carried, Moment, eased, in_hand};
use super::super::plan::Plan;
use crate::content::models::Placed;

/// What a hand is shaped for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    /// The right one around a grip, the finger at the trigger.
    Grip,
    /// The same with the thumb at the selector.
    Switch,
    /// The left one around the right one, for a short gun.
    Cup,
    /// Under a handguard.
    Guard,
    /// Around a magazine from below.
    Hold,
    /// Over the back of a slide.
    Rack,
}

impl Pose {
    pub const ALL: [Self; 6] = [
        Self::Grip,
        Self::Switch,
        Self::Cup,
        Self::Guard,
        Self::Hold,
        Self::Rack,
    ];

    /// Its folder among the hands.
    pub fn name(self) -> &'static str {
        match self {
            Self::Grip => "grip",
            Self::Switch => "switch",
            Self::Cup => "cup",
            Self::Guard => "guard",
            Self::Hold => "hold",
            Self::Rack => "rack",
        }
    }
}

/// From the middle of what a hand holds to its wrist, in metres, for each pose.
pub type Wrists = [Vec3; Pose::ALL.len()];

/// A hand, and where its wrist is and how it is turned, seen from the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    pub pose: Pose,
    pub wrist: Placed,
}

/// Nearer to the grip than this, in metres, there is no room for the other hand: it goes
/// around the first one.
const NEAR: f32 = 0.09;
/// Seconds from one thing to the next, and for each metre of a long way. A magazine that is
/// fetched is far from the gun.
const REACHES: f32 = 0.2;
const REACHES_A_METRE_IN: f32 = 0.42;
/// The part of closing a slide in which the hand is on it.
const RACKS_UNTIL: f32 = 0.72;
/// Where the left hand waits while the gun is looked over: below the view.
const AWAY: Vec3 = Vec3::new(-0.16, -0.42, -0.16);
/// The part of turning a selector in which the thumb is up at it.
const THUMB_UP: [f32; 2] = [0.12, 0.72];
/// Where the next shell comes from, seen from where it goes in, and when it is there, let go
/// of, and the hand on its way back, as parts of loading one.
const FETCHED: Vec3 = Vec3::new(-0.05, -0.15, 0.09);
const LOADS: [f32; 2] = [0.45, 0.62];

/// Both hands, the right one first.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub hands: [Hand; 2],
    /// The middle of the shell in the left one.
    pub shell: Option<Placed>,
}

/// What the left hand is at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum At {
    #[default]
    Gun,
    Magazine,
    Slide,
    Shells,
    Nothing,
}

/// Remembers where the left hand was, to go on from there. The right one never lets go.
#[derive(Debug, Default)]
pub struct Grasp {
    at: At,
    pose: Option<Pose>,
    left: Blend,
}

impl Grasp {
    /// Nobody sees the hands any more.
    pub fn put_away(&mut self) {
        *self = Self::default();
    }

    /// Where they are, `delta` seconds after the last time.
    pub fn follow(
        &mut self,
        plan: &Plan,
        wrists: &Wrists,
        carried: &Carried,
        now: &Moment,
        delta: f32,
    ) -> Shown {
        let hand = |pose: Pose, piece: usize, at: Vec3| {
            let on = in_hand(&plan.shape, carried.held, carried.placed[piece]);
            let by = on.put(at + wrists[pose as usize]);
            Hand {
                pose,
                wrist: Placed { turn: on.turn, by },
            }
        };
        let piece = |name: &str| plan.shape.piece_with(name).unwrap_or(0);
        let [from, to] = THUMB_UP;
        let thumb = carried
            .switching
            .is_some_and(|part| part > from && part < to);
        let pose = if thumb { Pose::Switch } else { Pose::Grip };
        let right = hand(pose, piece("grip"), Vec3::ZERO);

        let at = at(plan, now.doing);
        let part = now.doing.map_or(1.0, |(_, part)| part);
        let support = plan.point("support").unwrap_or_default();
        let wanted = match (at, plan.magazine, plan.slide) {
            (At::Magazine, Some((piece, under)), _) => hand(Pose::Hold, piece, under),
            (At::Slide, _, Some((piece, back))) => hand(Pose::Rack, piece, back),
            (At::Shells, ..) => {
                let [there, leaves] = LOADS;
                let near = eased(part / there) * (1.0 - eased((part - leaves) / (1.0 - leaves)));
                let gate = plan.gate.unwrap_or_default();
                hand(Pose::Hold, 0, gate + FETCHED * (1.0 - near))
            }
            (At::Nothing, ..) => Hand {
                pose: self.pose.unwrap_or(Pose::Guard),
                wrist: Placed {
                    by: AWAY,
                    ..Placed::AT_REST
                },
            },
            _ if support.length() < NEAR => hand(Pose::Cup, piece("grip"), Vec3::ZERO),
            _ => hand(Pose::Guard, piece("support"), support),
        };
        // Seen from the gun, so that it goes with it, however fast that is moved.
        let from_gun = seen_from(carried.held, wanted.wrist);
        if at != self.at {
            let way = self.left.way_to(from_gun);
            self.left
                .change(from_gun, REACHES.max(way * REACHES_A_METRE_IN));
            self.at = at;
        }
        self.pose = Some(wanted.pose);
        let left = Hand {
            wrist: self.left.follow(from_gun, delta).on(carried.held),
            ..wanted
        };
        let shell = (at == At::Shells && part < LOADS[1]).then(|| Placed {
            turn: left.wrist.turn,
            by: left.wrist.put(Vec3::ZERO - wrists[Pose::Hold as usize]),
        });
        Shown {
            hands: [right, left],
            shell,
        }
    }
}

/// The opposite of [`Placed::on`].
fn seen_from(parent: Placed, placed: Placed) -> Placed {
    let back = parent.turn.back();
    Placed {
        turn: placed.turn.then(back),
        by: back.turn(placed.by - parent.by),
    }
}

fn at(plan: &Plan, doing: Option<(Stage, f32)>) -> At {
    match doing {
        Some((Stage::MagazineOut | Stage::MagazineIn | Stage::Check, _))
            if plan.magazine.is_some() =>
        {
            At::Magazine
        }
        Some((Stage::SlideForward, part)) if plan.slide.is_some() && part < RACKS_UNTIL => {
            At::Slide
        }
        Some((Stage::Shell, _)) if plan.gate.is_some() => At::Shells,
        Some((Stage::LookOver, _)) => At::Nothing,
        _ => At::Gun,
    }
}
