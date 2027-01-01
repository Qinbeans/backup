//! How a gun is carried from moment to moment: at the hip or at the eye, up to be worked on,
//! or turned around to be looked at. It is worked out here without a window, so that it can
//! be tested that nothing ever jumps.

use backup_sim::STEP;
use backup_sim::player::{Magazine, SETTLES, Stage, room};
use backup_sim::utils::vec3::Vec3;

use super::blend::{Blend, Takes};
use super::clear::arc;
use super::dial::{self, Dial};
use super::motion::{Belongs, CHAMBERS_APART, DRUM, Motion};
use super::plan::{CANTED_BY, Plan, VOXEL};
use crate::content::models::{FOLD, Placed, Shape};
use crate::utils::rotation::Rotation;

/// Degrees that a gun leans over halfway to the eye.
pub const LEANING: f32 = 7.0;
/// How much of a shot's push back is left at the eye.
pub const PUSHED_AIMED: f32 = 0.6;
/// How a gun is held to work on it: where to from the hip, in metres, and how far its muzzle
/// goes up and to the left and its top to the left, in degrees. The magazine comes out towards the other hand.
const WORKING: Vec3 = Vec3::new(-0.055, 0.105, -0.050);
const WORKING_TURN: [f32; 3] = [28.0, 0.0, -22.0];
/// How much further up and away it goes for each metre that its magazine is behind the grip: that
/// of a bullpup would be out of view.
const WORKING_BEHIND: Vec3 = Vec3::new(-0.3, 0.9, -1.9);
/// The same for guns that are loaded from below, shell by shell: the muzzle also goes to the left,
/// or there would only be its stock to see.
const TIPPED: Vec3 = Vec3::new(0.0, 0.050, -0.080);
const TIPPED_TURN: [f32; 3] = [12.0, 35.0, 15.0];
/// To look into the chamber: the muzzle to the right and rolled over, so that the port is up and
/// the hand comes to it from the side, not across the view. More so for a short gun, which would
/// be hidden between the hands.
const PEEKING: Vec3 = Vec3::new(-0.060, 0.080, -0.080);
const PEEKING_TURN: [f32; 3] = [20.0, -26.0, 52.0];
/// The hand from the grip opens a bolt that is worked by hand, and its arm would hide all of it:
/// there the muzzle goes to the left, and one sees the bolt come out at the back.
const PEEKING_BOLT: Vec3 = Vec3::new(-0.060, 0.070, -0.120);
const PEEKING_BOLT_TURN: [f32; 3] = [4.0, 24.0, 22.0];
const PEEKING_SHORT: Vec3 = Vec3::new(-0.095, 0.095, -0.090);
const PEEKING_SHORT_TURN: [f32; 3] = [28.0, -44.0, 32.0];
/// Looking it over, its right side first and then its left one: how far its muzzle goes up and
/// to the left and its top to the left, in degrees. The hand at the grip is always the one on
/// its own side, so that no wrist bends too far: a long gun changes hands in between. A short
/// one stays in the right hand, which cannot turn it as far to the right.
const SHOWN_TURNS: [[f32; 3]; 2] = [[24.0, -62.0, 15.0], [24.0, 62.0, -15.0]];
const SHOWN_SHORT_TURN: [f32; 3] = [30.0, -40.0, 10.0];
/// How far to the right and up its middle is then, in metres, and how many times its length
/// away from the eye.
const SHOWN_RIGHT: [f32; 2] = [0.01, -0.01];
const SHOWN_SHORT_RIGHT: f32 = 0.03;
const SHOWN_HIGH: f32 = -0.015;
const SHOWN_AWAY: f32 = 0.72;
/// The least of that, in metres: a short gun is nearly as high as it is long.
const SHOWN_LEAST: f32 = 0.25;
/// When the first side is there, when it goes, when the other is there, and when that goes,
/// as parts of the whole.
const SIDES: [f32; 4] = [0.17, 0.38, 0.62, 0.83];
/// Where a gun goes to be put away, in metres from where it is held, apart from how far
/// down, and how far its muzzle goes down and to the left and its top to the left on the way,
/// in degrees.
const STOWED: Vec3 = Vec3::new(0.05, 0.0, 0.03);
const STOWED_TURN: [f32; 3] = [-38.0, 16.0, 24.0];
/// Where a gun is in a sprint, from the hip, and how far its muzzle goes down and to the left
/// and its top to the left: across the body, and still to be seen.
const RUNNING: Vec3 = Vec3::new(-0.045, -0.035, 0.010);
const RUNNING_TURN: [f32; 3] = [-24.0, 46.0, 10.0];
/// The same for a gun with a stock, which would swing up into the view.
const RUNNING_LONG: Vec3 = Vec3::new(-0.030, -0.095, 0.020);
const RUNNING_LONG_TURN: [f32; 3] = [-10.0, 30.0, 6.0];
/// From which length on guns are long, and how long the longest are, in metres.
const LONG: [f32; 2] = [0.25, 0.60];
/// Where a short gun and a long one go beside being pulled in when there is no room in front of
/// it, in metres.
const CROWDED: Vec3 = Vec3::new(0.0, -0.02, -0.03);
const CROWDED_LONG: Vec3 = Vec3::new(0.05, -0.17, -0.05);
/// One that is held further from the eye than this is pulled in by as much more, in metres.
const CROWDED_FAR: f32 = 0.37;
/// And how far it leans over to the left then, in degrees.
const CROWDED_OVER: f32 = 12.0;
/// How far below the edge of the view it ends, in metres.
const STOWED_BELOW: f32 = 0.03;
/// The part of taking it out in which it only comes up, before it starts to level.
const LEVELS_AFTER: f32 = 0.22;
/// How far working the pump moves the whole gun back, in metres, and the part of it in which it is
/// still jumping from the shot.
const PUMPED: f32 = 0.014;
const PUMPED_AFTER: f32 = 0.2;
/// Degrees that the muzzle jerks up when something snaps into place.
const NUDGED: f32 = 3.0;
/// Seconds to take a gun up to be worked on or looked at. Back it goes as fast as the rules
/// say, because it can be fired then.
const TAKEN_UP: f32 = 0.2;
const BACK: f32 = SETTLES as f32 * STEP;
/// Seconds in which a magazine that is let go of is out of sight, or one that was taken out
/// to change it is back in.
const DROPS: f32 = 0.24;
/// The piece that a selector turns, and the clip that says how that and others move with it:
/// they are at each position after as many seconds as that has as its number.
pub const SELECTOR: &str = "selector";
/// Another piece of a selector, for the thumb, if safe is not a position of the first one.
const SAFETY: &str = "safety";
/// Where the other hand takes a selector that it turns.
pub const RING: &str = "ring";
/// Seconds in which the lever goes from any position to the next, how long the thumb takes
/// in all, and when the lever begins to move.
const TURNS_IN: f32 = 0.09;
const SWITCHES_IN: f32 = 0.44;
const TURNS_AFTER: f32 = 0.17;
/// Seconds in which a gun comes up for that, and goes down again.
const LOWERS_IN: f32 = 0.18;
/// How far a gun comes up at the hip meanwhile, in metres, and how far its muzzle goes up and
/// to the left and its top to the left, in degrees, so that one sees the lever; and how much
/// of that is left at the eye.
const SWITCHED: Vec3 = Vec3::new(-0.005, 0.070, -0.060);
const SWITCHED_TURN: [f32; 3] = [6.0, 30.0, -10.0];
const SWITCHED_AIMED: f32 = 0.12;

