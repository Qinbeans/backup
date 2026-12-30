//! How the body of another player is held, put together from several clips: one says what the legs do,
//! another how the gun is held, and one is for lying down. The clips are made by
//! `art/models/player/moves.py`.

use anyhow::Result;
use backup_sim::health::Limb;
use backup_sim::injuries::Sway;
use backup_sim::level::collision::Body as Room;
use backup_sim::player::{BODY, EYE_HEIGHT, Player, Stage, WALK_SPEED};
use backup_sim::utils::vec3::Vec3;

use crate::content::models::{Placed, Shape};
use crate::render::body::{POSES, swinging};
use crate::render::swings::Held;
use crate::utils::rotation::Rotation;

/// How high the eyes are of whoever crouches and lies down, in metres, as the rules have it.
const CROUCHED: f32 = 1.1;
const LYING: f32 = 0.35;
/// How far a body leans over to the side at most, in degrees.
const LEANS: f32 = 25.0;
/// How far legs turn at most to where somebody goes, in degrees. Whoever goes further back than
/// `BACK` walks backwards.
const TURNS: f32 = 60.0;
const BACK: f32 = 100.0;
/// How much of looking up and down is done with the back, and how far at most, in degrees.
const BENDS: f32 = 0.35;
const BENT: f32 = 18.0;
/// How far a shot throws the gun up, in degrees.
const THROWS: f32 = 6.0;
/// Seconds for which a hit is seen, and how much of that clip.
const JOLTS: f32 = 0.16;
const JOLTED: f32 = 0.7;
/// How far a chest that heaves bends over, in degrees, and how far shaking arms go beyond the shots.
const HEAVES: f32 = 9.0;
const SHAKES: f32 = 3.0;
/// How far somebody lurches over a broken leg, and leans towards it, in degrees.
const LURCHES: f32 = 13.0;
const LIMPS: f32 = 4.0;

const CLIPS: [&str; 20] = [
    "stand",
    "jog",
    "sprint",
    "creep",
    "upright",
    "crouched",
    "ready",
    "aimed",
    "lowered",
    "raised",
    "load",
    "look",
    "work",
    "strike",
    "mend",
    "prone",
    "crawl",
    "prone_work",
    "die",
    "hurt",
];

/// Whether the model has all of them.
pub fn check(shape: &Shape) -> Result<()> {
    CLIPS
        .into_iter()
        .try_for_each(|name| shape.clip(name).map(drop))
}

/// All that a pose depends on.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub player: &'a Player,
    /// Which way they look, in degrees to the right and up.
    pub yaw: f32,
    pub pitch: f32,
    pub has_gun: bool,
    /// How they hold what is only swung.
    pub swings: Option<Held>,
    /// Seconds for which they have been dead.
    pub dead: Option<f32>,
    /// Seconds since something hit them.
    pub since_hurt: f32,
    /// What standing around goes by, in seconds.
    pub time: f32,
}

/// A pose that is put together, with the pieces in the order of the model.
type Pose = Vec<Placed>;

/// How far it is from one to the other, from 0 to 1.
fn share(from: f32, to: f32, at: f32) -> f32 {
    ((at - from) / (to - from)).clamp(0.0, 1.0)
}

/// How far down somebody is: from standing to crouching, and from there to lying down.
fn down(body: Room) -> [f32; 2] {
    let eyes = body.height - (BODY.height - EYE_HEIGHT);
    [
        share(EYE_HEIGHT, CROUCHED, eyes),
        share(CROUCHED, LYING, eyes),
    ]
}

fn blended(a: Placed, b: Placed, much: f32) -> Placed {
    if much <= 0.0 {
        return a;
    }
    if much >= 1.0 {
        return b;
    }
    let way = a.turn.back().then(b.turn).as_one();
    Placed {
        turn: a.turn.then(Rotation::of_one(way * much)),
        by: a.by.lerp(b.by, much),
    }
}

fn blend(a: Pose, b: Pose, much: f32) -> Pose {
    let pairs = a.into_iter().zip(b);
    pairs.map(|(a, b)| blended(a, b, much)).collect()
}

/// As many of them in a second as there are poses of anybody else.
fn snapped(seconds: f32) -> f32 {
    (seconds * POSES).floor() / POSES
}

