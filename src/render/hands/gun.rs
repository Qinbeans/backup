use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::Beam;
use super::arms::Arms;
use super::carry::{Carried, Carry, Moment, in_hand};
use super::casings::Casings;
use super::dot::{Dot, Eye, Through, scoped};
use super::flash::{self, Flash};
use super::motion::Belongs;
use super::plan::{LAUNCHES, LooksAt, Plan, Planned, VOXEL, is_seen};
use super::scope::{self, Lens};
use super::silencer::Silencer;
use super::smoke::Smoke;
use crate::content::pack::CANTED;
use crate::content::{kit, pack};
use crate::render::shaders::{Reticle, WorldShader};
use crate::render::view::vector;
use crate::utils::rotation::Rotation;

struct Part {
    mesh: Mesh3D,
    /// The piece of the gun that it is.
    piece: usize,
    belongs: Belongs,
    sizes: Option<Vec<u8>>,
}

/// A gun as it is seen by the one who holds it.
pub struct Gun {
    plan: Plan,
    /// The origin of all is the grip. Most have too many voxels for one mesh.
    parts: Vec<Part>,
    dot: Option<Dot>,
    /// That of its second sight.
    canted: Option<Dot>,
    /// What was seen in it last.
    reticle: Option<Reticle>,
    /// The glass that enlarges, when one looks through it.
    lens: Option<Lens>,
    flash: Flash,
    casings: Casings,
    smoke: Smoke,
    silencer: Option<Silencer>,
    /// Where its muzzle was shown last.
    muzzle: Option<Vec3>,
    port: Option<Vec3>,
    carry: Carry,
}

impl Gun {
    /// `number` tells it from the other gun, which may be of the same kind.
    pub fn new(
        number: usize,
        gun: &kit::Gun,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let plan = Plan::new(gun)?;
        let own = format!("{number} {}", gun.folder);
        let around = (camera, shader, manager);
        let silencer = Silencer::new(&own, gun, &plan.shape, around)?;
        let is_quiet = silencer.is_some();
        let mut parts = Vec::new();
        for (number, planned) in plan.parts.iter().enumerate() {
            // That is drawn by itself.
            if silencer
                .as_ref()
                .is_some_and(|own| own.piece == planned.piece)
            {
                continue;
            }
            let arrays = planned.model.whole(VOXEL, planned.origin);
            for (i, arrays) in arrays.iter().enumerate() {
                // The same part can be on two sides of a gun.
                let name = format!("{} {number} on {own} {i}", planned.name);
                let mesh = crate::render::voxel::node(&name, arrays.upload()?, manager)?;
                mesh.set_shader(&shader.shader);
                mesh.set_active(false);
                camera.add(&mesh);
                let Planned { piece, belongs, .. } = *planned;
                let sizes = planned.sizes.clone();
                parts.push(Part {
                    mesh,
                    piece,
                    belongs,
                    sizes,
                });
            }
        }
        let dot = plan.dot.clone().map(|dot| Dot::new(dot, plan.eye));
        let canted = plan.canted.as_ref().and_then(|canted| {
            let away = -(canted.at_eye.z + canted.aim.z);
            Some(Dot::new(canted.dot.clone()?, away))
        });
        Ok(Self {
            parts,
            dot,
            canted,
            reticle: None,
            lens: None,
            flash: Flash::new(&own, flash::NEAR, camera, shader, manager)?,
            casings: Casings::new(&own, plan.throws_shells, camera, shader, manager)?,
            smoke: Smoke::new((&own, is_quiet), camera, shader, manager)?,
            silencer,
            muzzle: None,
            port: None,
            carry: Carry::default(),
            plan,
        })
    }