/// How far a gun goes ahead while its stock is folded, in metres, and its turn: its muzzle goes up
/// and to the left, so that the stock is not behind the eye.
const FOLDING: Vec3 = Vec3::new(-0.060, 0.060, -0.200);
const FOLDING_TURN: [f32; 3] = [8.0, 42.0, -8.0];
/// Parts of that in which the stock moves. The hand has to get there first.
const FOLDS: [f32; 2] = [0.30, 0.68];
/// Seconds in which it would go all the way at most, also if it is let go of in the middle.
const FOLDS_IN: f32 = 0.25;
/// How far a magnifier swings, in degrees, so that all of it is below what one looks along, and the
/// least that takes, in seconds.
const SWINGS: f32 = 115.0;
const SWINGS_IN: f32 = 0.2;

/// How a gun is swung at somebody: where to from where it is held, in metres, and how far its
/// muzzle goes up and to the left and its top to the left, in degrees. First it is drawn back, and
/// then a long gun goes across with its side ahead, and a short one down with its muzzle.
const DRAWN_BACK: Vec3 = Vec3::new(0.020, 0.020, 0.070);
const DRAWN_BACK_TURN: [f32; 3] = [24.0, -10.0, -14.0];
const STRUCK: Vec3 = Vec3::new(-0.030, 0.070, -0.200);
const STRUCK_TURN: [f32; 3] = [16.0, 74.0, 12.0];
const DRAWN_BACK_SHORT: Vec3 = Vec3::new(0.030, 0.100, 0.060);
const DRAWN_BACK_SHORT_TURN: [f32; 3] = [52.0, -8.0, -12.0];
const STRUCK_SHORT: Vec3 = Vec3::new(-0.070, 0.060, -0.170);
const STRUCK_SHORT_TURN: [f32; 3] = [-14.0, 22.0, 34.0];
/// Parts of that: when it is drawn back, when it lands, as the rules say, and from when on it
/// comes back.
const STRIKES: [f32; 3] = [0.24, 0.50, 0.57];
/// How much less of it there is when there is no room at all.
const HELD_UP: f32 = 0.75;