/// Where the legs go, in degrees to the right of where they look, and whether that is backwards.
fn heading(player: &Player, yaw: f32) -> (f32, bool) {
    let way = player.velocity;
    let away = way.x.atan2(-way.z).to_degrees() - yaw;
    let away = (away + 180.0).rem_euclid(360.0) - 180.0;
    let is_back = away.abs() > BACK;
    let turned = if is_back {
        away - 180.0 * away.signum()
    } else {
        away
    };
    (turned.clamp(-TURNS, TURNS), is_back)
}

/// How far they lean to their left on broken legs, in degrees.
fn limping(player: &Player, moves: f32) -> f32 {
    if !player.limps() {
        return 0.0;
    }
    let [left, right] = Limb::LEGS.map(|leg| player.health.is_broken(leg));
    let stands = LIMPS * (f32::from(u8::from(left)) - f32::from(u8::from(right)));
    let part = snapped(player.steps().fract() / 2.0) * 2.0;
    let lurches = LURCHES * (part * std::f32::consts::PI).sin();
    let is_left = player.steps() as u32 % 2 == 0;
    let carries = if is_left { left } else { right };
    let side = if is_left { 1.0 } else { -1.0 };
    stands + if carries { side * lurches * moves } else { 0.0 }
}

/// The clip for what hands do, and the parts of it from the beginning of that to its end.
fn doing(stage: Stage) -> (&'static str, [f32; 2]) {
    match stage {
        Stage::MagazineOut => ("load", [0.0, 0.5]),
        Stage::MagazineIn => ("load", [0.5, 1.0]),
        Stage::Shell => ("load", [0.3, 0.9]),
        Stage::SlideForward | Stage::Pump | Stage::Adjust | Stage::Swing | Stage::Fold => {
            ("work", [0.0, 1.0])
        }
        Stage::Cant => ("ready", [0.0, 0.0]),
        Stage::Check | Stage::LookOver | Stage::Count | Stage::Chamber => ("look", [0.0, 1.0]),
        Stage::Strike => ("strike", [0.0, 1.0]),
    }
}

struct Poser<'a> {
    shape: &'a Shape,
    seen: Seen<'a>,
}

