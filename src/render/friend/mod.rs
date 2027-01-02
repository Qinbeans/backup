//! Another player, as the rules say they are: with their own looks and what they have on.

mod pose;
mod throws;

use std::cell::Cell;

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::explosives::Explosive;
use backup_sim::party::Member;
use backup_sim::player::{Player, Stage};
use backup_sim::protocol::Event;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::body::swinging::{self, Grasped};
use super::body::{Body, Dress, Front};
use super::creature::{FIRE, FLASHES, GLOW};
use super::hands::CANTED_BY;
use super::hands::carry::eased;
use super::hands::dial::Dial;
use super::hands::flash::Flash;
use super::hands::silencer::Silencer;
use super::hands::smoke::{Heat, QUIET_MORE};
use super::level::{Lights, to_color};
use super::shaders::WorldShader;
use super::vision::{Sees, warmth};
use super::voxel::{self, MeshArrays};
use crate::content::appearance::Appearance;
use crate::content::models::{Placed, Shape};
use crate::content::outfit::{Outfit, glows};
use crate::content::pack::Shines;
use crate::logging::events;
use crate::utils::rotation::Rotation;
use pose::Seen;

/// Where a gun is held of whom nothing is drawn, ahead of the eyes and below them, in metres.
const HELD: [f32; 2] = [0.5, 0.2];

/// How many seconds a hand takes to the gun and away from it.
const LETS_GO: f32 = 0.15;
/// The parts of setting a scope in which the other hand is at its lever: from when, and until when.
const AT_LEVER: [f32; 2] = [0.4, 0.82];

/// Something that shines on somebody's gun, and where that is and points.
#[derive(Clone, Copy, Debug)]
pub struct Shining {
    /// Whose it is, by their number.
    pub who: u8,
    pub shines: Shines,
    pub at: Vec3,
    /// One long.
    pub ahead: Vec3,
}

/// Their body with one of their two guns. It takes a while to make one, so both are there.
struct Armed {
    body: Body,
    front: Option<Front>,
    /// Lies over the one on their gun while that glows.
    silencer: Option<Silencer>,
    /// What is seen of it now, or was last.
    outfit: Outfit,
    /// Which of two names its meshes have. Those that come next have the other one, as these are
    /// still there then.
    second: bool,
}

/// Where the front of their gun is when it is shown, in metres.
#[derive(Clone, Copy, Debug)]
struct Pointed {
    grip: Placed,
    muzzle: Vec3,
}

pub struct Friend {
    who: u8,
    armed: [Armed; 2],
    flash: Flash,
    /// How many shots they have fired, so that no two look the same, and the step of the last one.
    shots: (u32, Option<u64>),
    /// Each gun keeps its own.
    heat: [Heat; 2],
    /// The steps at which they were hit last, and died.
    hurt: Option<u64>,
    died: Option<u64>,
    pointed: Cell<Option<Pointed>>,
    /// Where their left hand is.
    hand: Cell<Option<Placed>>,
    /// How much the left hand is on the gun, from 0 to 1, and when that was, in seconds.
    holds: Cell<(f32, f32)>,
    /// The ring of the scope on each gun, and when that was seen.
    rings: Cell<[(Dial, f32); 2]>,
}

/// Where somebody is between two steps.
#[derive(Clone, Copy)]
pub struct Moment<'a> {
    pub before: &'a Member,
    pub now: &'a Member,
    pub step: u64,
    /// How far it is from one step to the next.
    pub part: f32,
}

impl<'a> Moment<'a> {
    /// As they are at the end of a step.
    pub fn still(now: &'a Member) -> Self {
        Self {
            before: now,
            now,
            step: 0,
            part: 1.0,
        }
    }

    /// Which way they look, in degrees to the right and up.
    fn looks(&self) -> [f32; 2] {
        let [a, b] = [self.before.wants, self.now.wants];
        let between = |a: u16, b: u16| {
            let turned = b.wrapping_sub(a) as i16;
            (f32::from(a) + f32::from(turned) * self.part) * 360.0 / 65536.0
        };
        let up = between(a.pitch.0, b.pitch.0);
        let up = (up + 180.0).rem_euclid(360.0) - 180.0;
        [between(a.yaw.0, b.yaw.0), up]
    }

    /// The direction of that, one long.
    pub fn ahead(&self) -> Vec3 {
        let [yaw, pitch] = self.looks();
        facing(yaw, pitch).turn(Vec3::new(0.0, 0.0, -1.0))
    }

