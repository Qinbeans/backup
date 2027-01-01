//! What the player holds, drawn by a camera of its own on top of the world, so that a
//! gun never sticks into a wall. Where each gun is held is in its `weapon.json`.

pub mod arms;
mod blend;
pub(super) mod carry;
mod casings;
mod clear;
pub mod dial;
mod dot;
pub mod flash;
pub mod front;
mod goggled;
mod gun;
mod motion;
mod plan;
pub mod scope;
#[cfg(test)]
mod sights;
pub mod silencer;
pub mod smoke;
#[cfg(test)]
mod smooth;
mod swinging;
mod throwing;

use anyhow::Result;
use backup_sim::explosives::Throwing;
use backup_sim::injuries::Sway;
use backup_sim::player::Stage;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Vector3};

use super::level::to_color;
use super::shaders::{Look, Reticle, WorldShader};
use crate::content::kit;
use crate::content::looks::Looks;
use crate::content::pack::{Dot, Shines};
use crate::render::vision::Vision;
pub use carry::swung;
#[cfg(test)]
pub use plan::tests as plan_tests;
pub use plan::{CANTED_BY, LooksAt, Room, VOXEL, room};

use arms::Arms;
use carry::Moment;
use dot::Eye;
pub use dot::Through;
use gun::Gun;
pub use motion::Motion;
use swinging::Swung;

/// At the hip and at the eye.
const FIELD_OF_VIEW: [f32; 2] = [50.0, 38.0];
/// Seconds for most of turning a zoom.
const TURNED_IN: f32 = 0.06;
/// Metres walked to one full swing, two steps long.
const SWING: f32 = 3.0;
/// How much of the swing is left while aiming.
const SWING_AIMED: f32 = 0.08;
/// How far a chest that heaves lifts a gun, in metres, and its muzzle, in degrees. At the eye it
/// takes the whole view along instead, and the sights stay where they are.
const HEAVES: f32 = 0.014;
const HEAVES_UP: f32 = 1.4;
/// How much brighter a gun is that is looked over, as its sides are darker than its top, and
/// the seconds in which most of that light comes and goes.
const LIT: f32 = 0.8;
const LIT_IN: f32 = 0.12;
/// A torch or a laser, and where it is and points. Seen from the eye.
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub shines: Shines,
    pub at: Vec3,
    /// One long.
    pub ahead: Vec3,
}

/// What there is to show at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Holding {
    /// Which of the two weapons is out.
    pub out: usize,
    /// How far it has been taken out, and how far it is up to the eye, from 0 to 1.
    pub raised: f32,
    pub aimed: f32,
    /// How far it is rolled over to its second sight, from 0 to 1.
    pub canted: f32,
    /// How far its magnifier is swung aside, from 0 to 1.
    pub aside: f32,
    /// How the first sight is set, and how it is looked through.
    pub setting: u8,
    pub through: Through,
    /// The field of view of the world, in degrees.
    pub field: f32,
    /// How far it is lowered to sprint, from 0 to 1.
    pub lowered: f32,
    /// How far its muzzle is up for want of room, from 0 to 1.
    pub crowded: f32,
    /// It is on its way up to the eye.
    pub aiming: bool,
    /// How far goggles are down before the eyes, from 0 to 1.
    pub goggled: f32,
    /// Metres walked in all, and how much the steps swing the gun, from 0 to 1.
    pub walked: f32,
    pub swing: f32,
    /// How far a chest that heaves is up, from 0 to 1.
    pub heaved: f32,
    /// Where arms that shake point it beside the middle of the view.
    pub trembles: Sway,
    /// How much of a shot's jump is left, from 1 to 0, and how many degrees above the middle
    /// of the view the gun still points.
    pub thrown: f32,
    pub above: f32,
    /// They are at the trigger of what is under it.
    pub under: bool,
    /// What hands do with it, and how much of that is done, from 0 to 1.
    pub doing: Option<(Stage, f32)>,
    /// The grenade in the hands, if there is one.
    pub throwing: Option<Throwing>,
    /// How much is left of something snapping into place, from 1 to 0.
    pub nudged: f32,
    pub motion: Motion,
    /// The number of the shot that still flashes.
    pub flash: Option<u32>,
    /// The number of the shot whose casing flies out now.
    pub ejects: Option<u32>,
    /// How many shots were fired in all.
    pub shots: u32,
    /// Where the eye looks, to the right and up, in degrees.
    pub looks: [f32; 2],
}

pub struct Hands {
    camera: Camera3D,
    /// Of their own, because sights must not wobble.
    shader: WorldShader,
    arms: Arms,
    thrower: throwing::Thrower,
    guns: [Option<Gun>; 2],
    /// What is there instead of a gun and only swung.
    swung: [Option<Swung>; 2],
    /// How much of the light for looking a gun over is on it, from 0 to 1.
    lit: f32,
    /// Of a scope, as it is shown.
    zoom: f32,
    /// How many shots there were, and where the eye looked, when they were shown last.
    last: Option<(u32, [f32; 2])>,
}