impl Poser<'_> {
    fn clip(&self, name: &str, seconds: f32) -> Pose {
        // That it has all of them was checked when it was loaded.
        let clip = self.shape.clip(name).ok();
        let pieces = self.shape.pieces.iter();
        let moved = pieces.map(|piece| clip?.moved(&piece.name, seconds));
        moved
            .map(|moved| moved.unwrap_or(Placed::AT_REST))
            .collect()
    }

    /// One that is as long as it takes to do something that is done so far.
    fn part(&self, name: &str, part: f32) -> Pose {
        let long = self.shape.clip(name).map_or(1.0, |clip| clip.seconds());
        self.clip(name, snapped(part * long))
    }

    /// How much they move, from 0 to 1.
    fn moves(&self) -> f32 {
        let player = self.seen.player;
        if !player.stands {
            return 1.0;
        }
        (player.velocity.length() / (WALK_SPEED * 0.3)).min(1.0)
    }

    /// What the legs do.
    fn low(&self, crouches: f32, is_back: bool) -> Pose {
        let (player, moves) = (self.seen.player, self.moves());
        let steps = player.steps();
        let ahead = |phase: f32| {
            let phase = phase.fract();
            snapped(if is_back { 1.0 - phase } else { phase })
        };
        let up = if crouches < 1.0 {
            let still = self.clip("upright", 0.0);
            // Two steps are a second of it.
            let runs = self.clip("jog", ahead(steps / 2.0));
            let sprints = player.hands.lowered();
            let runs = if sprints > 0.0 {
                blend(runs, self.clip("sprint", ahead(steps / 2.0)), sprints)
            } else {
                runs
            };
            blend(still, runs, moves)
        } else {
            Vec::new()
        };
        if crouches <= 0.0 {
            return up;
        }
        let still = self.clip("crouched", 0.0);
        let down = blend(still, self.clip("creep", ahead(steps)), moves);
        if crouches >= 1.0 {
            return down;
        }
        blend(up, down, crouches)
    }

    /// What the arms do with the gun.
    fn high(&self) -> Pose {
        let player = self.seen.player;
        let hands = &player.hands;
        let mends = player.treating.map(|one| (one.lowered(), one.done));
        let mended = |pose: Pose| match mends {
            Some((much, done)) => {
                let time = f32::from(done) * backup_sim::STEP;
                blend(pose, self.clip("mend", snapped(time.fract())), much)
            }
            None => pose,
        };
        if !self.seen.has_gun {
            return self.throws(mended(self.clip("stand", snapped(self.seen.time % 3.2))));
        }
        if let Some(held) = &self.seen.swings {
            let mut pose = self.clip("stand", snapped(self.seen.time % 3.2));
            pose[self.find("torso")].turn = swinging::back(held);
            return self.throws(mended(pose));
        }
        let own = match hands.doing() {
            Some(done) => {
                let (clip, [from, to]) = doing(done.stage);
                let part = f32::from(done.done) / f32::from(done.takes.max(1));
                self.part(clip, from + (to - from) * part)
            }
            None => self.clip("ready", 0.0),
        };
        let mut pose = own;
        let away = hands.lowered().max(1.0 - hands.raised());
        for (clip, much) in [
            ("aimed", hands.aimed()),
            ("lowered", away),
            ("raised", hands.crowded()),
        ] {
            if much > 0.0 {
                pose = blend(pose, self.clip(clip, 0.0), much);
            }
        }
        self.throws(mended(pose))
    }

    /// With the arm that throws a grenade, if they do that.
    fn throws(&self, mut pose: Pose) -> Pose {
        if let Some(throwing) = self.seen.player.grenades.throwing() {
            let turned = super::throws::turned(&throwing);
            for (name, turn) in ["arm_left", "forearm_left"].into_iter().zip(turned) {
                let own = self.find(name);
                let to = Placed { turn, ..pose[own] };
                pose[own] = blended(pose[own], to, throwing.lowered());
            }
        }
        pose
    }

    fn find(&self, name: &str) -> usize {
        let mut pieces = self.shape.pieces.iter();
        // Every body has a torso, and it is the first.
        pieces.position(|piece| piece.name == name).unwrap_or(0)
    }

    /// On their feet or a knee.
    fn on_feet(&self, crouches: f32) -> Pose {
        let Seen { player, pitch, .. } = self.seen;
        let moves = self.moves();
        let (heading, is_back) = if moves > 0.0 && player.velocity.length() > 0.2 {
            heading(player, self.seen.yaw)
        } else {
            (0.0, false)
        };
        let legs = Rotation::about(1, -heading * moves);
        let (low, high) = (self.low(crouches, is_back), self.high());
        let torso = self.find("torso");
        let hands = &player.hands;
        let heaving = player.injuries.heaving;
        let heaves = HEAVES * (1.0 - heaving.risen()) * heaving.much();
        // Nobody who sprints or looks after a wound points anywhere.
        let away = hands
            .lowered()
            .max(player.treating.map_or(0.0, |one| one.lowered()));
        let points = pitch * (1.0 - 0.8 * away);
        let Sway { up, right } = player.trembles();
        let thrown = hands.recoiling() * THROWS;
        let bends = (pitch * BENDS).clamp(-BENT, BENT) - heaves;
        let over = -LEANS * player.leaning.over() + limping(player, moves);
        let rolls = Rotation::about(2, over);

        let lean = low[torso].turn;
        let turned = high[torso].turn;
        let whole = lean
            .then(turned)
            .then(Rotation::about(0, bends))
            .then(rolls);
        let on = whole.back();
        let arms = Rotation::about(0, points + thrown + up * SHAKES)
            .then(Rotation::about(1, -right * SHAKES))
            .then(rolls);
        let looks =
            Rotation::about(0, pitch * (1.0 - away * 0.5)).then(Rotation::about(2, over / 2.0));
        let pieces = self.shape.pieces.iter().enumerate();
        let pose = pieces.map(|(i, piece)| {
            let is_on = piece.parent == Some(torso);
            let (low, high) = (low[i], high[i]);
            match piece.name.as_str() {
                "torso" => Placed {
                    turn: whole,
                    by: low.by,
                },
                "head" => Placed {
                    turn: high.turn.then(turned).then(looks).then(on),
                    by: high.by,
                },
                "arm_left" | "arm_right" => Placed {
                    turn: high.turn.then(turned).then(arms).then(on),
                    by: high.by,
                },
                // The belly is between the back and the legs.
                "hips" => Placed {
                    turn: Rotation::of_one(lean.as_one() * 0.6).then(legs).then(on),
                    by: Vec3::ZERO,
                },
                "leg_left" | "leg_right" => Placed {
                    turn: low.turn.then(lean).then(legs).then(on),
                    by: low.by,
                },
                "shin_left" | "shin_right" => low,
                _ if is_on => Placed::AT_REST,
                _ => high,
            }
        });
        pose.collect()
    }

    /// On the belly.
    fn lying(&self) -> Pose {
        let Seen { player, pitch, .. } = self.seen;
        let still = match player.hands.doing() {
            Some(done) if self.seen.has_gun && self.seen.swings.is_none() => {
                let part = f32::from(done.done) / f32::from(done.takes.max(1));
                self.part("prone_work", part)
            }
            _ => self.clip("prone", 0.0),
        };
        let moves = (player.velocity.length() / (WALK_SPEED * 0.1)).min(1.0);
        let crawls = self.clip("crawl", snapped(player.steps().fract()));
        let mut pose = blend(still, crawls, moves);
        let torso = pose[self.find("torso")].turn;
        let thrown = player.hands.recoiling() * THROWS * 0.5;
        // The floor is in the way of anything else.
        let up = Rotation::about(0, pitch.clamp(-12.0, 35.0) + thrown);
        let looks = Rotation::about(0, pitch.clamp(-20.0, 30.0));
        for (name, turn) in [("arm_left", up), ("arm_right", up), ("head", looks)] {
            let one = &mut pose[self.find(name)];
            one.turn = one.turn.then(torso).then(turn).then(torso.back());
        }
        pose
    }
}