    pub fn eye(&self) -> Vec3 {
        let [before, now] = [self.before, self.now].map(|one| one.player.eye());
        before.lerp(now, self.part)
    }
}

fn facing(yaw: f32, pitch: f32) -> Rotation {
    Rotation::about(0, pitch).then(Rotation::about(1, -yaw))
}

fn add(
    name: String,
    arrays: &MeshArrays,
    camera: &Camera3D,
    shader: &WorldShader,
    manager: &Manager,
) -> Result<Mesh3D> {
    // In the raid before, somebody else may have had this name, or other clothes.
    let mesh = voxel::node(&name, arrays.upload()?, manager)?;
    mesh.set_shader(&shader.shader);
    mesh.set_active(false);
    camera.add(&mesh);
    Ok(mesh)
}

impl Friend {
    /// `who` is their number among the players.
    pub fn new(
        who: u8,
        appearance: &Appearance,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let of = |place| Self::armed(who, (place, false), appearance, (camera, shader, manager));
        Ok(Self {
            who,
            armed: [of(0)?, of(1)?],
            flash: Flash::new(&format!("friend {who}"), FIRE, camera, shader, manager)?,
            shots: (0, None),
            heat: Default::default(),
            hurt: None,
            died: None,
            pointed: Cell::new(None),
            hand: Cell::new(None),
            holds: Cell::new((1.0, 0.0)),
            rings: Cell::default(),
        })
    }