    /// Show it `delta` seconds after the last time. `flash` is the number of the shot that
    /// still flashes, and `ejects` that of the one whose casing flies out now. `eye` is
    /// how its sight is looked at. Returns where everything on it shines that can.
    pub fn show(
        &mut self,
        moment: &Moment,
        delta: f32,
        (flash, ejects): (Option<u32>, Option<u32>),
        (tint, eye): (Color, &Eye),
        arms: &mut Arms,
    ) -> Vec<Beam> {
        let mut carried = self.carry.follow(&self.plan, moment, delta);
        if eye.through.scoped >= 1.0
            && let Some(glass) = self.opening(&carried)
        {
            carried.held.by += scope::steadied(glass, eye.near);
        }
        arms.show(&self.plan, &carried, moment, delta, tint);
        for part in &self.parts {
            let at = in_hand(&self.plan.shape, carried.held, carried.placed[part.piece]);
            let [x, y, z] = at.turn.euler();
            part.mesh.set_position(vector(at.by));
            part.mesh.set_euler(x, y, z);
            part.mesh.set_tint(tint);
            let is_seen = is_seen(part.belongs, part.sizes.as_deref(), carried.magazine);
            part.mesh.set_active(is_seen);
        }
        if let Some(silencer) = &self.silencer {
            let placed = carried.placed[silencer.piece];
            let at = in_hand(&self.plan.shape, carried.held, placed);
            silencer.show(at, self.smoke.glows(), tint);
        }
        let is_canted = eye.canted > 0.5;
        let magnified = match self.plan.magnifier {
            Some(_) => 1.0 - moment.aside,
            None => 0.0,
        };
        let eye = &Eye { magnified, ..*eye };
        self.reticle = self.dot.as_ref().filter(|_| !is_canted).and_then(|dot| {
            // The glass moves with the slide, and the light is where the gun points.
            let away = Vec3::new(0.0, 0.0, -dot.away());
            let glass = self.on_piece(&carried, "sight", away - self.plan.at_eye);
            let ahead = carried.held.turn.turn(Vec3::new(0.0, 0.0, -1.0));
            dot.seen(glass, ahead, eye)
        });
        if let Some((dot, canted)) = self.canted.as_ref().zip(self.plan.canted.as_ref())
            && is_canted
        {
            let glass = self.on_piece(&carried, CANTED, canted.aim);
            let ahead = carried.held.turn.turn(Vec3::new(0.0, 0.0, -1.0));
            self.reticle = dot.seen(
                glass,
                ahead,
                &Eye {
                    setting: 0,
                    magnified: 0.0,
                    ..*eye
                },
            );
        }
        self.lens = self.lens(&carried, eye).filter(|_| !is_canted);
        if let Some((reticle, lens)) = self.reticle.as_mut().zip(self.lens)
            && eye.through.scoped > 0.5
        {
            reticle.at = lens.at;
            reticle.glass = (lens.middle, [lens.radius; 2]);
        }
        let launches = moment.under.then_some(LAUNCHES);
        let mouths = launches.into_iter().chain(["muzzle"]);
        let mut mouths = mouths.filter_map(|name| Some((name, self.plan.point(name)?)));
        if let Some((name, muzzle)) = mouths.next() {
            let muzzle = self.on_piece(&carried, name, muzzle);
            let flash = flash.filter(|_| self.plan.flash > 0.0);
            self.flash.show(flash, muzzle, carried.held.turn);
            self.muzzle = Some(muzzle);
        }
        if let (Some(shot), Some(port)) = (ejects, self.plan.point("port")) {
            self.casings.throw(carried.held.put(port), shot);
        }
        self.port = self.plan.point("port").map(|port| carried.held.put(port));
        self.casings.update(delta);
        self.casings.show(tint);
        let ahead = carried.held.turn.turn(Vec3::new(0.0, 0.0, -1.0));
        let shines = self.plan.shines.iter().map(|(place, shines)| {
            let named = [place.as_str(), "muzzle"];
            let point = named
                .into_iter()
                .find(|name| self.plan.point(name).is_some());
            let at = point.and_then(|name| Some((name, self.plan.point(name)?)));
            Beam {
                shines: *shines,
                at: at.map_or(Vec3::ZERO, |(name, at)| self.on_piece(&carried, name, at)),
                ahead,
            }
        });
        shines.collect()
    }

    /// So many shots were fired with it.
    pub fn heat(&mut self, shots: u32) {
        self.smoke.fire(shots, self.plan.throws_shells);
    }

