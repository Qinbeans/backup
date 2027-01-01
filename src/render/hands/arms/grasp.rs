//! Where the two hands are at a gun, and what they do there. Worked out without a window, so
//! that it can be tested that they never jump.

use backup_sim::player::Stage;
use backup_sim::utils::vec3::Vec3;

use super::super::blend::Blend;
use super::super::carry::{Carried, Moment, RING, SELECTOR, eased, in_hand};
use super::super::plan::Plan;
use super::reach::{self, Side};
use crate::content::models::{Placed, ZOOM};
use crate::utils::rotation::Rotation;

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
    /// The left one around a grip, and the right one under a handguard.
    LeftGrip,
    RightGuard,
    /// The right one around the knob of a bolt.
    RightRack,
    /// The right one around something round, such as a grenade.
    RightCup,
    /// The left one with a finger through a ring.
    Pull,
    /// Each of them around a haft, the thumb towards its other end.
    Fist,
    LeftFist,
}

impl Pose {
    pub const ALL: [Self; 13] = [
        Self::Grip,
        Self::Switch,
        Self::Cup,
        Self::Guard,
        Self::Hold,
        Self::Rack,
        Self::LeftGrip,
        Self::RightGuard,
        Self::RightRack,
        Self::RightCup,
        Self::Pull,
        Self::Fist,
        Self::LeftFist,
    ];

    /// Its folder among the hands.
    pub fn name(self) -> &'static str {
        match self {
            Self::Grip | Self::LeftGrip => "grip",
            Self::Switch => "switch",
            Self::Cup | Self::RightCup => "cup",
            Self::Guard | Self::RightGuard => "guard",
            Self::Hold => "hold",
            Self::Rack | Self::RightRack => "rack",
            Self::Pull => "pull",
            Self::Fist | Self::LeftFist => "fist",
        }
    }

    /// Whether it is the model for the other hand, seen in a mirror.
    pub fn is_mirrored(self) -> bool {
        matches!(
            self,
            Self::LeftGrip | Self::RightGuard | Self::RightRack | Self::RightCup | Self::LeftFist
        )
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

/// Seconds from one thing to the next, and for each metre of a long way. A magazine that is
/// fetched is far from the gun.
const REACHES: f32 = 0.2;
const REACHES_A_METRE_IN: f32 = 0.42;
/// The part of closing a slide in which the hand is on it.
const RACKS_UNTIL: f32 = 0.72;
/// The same for looking into the chamber.
const PEEKS_UNTIL: f32 = 0.80;
/// Where the left hand waits while a short gun is looked over: below the view.
const AWAY: Vec3 = Vec3::new(-0.16, -0.42, -0.16);
/// A long gun is looked over in the other hands first, for its right side is seen when it
/// points to the right. Parts of looking it over: when each hand goes to the other's place,
/// and when each goes back. The gun is never without a hand.
const SWAPPED: [[f32; 2]; 2] = [[0.0, 0.40], [0.07, 0.46]];
/// The part of working a bolt in which the right hand is at it.
const BOLTS_UNTIL: f32 = 0.84;
/// The part of setting a sight in which the other hand is at it.
const SETS_UNTIL: f32 = 0.62;
/// The same at the lever of a scope, which it stays at until the ring has turned.
const ZOOMS_UNTIL: f32 = 0.82;
/// The same for swinging a magnifier.
const SWINGS_UNTIL: f32 = 0.9;
/// The same for folding a stock.
const FOLDS_UNTIL: f32 = 0.72;
/// The part of turning a selector in which the thumb is up at it, or the other hand around it.
const THUMB_UP: [f32; 2] = [0.12, 0.72];
const TWISTS_UNTIL: f32 = 0.72;
/// Where the next shell comes from, seen from where it goes in, and when it is there, let go
/// of, and the hand on its way back, as parts of loading one.
const FETCHED: Vec3 = Vec3::new(-0.05, -0.15, 0.09);
/// How far the grips below a barrel lean over to the left, in degrees.
const LEANS: f32 = -45.0;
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
    /// The selector, if that is around its barrel.
    Ring,
    /// The sight, to set it.
    Knob,
    /// The lever of its ring, to zoom it.
    Zoom,
    /// What enlarges that, to swing it.
    Magnifier,
    /// The stock, to fold it.
    Stock,
    /// Where the other hand is at rest.
    Other,
    Nothing,
}