/// What there is to know about a moment.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// From 0, at the hip, to 1, at the eye.
    pub aimed: f32,
    /// How far it is rolled over to its second sight, from 0 to 1.
    pub canted: f32,
    /// How far its magnifier is swung aside, from 0 to 1.
    pub aside: f32,
    /// How the first sight is set.
    pub setting: u8,
    /// It is on its way up to the eye.
    pub aiming: bool,
    /// How far goggles are down before the eyes, from 0 to 1.
    pub goggled: f32,
    /// How far from there it is by walking and breathing, in metres.
    pub moved: Vec3,
    /// How many degrees up and to the right injuries turn it.
    pub off: [f32; 2],
    /// How far it has been taken out, from 0 to 1.
    pub raised: f32,
    /// How far it is lowered to sprint, from 0 to 1.
    pub lowered: f32,
    /// How far its muzzle is up, as there is no room for it, from 0 to 1.
    pub crowded: f32,
    /// How much of a shot's jump is left in it, from 1 to 0, and how many degrees it still
    /// points up.
    pub thrown: f32,
    pub above: f32,
    /// How much is left of something snapping into place, from 1 to 0.
    pub nudged: f32,
    /// What hands do with it, and how much of that is done, from 0 to 1.
    pub doing: Option<(Stage, f32)>,
    pub motion: Motion,
    /// The shots come out of what is under it.
    pub under: bool,
}

/// The ways to hold a gun, apart from how near it is to the eye.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stance {
    #[default]
    Ready,
    Working,
    Tipped,
    Shown,
    /// To look into the chamber.
    Peeking,
    /// Far enough ahead that one sees its stock.
    Folding,
    /// On its way to somebody and back.
    Striking,
}