impl Hands {
    /// Which arms can be seen to be broken from now on, the left and the right one.
    pub fn hurt(&mut self, arms: [bool; 2]) {
        self.arms.hurt = arms;
    }

    /// The left hand turns goggles up or down from now on: how much it is there instead of at the gun, from 0 to
    /// 1, and how far above the middle of the view they are, in halves of its height.
    pub fn lift(&mut self, there: f32, raised: f32) {
        self.arms.lifts = (there, raised);
    }

    /// All of the guns is made here, so that changing weapons is not held up later.
    /// `gloves` is the folder of what is on the hands, and `looks` decide about the rest of the
    /// arms.
    pub fn new(
        guns: &[Option<kit::Gun>; 2],
        gloves: Option<&str>,
        looks: Looks,
        manager: &Manager,
    ) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new("hands", Vector3::default(), ahead);
        camera.set_clear_depth(true);
        camera.set_fine(true);
        let shader = WorldShader::new()?;
        let arms = Arms::new(gloves, looks, &camera, &shader, manager)?;
        let mut hands = Self {
            guns: [None, None],
            swung: [None, None],
            arms,
            thrower: throwing::Thrower::new(&camera, &shader, manager)?,
            camera,
            shader,
            lit: 0.0,
            zoom: 1.0,
            last: None,
        };
        for (place, gun) in guns.iter().enumerate() {
            hands.carry(place, gun.as_ref(), manager)?;
        }
        Ok(hands)
    }

    /// Have this gun in one of the two places from now on, or none.
    pub fn carry(&mut self, place: usize, gun: Option<&kit::Gun>, manager: &Manager) -> Result<()> {
        // Before the new one comes, as they have the same names.
        if let Some(gun) = self.guns[place].take() {
            gun.leave(&self.camera);
        }
        if let Some(swung) = self.swung[place].take() {
            swung.leave(&self.camera);
        }
        let Some(gun) = gun else {
            return Ok(());
        };
        let (camera, shader) = (&self.camera, &self.shader);
        if gun.is_swung()? {
            self.swung[place] = Some(Swung::new(place, gun, camera, shader, manager)?);
        } else {
            self.guns[place] = Some(Gun::new(place, gun, camera, shader, manager)?);
        }
        Ok(())
    }

    /// Have this on the hands from now on, or nothing.
    pub fn wear(&mut self, gloves: Option<&str>, manager: &Manager) -> Result<()> {
        self.arms.wear(gloves, &self.camera, &self.shader, manager)
    }

    /// To be added to the scene after the world's camera.
    pub fn camera(&self) -> &Camera3D {
        &self.camera
    }

    /// How far the player looks through the sight of the gun that is out, `delta` seconds after
    /// the last time. The zoom of a scope is turned, and does not jump.
    pub fn look_through(
        &mut self,
        out: usize,
        setting: u8,
        [aimed, canted, aside]: [f32; 3],
        delta: f32,
    ) -> Through {
        // The eye leaves the first one before the gun is rolled over.
        let aimed = aimed * (1.0 - canted);
        let gun = self.guns.get(out).and_then(Option::as_ref);
        let wanted = gun.map_or_else(Through::default, |gun| gun.through(setting, aimed, aside));
        if wanted.scoped <= 0.0 {
            self.zoom = wanted.zoom;
        }
        self.zoom += (wanted.zoom - self.zoom) * (1.0 - (-delta / TURNED_IN).exp());
        Through {
            zoom: self.zoom,
            ..wanted
        }
    }

    /// What there is to say when the sight of a gun was set in this way.
    pub fn says(&self, out: usize, setting: u8) -> String {
        let gun = self.guns.get(out).and_then(Option::as_ref);
        gun.map_or_else(String::new, |gun| gun.says(setting))
    }

    /// Whether the sight of a gun is a scope, which the eye has to be close to.
    pub fn has_scope(&self, out: usize) -> bool {
        self.dot(out).is_some_and(Dot::is_scope)
    }

    /// What can be set about the sight of a gun, if there is anything.
    pub fn switches(&self, out: usize) -> Option<&'static str> {
        self.dot(out)?.switches()
    }

    /// Whether goggles can stay down while one looks through this sight of it.
    pub fn has_room(&self, out: usize, looks: LooksAt) -> bool {
        let gun = self.guns.get(out).and_then(Option::as_ref);
        gun.is_none_or(|gun| gun.has_room(looks))
    }

    /// Which way through its settings it gets closer or brighter: 1 on, or -1 back.
    pub fn up(&self, out: usize) -> i8 {
        self.dot(out).map_or(1, Dot::up)
    }

    fn dot(&self, out: usize) -> Option<&Dot> {
        self.guns.get(out)?.as_ref()?.dot()
    }

    /// What was seen last in the sight of the gun that is out.
    pub fn reticle(&self) -> Option<&Reticle> {
        self.guns.iter().flatten().find_map(Gun::reticle)
    }

    /// The glass that enlarges, on the gun that is out.
    pub fn lens(&self) -> Option<scope::Lens> {
        self.guns.iter().flatten().find_map(Gun::looked_through)
    }

    /// Draw them as they are seen through this. `time` is in seconds.
    pub fn see(&mut self, vision: &Vision, time: f32) {
        self.arms.are_warm = vision.sees.needs_warmth();
        self.shader.see(vision, time);
    }

    /// Show a moment that comes `delta` seconds after the last one. `light` is the light
    /// around the eye. Returns what could shine on the gun that is out.
    pub fn show(
        &mut self,
        holding: Holding,
        delta: f32,
        light: [f32; 3],
        look: &Look,
        manager: &Manager,
    ) -> Vec<Beam> {
        let aimed = holding.aimed;
        self.shader.apply(
            &Look {
                wobble: look.wobble * (1.0 - aimed),
                ..*look
            },
            manager,
        );
        let [hip, eye] = FIELD_OF_VIEW;
        let field = hip + (eye - hip) * aimed;
        self.camera.set_fovy(field);
        let eye = Eye {
            aimed,
            canted: holding.canted,
            magnified: 0.0,
            setting: holding.setting,
            through: holding.through,
            field: holding.field,
            near: 1.0 / (field.to_radians() / 2.0).tan(),
        };
        let looked_over = matches!(holding.doing, Some((Stage::LookOver, _)));
        let lit = if looked_over { 1.0 } else { 0.0 };
        self.lit += (lit - self.lit) * (1.0 - (-delta / LIT_IN).exp());
        let light = light.map(|channel| channel * (1.0 + LIT * self.lit));
        let (moment, tint) = (moment(&holding), tint(light));
        if holding.doing.is_some() {
            // It has something else to do.
            self.arms.lifts.0 = 0.0;
        }
        let mut beams = Vec::new();
        if self.guns.get(holding.out).is_none_or(Option::is_none) {
            self.arms.hide();
        }
        let (shots, looked) = self.last.unwrap_or((holding.shots, holding.looks));
        self.last = Some((holding.shots, holding.looks));
        let right = (holding.looks[0] - looked[0] + 180.0).rem_euclid(360.0) - 180.0;
        let turned = smoke::left_behind(right, holding.looks[1] - looked[1]);
        let fired = holding.shots.saturating_sub(shots);
        for (i, gun) in self.guns.iter_mut().enumerate() {
            match gun {
                Some(gun) if i == holding.out => {
                    gun.heat(fired);
                    let shown = (holding.flash, holding.ejects);
                    beams = gun.show(&moment, delta, shown, (tint, &eye), &mut self.arms);
                    gun.smoke(turned, aimed, delta, tint);
                }
                Some(gun) => {
                    gun.hide();
                    gun.cool(delta);
                }
                None => {}
            }
        }
        for (i, swung) in self.swung.iter().enumerate() {
            match swung {
                Some(swung) if i == holding.out => swung.show(&moment, tint, &mut self.arms),
                Some(swung) => swung.hide(),
                None => {}
            }
        }
        self.thrower
            .show(holding.throwing.as_ref(), delta, tint, &mut self.arms);
        beams
    }
}