/// Remembers where the hands were, to go on from there.
#[derive(Debug, Default)]
pub struct Grasp {
    at: At,
    pose: Option<Pose>,
    left: Blend,
    /// Whether the right one is where the left one is at rest, and whether it is at the bolt.
    swapped: bool,
    bolts: bool,
    right: Blend,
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
        let support = plan.point("support").unwrap_or_default();
        let swapped = matches!(now.doing, Some((Stage::LookOver, part))
            if !plan.is_short() && is_swapped(Side::Right, part));
        let bolts = now.motion.works_bolt()
            && now.doing.is_some_and(|(stage, part)| match stage {
                Stage::Chamber => part < PEEKS_UNTIL,
                _ => part < BOLTS_UNTIL,
            });
        let knob = plan.bolt.filter(|_| bolts);
        let at_knob = knob.map(|(piece, knob)| {
            // It goes with the bolt, but does not turn with it.
            let on = in_hand(&plan.shape, carried.held, carried.placed[piece]);
            let turn = carried.held.turn;
            let by = on.put(knob) + turn.turn(wrists[Pose::RightRack as usize]);
            Hand {
                pose: Pose::RightRack,
                wrist: Placed { turn, by },
            }
        });
        let at_rest = match (swapped, thumb) {
            (true, _) => hand(Pose::RightGuard, piece("support"), support),
            (false, true) => hand(Pose::Switch, piece("grip"), Vec3::ZERO),
            (false, false) => hand(Pose::Grip, piece("grip"), Vec3::ZERO),
        };
        let wanted = at_knob.unwrap_or(at_rest);
        let changes = (swapped, bolts) != (self.swapped, self.bolts);
        let right = followed(&mut self.right, wanted, changes, carried.held, delta);
        (self.swapped, self.bolts) = (swapped, bolts);