/// Where everything of a gun is.
#[derive(Clone, Debug, PartialEq)]
pub struct Carried {
    /// Where its grip is, and how it is turned around that.
    pub held: Placed,
    /// Each piece in the gun, in voxels.
    pub placed: Vec<Placed>,
    /// The magazine that can be seen, if there is any.
    pub magazine: Option<Magazine>,
    /// How much of turning the selector is done, from 0 to 1, if that is what the thumb does.
    pub switching: Option<f32>,
    /// The same if that is what the other hand does.
    pub twisting: Option<f32>,
}

/// Remembers what was shown last, to go on from there.
#[derive(Debug, Default)]
pub struct Carry {
    /// How far the stock is from how it comes to the other way, from 0 to 1, if it was seen.
    stock: Option<f32>,
    /// The same for a magnifier and its way aside.
    swung: Option<f32>,
    /// The ring of a scope.
    ring: Dial,
    stance: Stance,
    gun: Blend,
    pieces: Vec<Blend>,
    motion: Motion,
    /// The magazine that was on its way in when that was broken off, and the seconds for
    /// which it can still be seen going away.
    dropped: Option<(Magazine, f32)>,
    lever: Lever,
}

/// The selector's lever, as it is shown.
#[derive(Clone, Copy, Debug, Default)]
struct Lever {
    /// The position it was asked to be in last. None if nobody has seen it yet.
    to: Option<usize>,
    from: f32,
    /// Seconds since it was asked to.
    since: f32,
    /// How far the gun is up for it, from 0 to 1.
    up: f32,
}

impl Lever {
    fn follow(&mut self, position: usize, delta: f32) {
        self.since += delta;
        let rises = self.since < SWITCHES_IN - LOWERS_IN;
        let way = if rises { delta } else { -delta };
        self.up = (self.up + way / LOWERS_IN).clamp(0.0, 1.0);
        if self.to != Some(position) {
            let seen = self.to.is_some();
            let at = self.at();
            *self = Self {
                to: Some(position),
                from: if seen { at } else { position as f32 },
                since: if seen { 0.0 } else { SWITCHES_IN },
                up: self.up,
            };
        }
    }

    /// Between which positions it is.
    fn at(&self) -> f32 {
        let to = self.to.unwrap_or(0) as f32;
        let part = eased((self.since - TURNS_AFTER) / TURNS_IN);
        self.from + (to - self.from) * part
    }

    fn done(&self) -> Option<f32> {
        let done = self.since / SWITCHES_IN;
        (self.to.is_some() && done < 1.0).then_some(done)
    }

    /// Whether this piece moves on the way.
    fn moves(&self, shape: &Shape, piece: &str) -> bool {
        let Ok(clip) = shape.clip(SELECTOR) else {
            return false;
        };
        let to = self.to.unwrap_or(0) as f32;
        clip.moved(piece, self.from) != clip.moved(piece, to)
    }
}

impl Carry {
    /// Nobody sees it any more.
    pub fn put_away(&mut self) {
        *self = Self::default();
    }

    /// Where everything is, `delta` seconds after the last time.
    pub fn follow(&mut self, plan: &Plan, now: &Moment, delta: f32) -> Carried {
        let stance = stance(now.doing.map(|(stage, _)| stage), plan.magazine.is_some());
        let wanted = wanted(plan, now, stance);
        if stance != self.stance {
            let takes = match stance {
                // Below the eye, where nothing of it sweeps over the view, and straight up:
                // not first back to the side.
                Stance::Ready if now.aiming => Takes {
                    side: BACK.max((1.0 - now.aimed) * plan.raise),
                    ..Takes::all(BACK)
                },
                Stance::Ready => Takes::all(BACK),
                _ => Takes::all(TAKEN_UP),
            };
            self.gun.change_in(wanted, takes);
            self.stance = stance;
        }
        let gun = self.gun.follow(wanted, delta);
        self.lever.follow(now.motion.position, delta);
        self.fold(now, delta);
        self.swing(now, delta);
        let zoomed = dial::zoomed(plan.dot.as_ref(), now.setting);
        let sights = [self.ring.follow(zoomed, delta), now.canted];
        let (placed, magazine) = self.pieces(&plan.shape, now.motion, sights, delta);
        let done = self.lever.done();
        let moves = |piece| self.lever.moves(&plan.shape, piece);
        let has = |name| plan.shape.pieces.iter().any(|piece| piece.name == name);
        let switching = done.filter(|_| !has(SAFETY) || moves(SAFETY));
        let twisting = done.filter(|_| plan.point(RING).is_some() && moves(SELECTOR));
        let mut held = jolted(plan, now, gun);
        let much = eased(self.lever.up) * (1.0 + (SWITCHED_AIMED - 1.0) * now.aimed);
        held.turn = held.turn.then(turned(SWITCHED_TURN, much));
        held.by += SWITCHED * much;
        Carried {
            held,
            placed,
            magazine,
            switching,
            twisting,
        }
    }