fn moment(holding: &Holding) -> Moment {
    let aimed = holding.aimed;
    let (side, _) = (holding.walked / SWING * std::f32::consts::TAU).sin_cos();
    let swing = holding.swing * (1.0 + (SWING_AIMED - 1.0) * aimed);
    // Arms swing further in a sprint.
    let swing = swing * (1.0 + holding.lowered * 1.6);
    let swing = Vec3::new(side * 0.006, -(side * side) * 0.005, 0.0) * swing;
    let heaved = holding.heaved * (1.0 - aimed);
    let Sway { up, right } = holding.trembles;
    Moment {
        aimed,
        canted: holding.canted,
        aside: holding.aside,
        setting: holding.setting,
        aiming: holding.aiming,
        goggled: holding.goggled,
        moved: swing + Vec3::new(0.0, HEAVES * heaved, 0.0),
        off: [up + HEAVES_UP * heaved, right],
        raised: holding.raised,
        lowered: holding.lowered,
        crowded: holding.crowded,
        thrown: holding.thrown,
        above: holding.above,
        nudged: holding.nudged,
        under: holding.under,
        doing: holding.doing,
        motion: holding.motion,
    }
}

/// Dark metal under coloured lamps would take on all of their colour. The shader's colours
/// are half as bright as they are drawn.
fn tint(light: [f32; 3]) -> Color {
    let grey = light.iter().sum::<f32>() / 3.0;
    let [r, g, b] = light.map(|channel| to_color((channel * 0.45 + grey * 0.55) * 0.95));
    Color::rgb(r, g, b)
}