    /// Show the smoke of it once it is too hot. The view has turned by `turned` in these `delta`
    /// seconds.
    pub fn smoke(&mut self, turned: Rotation, aimed: f32, delta: f32, tint: Color) {
        self.smoke
            .update([self.muzzle, self.port], aimed, turned, delta);
        self.smoke.show(tint);
    }

    /// It is not in the hands for `delta` seconds.
    pub fn cool(&mut self, delta: f32) {
        self.smoke.update([None; 2], 0.0, Rotation::NONE, delta);
    }

    /// Where something is that is on the same piece as a named point, and in metres from the
    /// grip at rest.
    fn on_piece(&self, carried: &Carried, point: &str, at: Vec3) -> Vec3 {
        let shape = &self.plan.shape;
        let piece = shape.piece_with(point).unwrap_or(0);
        in_hand(shape, carried.held, carried.placed[piece]).put(at)
    }

    /// How it is looked through when it is set in this way and so far up.
    pub fn through(&self, setting: u8, aimed: f32, aside: f32) -> Through {
        let dot = self.dot.as_ref();
        if let (Some(magnified), Some(_)) = (&self.plan.magnifier, dot) {
            return Through {
                scoped: scoped(aimed * (1.0 - aside)),
                zoom: magnified.by.zoom,
                view: magnified.by.view,
                thermal: false,
            };
        }
        dot.map_or_else(Through::default, |dot| dot.through(setting, aimed))
    }

    /// Whether goggles can stay down while one looks through this sight of it.
    pub fn has_room(&self, looks: LooksAt) -> bool {
        self.plan.has_room(looks)
    }

    /// What is seen in the glass of its sight, if there is any.
    pub fn dot(&self) -> Option<&pack::Dot> {
        self.plan.dot.as_ref()
    }

    /// What there is to say when its sight was set in this way.
    pub fn says(&self, setting: u8) -> String {
        let dot = self.plan.dot.as_ref();
        dot.map_or_else(String::new, |dot| dot.says(setting))
    }

    /// Where the middle of the glass that enlarges is, seen from the eye.
    fn opening(&self, carried: &Carried) -> Option<Vec3> {
        let (point, middle) = self.plan.opens()?;
        Some(self.on_piece(carried, point, middle))
    }

    fn lens(&self, carried: &Carried, eye: &Eye) -> Option<Lens> {
        let radius = (self.plan.enlarges()? + 0.5) * VOXEL;
        let glass = self.opening(carried)?;
        let ahead = carried.held.turn.turn(Vec3::new(0.0, 0.0, -1.0));
        let on_screen = |at: Vec3| [at.x, at.y].map(|side| side / (-at.z).max(0.03) * eye.near);
        Some(Lens {
            middle: on_screen(glass),
            radius: radius / (-glass.z).max(0.03) * eye.near,
            at: on_screen(ahead),
            ahead,
        })
    }

    /// The glass that enlarges, as it was last.
    pub fn looked_through(&self) -> Option<Lens> {
        self.lens
    }

    /// What is seen in its sight now.
    pub fn reticle(&self) -> Option<&Reticle> {
        self.reticle.as_ref()
    }

    /// Nothing of it is drawn any more.
    pub fn leave(self, camera: &Camera3D) {
        let parts = self.parts.iter().map(|part| &part.mesh);
        let rest = self.casings.nodes().chain(self.smoke.nodes());
        let rest = rest.chain([self.flash.node()]);
        let rest = rest.chain(self.silencer.iter().flat_map(Silencer::nodes));
        for node in parts.chain(rest) {
            camera.remove(node);
        }
    }

    pub fn hide(&mut self) {
        for part in &self.parts {
            part.mesh.set_active(false);
        }
        if let Some(silencer) = &self.silencer {
            silencer.hide();
        }
        self.reticle = None;
        self.lens = None;
        self.casings.hide();
        self.flash.hide();
        self.smoke.hide();
        self.muzzle = None;
        self.carry.put_away();
    }
}