    fn fold(&mut self, now: &Moment, delta: f32) {
        let is = f32::from(u8::from(now.motion.flipped));
        let wanted = match now.doing {
            Some((Stage::Fold, part)) => {
                let [from, to] = FOLDS;
                is + (1.0 - 2.0 * is) * eased((part - from) / (to - from))
            }
            _ => is,
        };
        let most = delta / FOLDS_IN;
        let before = self.stock.unwrap_or(wanted);
        self.stock = Some(before + (wanted - before).clamp(-most, most));
    }

    /// However the rules leave it, it takes a while.
    fn swing(&mut self, now: &Moment, delta: f32) {
        let most = delta / SWINGS_IN;
        let before = self.swung.unwrap_or(now.aside);
        self.swung = Some(before + (now.aside - before).clamp(-most, most));
    }

    fn pieces(
        &mut self,
        shape: &Shape,
        motion: Motion,
        sights: [f32; 2],
        delta: f32,
    ) -> (Vec<Placed>, Option<Magazine>) {
        let before = std::mem::replace(&mut self.motion, motion);
        if let Some(magazine) = before.magazine.filter(|_| motion.magazine.is_none()) {
            self.dropped = Some((magazine, DROPS));
        } else if motion.magazine.is_some() {
            self.dropped = None;
        }
        self.dropped = self
            .dropped
            .map(|(magazine, left)| (magazine, left - delta));
        self.dropped = self.dropped.filter(|(_, left)| *left > 0.0);

        let mut wanted = motion.place(shape);
        if self.dropped.is_some() {
            motion.drop_magazine(shape, &mut wanted);
        }
        self.pieces.resize(shape.pieces.len(), Blend::default());
        let new = !motion.goes_on_from(&before);
        let was_seen = before.magazine.is_some() || self.dropped.is_some();
        for ((blend, piece), wanted) in self.pieces.iter_mut().zip(&shape.pieces).zip(&mut wanted) {
            let of_gun = Belongs::of(piece) == Belongs::ToGun;
            let drops = !of_gun && self.dropped.is_some();
            if (of_gun && motion.fires()) || (!of_gun && !was_seen) {
                blend.cut();
            } else if new && piece.name == DRUM {
                blend.change_alike(*wanted, BACK, CHAMBERS_APART);
            } else if new && !(drops && before.magazine.is_none()) {
                // In a reload it may be far away.
                let far = !of_gun && (drops || before.reloads());
                blend.change(*wanted, if far { DROPS } else { BACK });
            }
            *wanted = blend.follow(*wanted, delta);
        }
        if let Ok(clip) = shape.clip(SELECTOR) {
            for (piece, wanted) in shape.pieces.iter().zip(&mut wanted) {
                // Beside what else moves it: a pump can slide ahead to where it stays still.
                if let Some(turned) = clip.moved(&piece.name, self.lever.at()) {
                    wanted.turn = wanted.turn.then(turned.turn);
                    wanted.by += turned.by;
                }
            }
        }
        if let (Ok(clip), Some(stock)) = (shape.clip(FOLD), self.stock) {
            for (piece, wanted) in shape.pieces.iter().zip(&mut wanted) {
                if let Some(turned) = clip.moved(&piece.name, stock * clip.seconds()) {
                    *wanted = turned;
                }
            }
        }
        let swung = swung(self.swung.unwrap_or_default());
        for (piece, wanted) in shape.pieces.iter().zip(&mut wanted) {
            if Shape::swings(&piece.name) {
                *wanted = swung;
            }
        }
        shape.turn_sights(&mut wanted, sights);
        let magazine = motion
            .magazine
            .or(self.dropped.map(|(magazine, _)| magazine));
        (shape.placed(&wanted), magazine)
    }
}