    /// What they carry comes from their game. If it cannot be put together here, their hands are empty.
    fn armed(
        who: u8,
        (place, second): (usize, bool),
        appearance: &Appearance,
        (camera, shader, manager): (&Camera3D, &WorldShader, &Manager),
    ) -> Result<Armed> {
        let which = if second { "again " } else { "" };
        let name = format!("friend {who} {which}with {place}");
        let add = |name: String, arrays: &MeshArrays| add(name, arrays, camera, shader, manager);
        let outfit = appearance.outfit(place);
        let front = outfit.gun.as_ref().map(Front::of).transpose();
        let front = front.unwrap_or_else(|error| {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, who, error);
            None
        });
        let shown = Outfit {
            gun: outfit.gun.clone().filter(|_| front.is_some()),
            ..outfit.clone()
        };
        let silencer = shown.gun.as_ref().map(|gun| {
            let around = (camera, shader, manager);
            Silencer::new(&name, gun, &Shape::of_gun(gun)?, around)
        });
        let silencer = silencer.transpose().unwrap_or_else(|error| {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, who, error);
            None
        });
        let body = Body::new(Dress::of(&shown, &name, 1.0)?, None, &add)?;
        pose::check(&body.shape)?;
        Ok(Armed {
            body,
            front,
            silencer: silencer.flatten(),
            outfit,
            second,
        })
    }

    /// They have something else on or in their hands from now on.
    pub fn wear(
        &mut self,
        appearance: &Appearance,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<()> {
        for (place, armed) in self.armed.iter_mut().enumerate() {
            if armed.outfit == appearance.outfit(place) {
                continue;
            }
            for mesh in armed.body.meshes() {
                camera.remove(mesh);
            }
            for mesh in armed.silencer.iter().flat_map(Silencer::nodes) {
                camera.remove(mesh);
            }
            let next = (place, !armed.second);
            *armed = Self::armed(self.who, next, appearance, (camera, shader, manager))?;
        }
        Ok(())
    }

    /// Take in what they did, or what happened to them, at a step.
    pub fn follow(&mut self, event: &Event, step: u64) {
        match event {
            Event::Fired { weapon, .. } => {
                self.shots = (self.shots.0.wrapping_add(1), Some(step));
                let armed = self.armed.get(usize::from(*weapon));
                let front = armed.and_then(|armed| armed.front.as_ref());
                let shells = front.is_some_and(|front| front.shells);
                if let Some(heat) = self.heat.get_mut(usize::from(*weapon)) {
                    heat.fire(1, shells);
                }
            }
            Event::Hurt { wound, .. } | Event::Hobbled { wound } | Event::Fell { wound } => {
                self.hurt = Some(step);
                if wound.killed {
                    self.died = Some(step);
                }
            }
            _ => {}
        }
    }

    /// Draw nothing of them, until they are shown again.
    pub fn leave(&self) {
        self.pointed.set(None);
        self.hand.set(None);
        self.flash.hide();
        for armed in &self.armed {
            armed.body.hide();
            armed.silencer.iter().for_each(Silencer::hide);
        }
    }

    /// `time` is in seconds.
    pub fn show(&self, moment: &Moment, time: f32, eye: Vec3, (lights, sees): (&Lights, Sees)) {
        let Moment {
            before, now, step, ..
        } = *moment;
        let player = &now.player;
        let feet = before.player.feet().lerp(player.feet(), moment.part);
        let since = |at: u64| (step.saturating_sub(at) as f32 + moment.part) * STEP;
        let out = usize::from(player.hands.out()).min(1);
        let armed = &self.armed[out];
        self.armed[1 - out].body.hide();
        let put_away = self.armed[1 - out].silencer.iter();
        put_away.for_each(Silencer::hide);
        let [yaw, pitch] = moment.looks();
        let has_gun = armed.front.is_some();
        let is_swung = has_gun && player.hands.is_swung();
        let swings = is_swung.then(|| swinging::held(player, pose::lies(player)));
        let seen = Seen {
            player,
            yaw,
            pitch,
            has_gun,
            swings,
            // Whoever joins later has not seen it.
            dead: (player.health.is_dead()).then(|| self.died.map_or(f32::MAX, since)),
            since_hurt: self.hurt.map_or(f32::MAX, since),
            time,
        };
        let dead = seen.dead;
        let mut moved = pose::of(&armed.body.shape, seen);
        // They look through the sight at its side.
        let rolled = CANTED_BY * player.hands.aimed() * player.hands.canted();
        let mut grasped = Grasped::ALONE;
        if let Some(held) = &swings {
            if dead.is_none() {
                let much = self.holds_on(player, false, false, time);
                grasped = armed.body.swing(&mut moved, held, much);
            }
        } else if let Some(front) = &armed.front {
            let much = self.holds_on(player, front.has_lever(), dead.is_some(), time);
            let body = &armed.body;
            let held = reaching(front, player, self.ring(out, front, player, time));
            body.take_with_both(&mut moved, held, rolled, much);
        }
        armed
            .outfit
            .turn_goggles(&armed.body.shape, &mut moved, player.goggles);
        let turned = Rotation::about(1, -yaw);
        let stance = armed.body.stance(&moved, feet, turned);
        let stance = stance.with_gun_rolled(rolled).with_haft(grasped);
        let stance = stance.with_magnifier_aside(player.hands.aside());
        let zoomed =
            (armed.front.as_ref()).map_or(0.0, |front| self.ring(out, front, player, time));
        let stance = stance.with_sights([zoomed, player.hands.canted()]);
        let lit = |at: Vec3, piece: &str| {
            let light = lights.at(at, (eye - at).normalized());
            let light = light.map(|much| if glows(piece) { much.max(GLOW) } else { much });
            let [r, g, b] = light.map(to_color);
            match sees.needs_warmth() {
                true => warmth(piece, dead, Color::rgb(r, g, b)),
                false => Color::rgb(r, g, b),
            }
        };
        armed.body.show(&stance, &lit, &|_| true);
        let shape = &armed.body.shape;
        let hand = shape.point("support").zip(shape.piece_with("support"));
        self.hand.set(hand.map(|([x, y, z], piece)| {
            let at = Vec3::new(x, y, z);
            armed.body.put(&stance, piece, at)
        }));
        let grip = armed.body.gun(&stance);
        let front = armed.front.as_ref().zip(grip);
        let pointed = front.map(|(front, grip)| Pointed {
            grip,
            muzzle: grip.by + grip.turn.turn(front.muzzle),
        });
        self.pointed.set(pointed);
        let Some((front, pointed)) = armed.front.as_ref().zip(pointed) else {
            armed.silencer.iter().for_each(Silencer::hide);
            return self.flash.hide();
        };
        if let Some(silencer) = &armed.silencer {
            let light = lit(pointed.muzzle, "silencer");
            silencer.show_over(pointed.grip, self.heat[out].glows(), light);
        }
        let (number, last) = self.shots;
        let is_new = |at: u64| step.saturating_sub(at) < u64::from(FLASHES);
        let fires = front.flashes && last.is_some_and(is_new);
        self.flash
            .show(fires.then_some(number), pointed.muzzle, pointed.grip.turn);
    }

    /// How far the ring of the scope on their gun is turned now.
    fn ring(&self, out: usize, front: &Front, player: &Player, time: f32) -> f32 {
        let mut rings = self.rings.get();
        let (ring, then) = &mut rings[out];
        let delta = (time - *then).max(0.0);
        let zoomed = ring.follow(front.zoomed(player.hands.setting()), delta);
        *then = time;
        self.rings.set(rings);
        zoomed
    }

    /// How much their left hand is on the gun now. It goes there and away in a moment.
    fn holds_on(&self, player: &Player, has_lever: bool, is_dead: bool, time: f32) -> f32 {
        let is_busy = player.hands.doing().is_some_and(|doing| match doing.stage {
            Stage::Pump | Stage::Strike | Stage::Cant => false,
            // It stays on the gun, to turn the ring.
            Stage::Adjust => !has_lever,
            _ => true,
        });
        let wanted = if is_busy || is_dead { 0.0 } else { 1.0 };
        let (before, then) = self.holds.get();
        let most = (time - then).max(0.0) / LETS_GO;
        let much = before + (wanted - before).clamp(-most, most);
        self.holds.set((much, time));
        let mends = player.treating.map_or(0.0, |one| one.lowered());
        let throws = player.grenades.throwing().map_or(0.0, |one| one.lowered());
        let much = much * (1.0 - mends) * (1.0 - throws);
        much * much * (3.0 - 2.0 * much)
    }

    /// The grenade in their hand, and where that is, if they are shown and about to throw one.
    pub fn about_to_throw(&self, now: &Member) -> Option<(Explosive, Placed)> {
        let throwing = now.player.grenades.throwing()?;
        let at = self.hand.get().filter(|_| throwing.is_held())?;
        Some((Explosive::Grenade(throwing.kind), at))
    }

    /// Where their gun smokes and how much, if it was fired too quickly and is shown. A silencer makes
    /// that more than one. `out` is the gun in their hands. To be asked once for each picture, `delta`
    /// seconds after the last.
    pub fn smokes(&mut self, out: usize, delta: f32) -> Option<(Vec3, f32)> {
        self.heat.iter_mut().for_each(|heat| heat.cool(delta));
        let out = out.min(1);
        let is_quiet = self.armed[out].silencer.is_some();
        let much = self.heat[out].smokes(is_quiet)?;
        let more = if is_quiet { QUIET_MORE } else { 1.0 };
        Some((self.pointed.get()?.muzzle, much * more))
    }

    /// Where their shots come out, also while nothing is drawn of them.
    pub fn muzzle(&self, now: &Member) -> Vec3 {
        let pointed = self.pointed.get().map(|pointed| pointed.muzzle);
        pointed.unwrap_or_else(|| below(&Moment::still(now)))
    }

    /// Each torch and laser on their gun, if those are on.
    pub fn shining(&self, moment: &Moment) -> impl Iterator<Item = Shining> {
        let player = &moment.now.player;
        let armed = &self.armed[usize::from(player.hands.out()).min(1)];
        let is_on = player.hands.is_lit() && moment.now.is_there();
        let front = armed.front.as_ref().filter(|_| is_on);
        let pointed = self.pointed.get();
        let (who, away) = (self.who, below(moment));
        // Along the gun and not where they look: whoever runs has it lowered, and it swings.
        let along = |one: Pointed| one.grip.turn.turn(Vec3::new(0.0, 0.0, -1.0));
        let ahead = pointed.map_or_else(|| moment.ahead(), along);
        let shines = front.into_iter().flat_map(|front| &front.shines);
        shines.map(move |(shines, at)| Shining {
            who,
            shines: *shines,
            at: pointed.map_or(away, |one| one.grip.by + one.grip.turn.turn(*at)),
            ahead,
        })
    }
}

/// Where their left hand is on its way, in metres from the grip: at the handguard, or at the lever of
/// their scope while they zoom.
fn reaching(front: &Front, player: &Player, zoomed: f32) -> Vec3 {
    let doing = player.hands.doing();
    let zooms = doing.filter(|doing| doing.stage == Stage::Adjust);
    let lever = zooms.and_then(|doing| {
        let part = f32::from(doing.done) / f32::from(doing.takes);
        let [there, leaves] = AT_LEVER;
        let near = eased(part / there) * (1.0 - eased((part - leaves) / (1.0 - leaves)));
        Some(front.support.lerp(front.at_lever(zoomed)?, near))
    });
    lever.unwrap_or(front.support)
}

/// About where they have their gun.
fn below(moment: &Moment) -> Vec3 {
    let [ahead, below] = HELD;
    moment.eye() + moment.ahead() * ahead - Vec3::new(0.0, below, 0.0)
}