        let twists = carried.twisting.is_some_and(|part| part < TWISTS_UNTIL);
        let at = match at(plan, now) {
            At::Gun if twists => At::Ring,
            at => at,
        };
        let part = now.doing.map_or(1.0, |(_, part)| part);
        let wanted = match (at, plan.end_of(carried.magazine), plan.slide) {
            (At::Magazine, Some((piece, under)), _) => hand(Pose::Hold, piece, under),
            (At::Slide, _, Some((piece, back))) => hand(Pose::Rack, piece, back),
            (At::Shells, ..) => {
                let [there, leaves] = LOADS;
                let near = eased(part / there) * (1.0 - eased((part - leaves) / (1.0 - leaves)));
                let (piece, gate) = plan.gate.unwrap_or_default();
                hand(Pose::Hold, piece, gate + FETCHED * (1.0 - near))
            }
            (At::Ring, ..) => {
                let mut pieces = plan.shape.pieces.iter();
                let ring = pieces.position(|piece| piece.name == SELECTOR);
                let at = plan.point(RING).unwrap_or(support);
                hand(Pose::Guard, ring.unwrap_or(0), at)
            }
            (At::Knob, ..) => {
                let (piece, at) = plan.knob.unwrap_or_default();
                hand(Pose::Rack, piece, at)
            }
            (At::Zoom, ..) => {
                let piece = piece(ZOOM);
                let on = in_hand(&plan.shape, carried.held, carried.placed[piece]);
                let lever = plan.point(ZOOM).unwrap_or_default();
                // It goes along with the lever, and the elbow bends so that the wrist does not.
                let wrist = wrists[Pose::Rack as usize];
                let at = on.put(lever);
                let turn = reach::along(Side::Left, reach::DOWN, wrist, at, carried.held.turn);
                Hand {
                    pose: Pose::Rack,
                    wrist: Placed {
                        turn,
                        by: at + turn.turn(wrist),
                    },
                }
            }
            (At::Magnifier, ..) => {
                let body = plan.magnifier.as_ref().map(|magnified| magnified.body);
                let (piece, at) = body.unwrap_or_default();
                let on = in_hand(&plan.shape, carried.held, carried.placed[piece]);
                // It goes along, but does not turn over with it.
                let turn = carried.held.turn;
                let by = on.put(at) + turn.turn(wrists[Pose::Rack as usize]);
                Hand {
                    pose: Pose::Rack,
                    wrist: Placed { turn, by },
                }
            }
            (At::Stock, ..) => {
                let (piece, middle) = plan.stock.unwrap_or_default();
                let on = in_hand(&plan.shape, carried.held, carried.placed[piece]);
                // It goes with the stock, but does not turn over with it.
                let turn = carried.held.turn;
                let by = on.put(middle) + turn.turn(wrists[Pose::Hold as usize]);
                Hand {
                    pose: Pose::Hold,
                    wrist: Placed { turn, by },
                }
            }
            (At::Other, ..) => hand(Pose::LeftGrip, piece("grip"), Vec3::ZERO),
            (At::Nothing, ..) => Hand {
                pose: self.pose.unwrap_or(Pose::Guard),
                wrist: Placed {
                    by: AWAY,
                    ..Placed::AT_REST
                },
            },
            _ if plan.is_short() => hand(Pose::Cup, piece("grip"), Vec3::ZERO),
            _ => match plan.point("fore") {
                // Around a grip that leans over to it.
                Some(fore) if plan.shape.leans() => {
                    let piece = piece("fore");
                    let on = in_hand(&plan.shape, carried.held, carried.placed[piece]);
                    let leans = Rotation::about(2, LEANS);
                    let wrist = leans.turn(wrists[Pose::LeftGrip as usize]);
                    Hand {
                        pose: Pose::LeftGrip,
                        wrist: Placed {
                            turn: leans.then(on.turn),
                            by: on.put(fore + wrist),
                        },
                    }
                }
                // Below one that stands in the middle, as below a handguard.
                Some(fore) => hand(Pose::Guard, piece("fore"), fore),
                None => hand(Pose::Guard, piece("support"), support),
            },
        };
        self.pose = Some(wanted.pose);
        let left = followed(&mut self.left, wanted, at != self.at, carried.held, delta);
        self.at = at;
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

/// Where a hand is on its way to where it is wanted. Seen from the gun, so that it goes with
/// it, however fast that is moved.
fn followed(way: &mut Blend, wanted: Hand, changes: bool, held: Placed, delta: f32) -> Hand {
    let from_gun = seen_from(held, wanted.wrist);
    if changes {
        let far = way.way_to(from_gun);
        way.change(from_gun, REACHES.max(far * REACHES_A_METRE_IN));
    }
    Hand {
        wrist: way.follow(from_gun, delta).on(held),
        ..wanted
    }
}

fn is_swapped(side: Side, part: f32) -> bool {
    let [from, to] = SWAPPED[usize::from(side == Side::Left)];
    (from..to).contains(&part)
}

/// The opposite of [`Placed::on`].
fn seen_from(parent: Placed, placed: Placed) -> Placed {
    let back = parent.turn.back();
    Placed {
        turn: placed.turn.then(back),
        by: back.turn(placed.by - parent.by),
    }
}

fn at(plan: &Plan, now: &Moment) -> At {
    // The bolt of a gun with a pump is pulled by its handle only when that stays still.
    let closes = now.motion.closes_bolt();
    let by_bolt = plan.magazine.is_some() || now.motion.is_semi();
    // The other hand works that one.
    let by_bolt = by_bolt && !now.motion.has_bolt();
    match now.doing {
        Some((Stage::MagazineOut | Stage::MagazineIn | Stage::Check | Stage::Count, _))
            if plan.magazine.is_some() =>
        {
            At::Magazine
        }
        Some((Stage::SlideForward, part)) if plan.slide.is_some() && part < RACKS_UNTIL => {
            At::Slide
        }
        Some((Stage::Chamber, part)) if by_bolt && plan.slide.is_some() && part < PEEKS_UNTIL => {
            At::Slide
        }
        Some((Stage::Pump, part)) if closes && plan.slide.is_some() && part < RACKS_UNTIL => {
            At::Slide
        }
        Some((Stage::Shell, _)) if plan.gate.is_some() => At::Shells,
        Some((Stage::Adjust, part)) if plan.point(ZOOM).is_some() && part < ZOOMS_UNTIL => At::Zoom,
        Some((Stage::Adjust, part))
            if plan.point(ZOOM).is_none() && plan.knob.is_some() && part < SETS_UNTIL =>
        {
            At::Knob
        }
        Some((Stage::Swing, part)) if plan.magnifier.is_some() && part < SWINGS_UNTIL => {
            At::Magnifier
        }
        Some((Stage::Fold, part)) if plan.stock.is_some() && part < FOLDS_UNTIL => At::Stock,
        // Nobody holds a long gun out with one arm.
        Some((Stage::LookOver, _)) if plan.is_short() => At::Nothing,
        Some((Stage::LookOver, part)) if is_swapped(Side::Left, part) => At::Other,
        _ => At::Gun,
    }
}