fn stance(stage: Option<Stage>, has_magazine: bool) -> Stance {
    match stage {
        None | Some(Stage::Pump | Stage::Adjust | Stage::Cant | Stage::Swing) => Stance::Ready,
        Some(Stage::LookOver) => Stance::Shown,
        Some(Stage::Chamber) => Stance::Peeking,
        Some(Stage::Fold) => Stance::Folding,
        Some(Stage::Strike) => Stance::Striking,
        Some(_) if has_magazine => Stance::Working,
        Some(_) => Stance::Tipped,
    }
}

/// How what is on the hinge of a magnifier is turned, so far aside. It goes over to the left.
pub fn swung(aside: f32) -> Placed {
    Placed {
        turn: Rotation::about(2, SWINGS * eased(aside)),
        by: Vec3::ZERO,
    }
}

/// Slow to start and to stop.
pub fn eased(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// What `eased` makes this of, near enough.
pub fn uneased(part: f32) -> f32 {
    0.5 - ((1.0 - 2.0 * part.clamp(0.0, 1.0)).asin() / 3.0).sin()
}

/// Where a gun would be if it had always been held like this.
fn wanted(plan: &Plan, now: &Moment, stance: Stance) -> Placed {
    let near = eased(now.aimed);
    let leaning = (near * std::f32::consts::PI).sin() * LEANING;
    let behind = plan.magnifier.as_ref();
    let first = behind.map_or(plan.at_eye, |magnified| {
        magnified.at_eye.lerp(plan.at_eye, eased(now.aside))
    });
    let second = plan.canted.as_ref();
    let at_eye = second.map_or(first, |canted| first.lerp(canted.at_eye, eased(now.canted)));
    // Each only for what is on the gun, and the swing only while the first sight is used.
    let [swinging, rolling] = plan.on_the_way;
    let (aside, over) = (eased(now.aside), eased(now.canted));
    let detour = swinging * arc(aside) * (1.0 - over) + rolling * arc(over);
    let ahead = plan.for_goggles(aside, over) * now.goggled;
    let at_eye = at_eye + detour - Vec3::new(0.0, 0.0, ahead);
    let by = plan.at_hip.lerp(at_eye, near);
    let ready = Placed {
        turn: Rotation::about(2, leaning),
        by,
    };
    let aside = |away: Vec3, [up, left, over]: [f32; 3]| Placed {
        turn: Rotation::about(2, over + leaning)
            .then(Rotation::about(0, up))
            .then(Rotation::about(1, left)),
        by: by + away,
    };
    match stance {
        Stance::Ready => ready,
        Stance::Working => {
            let behind = plan.point("magazine").map_or(0.0, |at| at.z.max(0.0));
            aside(WORKING + WORKING_BEHIND * behind, WORKING_TURN)
        }
        Stance::Tipped => aside(TIPPED, TIPPED_TURN),
        Stance::Folding => aside(FOLDING, FOLDING_TURN),
        Stance::Peeking if plan.is_short() => aside(PEEKING_SHORT, PEEKING_SHORT_TURN),
        Stance::Peeking if now.motion.has_bolt() => aside(PEEKING_BOLT, PEEKING_BOLT_TURN),
        Stance::Peeking => aside(PEEKING, PEEKING_TURN),
        Stance::Striking => {
            let (by, turn) = struck(plan, now.doing.map_or(1.0, |(_, part)| part));
            // As far ahead as there is room. Held up in front of a wall it only gets a push, and
            // so it stays in sight.
            let room = 1.0 - now.crowded;
            let less = 1.0 - now.crowded * HELD_UP;
            let by = Vec3::new(by.x * less, by.y * less, by.z * room);
            aside(by, turn.map(|turn| turn * less))
        }
        Stance::Shown => shown(plan, ready, now.doing.map_or(1.0, |(_, part)| part)),
    }
}

/// How far a gun is from where it is held, and how it is turned, at a part of a strike.
fn struck(plan: &Plan, part: f32) -> (Vec3, [f32; 3]) {
    let (back, back_turn, ahead, ahead_turn) = match plan.is_short() {
        true => (
            DRAWN_BACK_SHORT,
            DRAWN_BACK_SHORT_TURN,
            STRUCK_SHORT,
            STRUCK_SHORT_TURN,
        ),
        false => (DRAWN_BACK, DRAWN_BACK_TURN, STRUCK, STRUCK_TURN),
    };
    let [drawn, lands, leaves] = STRIKES;
    let up = eased(part / drawn);
    // It is fastest where it lands.
    let over = ((part - drawn) / (lands - drawn)).clamp(0.0, 1.0).powi(2);
    let home = 1.0 - eased((part - leaves) / (1.0 - leaves));
    let between = |from: f32, to: f32| (from * up + (to - from * up) * over) * home;
    (
        Vec3::new(
            between(back.x, ahead.x),
            between(back.y, ahead.y),
            between(back.z, ahead.z),
        ),
        std::array::from_fn(|i| between(back_turn[i], ahead_turn[i])),
    )
}

/// First its right side, then its left one. It turns around its own middle.
fn shown(plan: &Plan, ready: Placed, part: f32) -> Placed {
    let [here, goes, there, back] = SIDES;
    let up = eased(part / here) * (1.0 - eased((part - back) / (1.0 - back)));
    let other = eased((part - goes) / (there - goes));
    let between = |[right, left]: [f32; 2]| right + (left - right) * other;
    let ([mut right, left], [mut near, far]) = (SHOWN_TURNS, SHOWN_RIGHT);
    if plan.is_short() {
        (right, near) = (SHOWN_SHORT_TURN, SHOWN_SHORT_RIGHT);
    }
    let turn = turned(std::array::from_fn(|i| between([right[i], left[i]])), up);
    let away = (plan.length() * SHOWN_AWAY).max(SHOWN_LEAST);
    let middle = Vec3::new(between([near, far]), SHOWN_HIGH, -away);
    let by = middle - turn.turn(plan.middle);
    Placed {
        turn,
        by: ready.by.lerp(by, up),
    }
}

/// How much hands that shake are kept from bringing a gun up, from 0 to 1: wholly when one
/// magazine takes the place of another, and less and less before and after that.
fn hides(doing: Option<(Stage, f32)>) -> f32 {
    match doing {
        Some((Stage::MagazineOut, part)) => eased((part * 2.0).min(1.0)),
        Some((Stage::MagazineIn, part)) => eased(((1.0 - part) * 2.0).min(1.0)),
        _ => 0.0,
    }
}

/// What happens to a gun wherever it is held: shots, the pump, walking and injuries.
fn jolted(plan: &Plan, now: &Moment, gun: Placed) -> Placed {
    let Moment {
        aimed,
        canted,
        thrown,
        above,
        nudged,
        moved,
        off: [off_up, off_right],
        raised,
        lowered: runs,
        crowded,
        ..
    } = *now;
    let either = |[hip, eye]: [f32; 2]| hip + (eye - hip) * aimed;
    let up = either([plan.jump.up * thrown, above]) + NUDGED * nudged;
    let pushed = plan.jump.back * either([1.0, PUSHED_AIMED]) * thrown;
    // Or one would see how one magazine takes the place of another.
    let hides = hides(now.doing);
    let held_down = |up: f32| up - up.max(0.0) * hides;
    let (off_up, moved) = (
        held_down(off_up),
        Vec3::new(moved.x, held_down(moved.y), moved.z),
    );
    let pumped = match now.doing {
        Some((Stage::Pump, part)) => {
            let part = ((part - PUMPED_AFTER) / (1.0 - PUMPED_AFTER)).max(0.0);
            (part * std::f32::consts::PI).sin().powi(2) * PUMPED
        }
        _ => 0.0,
    };
    // It is up before it is level, and tips before it goes down.
    // Out of sight it goes fastest, or it would be gone for too long.
    let lowered = (1.0 - raised).powf(1.7);
    let tipped = 1.0 - eased((raised - LEVELS_AFTER) / (1.0 - LEVELS_AFTER));
    let stowed = stowed_turn(tipped);
    let runs = eased(runs) * (1.0 - crowded);
    let nearer = (-plan.at_hip.z - CROWDED_FAR).max(0.0) * crowded * crowded;
    let long = eased((plan.length() - LONG[0]) / (LONG[1] - LONG[0]));
    let turn =
        std::array::from_fn(|i| RUNNING_TURN[i] + (RUNNING_LONG_TURN[i] - RUNNING_TURN[i]) * long);
    let across = turned(turn, runs);
    let running = RUNNING.lerp(RUNNING_LONG, long);
    let away = STOWED - Vec3::new(0.0, down_to_stow(plan), 0.0);
    // First of all, so that whatever throws it up does so for the eye.
    let rolled = CANTED_BY * eased(aimed) * eased(canted);
    Placed {
        turn: Rotation::about(2, rolled)
            .then(Rotation::about(0, up + off_up + room::tipped(crowded)))
            .then(Rotation::about(1, -off_right))
            .then(gun.turn)
            .then(across)
            .then(stowed)
            .then(Rotation::about(2, CROWDED_OVER * crowded * crowded)),
        by: gun.by
            + moved
            + running * runs
            + away * lowered
            + CROWDED.lerp(CROWDED_LONG, long) * crowded
            + Vec3::new(
                0.0,
                -pumped * 0.2,
                pushed + pumped + room::pulled(crowded) + nearer,
            ),
    }
}

fn stowed_turn(part: f32) -> Rotation {
    turned(STOWED_TURN, part)
}

fn turned(turn: [f32; 3], part: f32) -> Rotation {
    let [down, left, over] = turn.map(|degrees| degrees * part);
    Rotation::about(2, over)
        .then(Rotation::about(0, down))
        .then(Rotation::about(1, left))
}

/// How far down a gun has to go to be out of sight: a short one not as far as a long one, or
/// nothing would be seen for too long.
fn down_to_stow(plan: &Plan) -> f32 {
    let half = (super::FIELD_OF_VIEW[0] / 2.0).to_radians().tan();
    let above = plan.corners().map(|corner| {
        let seen = plan.at_hip + STOWED + stowed_turn(1.0).turn(corner);
        seen.y - seen.z * half
    });
    above.into_iter().fold(0.0, f32::max) + STOWED_BELOW
}

/// A piece that is `placed` in a gun, which is `held` by its grip. What it is `put` on is in
/// metres from the grip.
pub fn in_hand(shape: &Shape, held: Placed, placed: Placed) -> Placed {
    let [x, y, z] = shape.point("grip").unwrap_or_default();
    let grip = Vec3::new(x, y, z);
    let from_grip = Placed {
        turn: placed.turn,
        by: (placed.put(grip) - grip) * VOXEL,
    };
    from_grip.on(held)
}