/// How far somebody is down on their belly, from 0 to 1.
pub fn lies(player: &Player) -> f32 {
    let [_, lies] = down(player.body());
    lies * lies * (3.0 - 2.0 * lies)
}

/// How the pieces of somebody's body are moved, for whom it is turned to where they look.
pub fn of(shape: &Shape, seen: Seen) -> Pose {
    let poser = Poser { shape, seen };
    let [crouches, lies] = down(seen.player.body());
    if let Some(dead) = seen.dead
        && lies < 0.5
    {
        let long = shape.clip("die").map_or(1.0, |clip| clip.seconds());
        return poser.clip("die", snapped(dead.min(long)));
    }
    if lies >= 1.0 || seen.dead.is_some() {
        return poser.lying();
    }
    let mut pose = poser.on_feet(crouches);
    if seen.since_hurt < JOLTS && lies <= 0.0 {
        let much = JOLTED * (1.0 - seen.since_hurt / JOLTS);
        let hurt = poser.clip("hurt", 0.07);
        let torso = poser.find("torso");
        // The legs hold them.
        for (i, piece) in shape.pieces.iter().enumerate() {
            let name = piece.name.as_str();
            if name == "head" || name.starts_with("arm") || name.starts_with("forearm") {
                pose[i] = blended(pose[i], hurt[i], much);
            }
        }
        let back = Rotation::about(0, 7.0 * much);
        pose[torso].turn = pose[torso].turn.then(back);
    }
    if lies > 0.0 {
        pose = blend(pose, poser.lying(), lies * lies * (3.0 - 2.0 * lies));
    }
    pose
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::test_room;
    use backup_sim::player::Posture;
    use backup_sim::protocol::Command;
    use backup_sim::raid::Raid;
    use backup_sim::utils::angle::Turn;

    use super::*;
    use crate::content::kit::{Gun, Kit};
    use crate::content::outfit::Outfit;

    /// The edge of a voxel of a body, in metres.
    const VOXEL: f32 = 0.03;

    /// Somebody who has done this for so many steps, looking along the room.
    fn after(command: Command, steps: u32) -> Player {
        let kit = Kit {
            weapons: [Some(Gun::new("weapons/smg9")), None],
            ..Kit::default()
        };
        let mut raid = Raid::new(test_room(1), 1, &kit.rules().unwrap());
        let yaw = Turn::from_degrees(90.0);
        for _ in 0..steps {
            raid.step(&Command { yaw, ..command });
        }
        raid.state().players[0]
    }

    fn seen(player: &Player, pitch: f32) -> Seen<'_> {
        Seen {
            player,
            yaw: 90.0,
            pitch,
            has_gun: true,
            swings: None,
            dead: None,
            since_hurt: f32::MAX,
            time: 0.0,
        }
    }

    fn shape() -> Shape {
        let gun = Some(Gun::new("weapons/smg9"));
        let outfit = Outfit {
            gun,
            ..Outfit::default()
        };
        outfit.shape().unwrap()
    }

    /// The middle of a piece, in metres from between the feet: to the right, up and back.
    fn middle(shape: &Shape, pose: &[Placed], name: &str) -> Vec3 {
        let number = shape.pieces.iter().position(|piece| piece.name == name);
        let piece = &shape.pieces[number.unwrap()];
        let size = piece.model.size();
        let [x, y, z] = std::array::from_fn(|i| piece.at[i] as f32 + size[i] as f32 / 2.0);
        let at = shape.placed(pose)[number.unwrap()].put(Vec3::new(x, y, z));
        let [x, y, z] = shape.point("feet").unwrap();
        (at - Vec3::new(x, y, z)) * VOXEL
    }

    #[test]
    fn the_model_has_every_clip() {
        check(&shape()).unwrap();
        for stage in [Stage::MagazineOut, Stage::Pump, Stage::Check, Stage::Strike] {
            assert!(CLIPS.contains(&doing(stage).0));
        }
    }

    /// Whoever aims at a head has to find it where it is seen.
    #[test]
    fn the_head_is_where_the_rules_have_the_eyes() {
        let shape = shape();
        let of = |posture, lean| Command {
            posture,
            lean,
            ..Command::default()
        };
        for (command, most) in [
            (of(Posture::Standing, 0), 0.15),
            (of(Posture::Crouching, 0), 0.2),
            (of(Posture::Prone, 0), 0.25),
            (of(Posture::Standing, 1), 0.2),
        ] {
            let player = after(command, 200);
            let head = middle(&shape, &of_seen(&shape, &player), "head");
            let eye = player.eye() - player.position;
            // They look along x, so what is to their right is along z.
            let away = Vec3::new(head.x - eye.z, head.y - eye.y, 0.0);
            assert!(
                away.length() < most,
                "{command:?}: {head:?} and not {eye:?}"
            );
        }
    }

    fn of_seen(shape: &Shape, player: &Player) -> Pose {
        of(shape, seen(player, 0.0))
    }

    #[test]
    fn legs_go_where_they_do_and_the_gun_points_where_they_look() {
        let shape = shape();
        let walk = |forward, right| Command {
            forward,
            right,
            ..Command::default()
        };
        let still = after(Command::default(), 60);
        assert!(!heading(&after(walk(1, 0), 60), 90.0).1);
        let (turned, is_back) = heading(&after(walk(-1, 0), 12), 90.0);
        assert!(is_back && turned.abs() < 1.0);
        let (turned, is_back) = heading(&after(walk(1, 1), 12), 90.0);
        assert!(!is_back && (turned - 45.0).abs() < 2.0, "{turned}");
        // Up is where the hand goes that is furthest ahead.
        let high = |pitch| {
            let pose = of(&shape, seen(&still, pitch));
            middle(&shape, &pose, "hand_left").y
        };
        assert!(high(40.0) > high(0.0) + 0.15 && high(-40.0) < high(0.0) - 0.15);
    }

    #[test]
    fn half_the_way_is_in_between() {
        let to = Placed {
            turn: Rotation::about(0, 60.0).then(Rotation::about(1, 20.0)),
            by: Vec3::new(2.0, 0.0, 0.0),
        };
        let from = Placed {
            turn: Rotation::about(2, 30.0),
            by: Vec3::ZERO,
        };
        let at = |much| blended(from, to, much);
        let near = |a: Rotation, b: Rotation| a.back().then(b).as_one().length();
        assert_eq!((at(0.0), at(1.0)), (from, to));
        assert!(near(at(0.999).turn, to.turn) < 0.2);
        let halves = [near(at(0.5).turn, from.turn), near(at(0.5).turn, to.turn)];
        assert!((halves[0] - halves[1]).abs() < 0.1, "{halves:?}");
        assert_eq!(at(0.5).by.x, 1.0);
    }
}
