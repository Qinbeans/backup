use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Mesh3D};

use super::faces::{self, FACES};
use super::layout::{self, Area};
use super::session::Session;
use crate::content::models;
use crate::content::traders::TRADERS;
use crate::menus::booth::{COMPUTER, FIELD_OF_VIEW};
use crate::menus::pages::Pages;
use crate::menus::screens::{Screen, Tab};
use crate::render::shaders::{PictureLook, PictureShader};
use crate::render::view::vector;
use crate::render::voxel::{Fit, MeshArrays, boxes};
use crate::stage::Stage;

/// How far from the eye they hang, just in front of the glass, in metres.
const AWAY: f32 = 0.431;
/// How finely the large and the small ones are made, in voxels along their length.
const FINE: i32 = 130;
const COARSE: i32 = 34;
/// How much higher the far side is drawn, as if seen from above.
const LEAN: f32 = 0.25;
const CLEAN: PictureLook = PictureLook {
    noise: 0.0,
    green: 0.35,
    lean: LEAN,
};
const BAD: PictureLook = PictureLook {
    noise: 1.0,
    green: 0.9,
    lean: 0.0,
};
const TURNING_ROUND: Fit = Fit::Turning { lean: LEAN };
/// How fast they are drawn, in pixels down a second.
const DRAWING: f32 = 260.0;
/// Degrees that the large one turns in a second.
const TURNING: f32 = 32.0;
/// From the side, with the front to the right.
const SIDEWAYS: f32 = -90.0;

/// The pictures on the computer's screen. They are models that hang in front of the glass,
/// where the words leave room for them.
pub struct Pictures {
    clean: PictureShader,
    /// For the large picture, which is drawn anew for each thing.
    large: PictureShader,
    camera: PictureShader,
    goods: Vec<Shown>,
    faces: Vec<Mesh3D>,
    chosen: Option<(usize, usize)>,
    /// When it was chosen.
    since: f32,
}

/// A thing for sale, by its trader and its place in the list.
struct Shown {
    good: (usize, usize),
    small: Mesh3D,
    large: Mesh3D,
}

/// The trader and the thing whose large picture is shown.
pub fn chosen(pages: &Pages) -> Option<(usize, usize)> {
    match pages.screen() {
        Screen::Trader(trader) => {
            let good = pages.selected();
            (good < TRADERS[trader].sells.len()).then_some((trader, good))
        }
        Screen::Order(trader, good) => Some((trader, good)),
        _ => None,
    }
}

/// Where words and glass leave room for pictures.
pub fn places(pages: &Pages) -> Vec<Area> {
    let mut places = Vec::new();
    match pages.screen() {
        Screen::Terminal(Tab::Traders) if pages.selected() < TRADERS.len() => {
            places.push(layout::FACE);
        }
        Screen::Trader(trader) => {
            let sells = TRADERS[trader].sells.iter().enumerate();
            let modelled = sells.filter(|(_, good)| good.model().is_some());
            places.extend(modelled.map(|(i, _)| layout::small(pages.row_top(i))));
        }
        _ => {}
    }
    if chosen(pages).is_some_and(|(trader, good)| TRADERS[trader].sells[good].model().is_some()) {
        places.push(layout::LARGE);
    }
    places
}

/// The point in the booth that is seen at the middle of an area.
fn behind(area: Area) -> Vec3 {
    let (x, y) = (area.x + area.wide / 2.0, area.y + area.high / 2.0);
    let (across, down) = (x - 160.0, y - 120.0);
    COMPUTER + Vec3::new(across * layout::METRES, -down * layout::METRES, -AWAY)
}

/// Half of an area, in metres, with a little room around.
fn half(area: Area) -> [f32; 2] {
    [area.wide, area.high].map(|pixels| (pixels / 2.0 - 1.0) * layout::METRES)
}

impl Pictures {
    pub fn new(camera: &Camera3D, stage: &Stage) -> Result<Self> {
        let clean = PictureShader::new(CLEAN, FIELD_OF_VIEW)?;
        let large = PictureShader::new(CLEAN, FIELD_OF_VIEW)?;
        let bad = PictureShader::new(BAD, FIELD_OF_VIEW)?;
        let node = |name: &str, arrays: &MeshArrays, shader: &PictureShader| -> Result<Mesh3D> {
            let origin = vector(Vec3::ZERO);
            let node = Mesh3D::new(&stage.manager, name, name, arrays.upload()?, origin);
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            Ok(node)
        };
        let mut goods = Vec::new();
        for (t, trader) in TRADERS.iter().enumerate() {
            for (g, good) in trader.sells.iter().enumerate() {
                let Some(folder) = good.model() else { continue };
                let model = models::load(folder)?;
                let small = model.arrays(half(layout::small(0.0)), Fit::Sideways, COARSE);
                let small = node(&format!("{folder} small"), &small, &clean)?;
                small.set_euler(0.0, SIDEWAYS, 0.0);
                let shown = model.arrays(half(layout::LARGE), TURNING_ROUND, FINE);
                let shown = node(&format!("{folder} large"), &shown, &large)?;
                shown.set_position(vector(behind(layout::LARGE)));
                goods.push(Shown {
                    good: (t, g),
                    small,
                    large: shown,
                });
            }
        }
        let mut frozen = Vec::new();
        for (parts, trader) in FACES.iter().zip(TRADERS) {
            let voxel = layout::FACE.wide * layout::METRES / faces::SIZE[0] as f32;
            let centre = [
                faces::SIZE[0] as f32 / 2.0,
                faces::SIZE[1] as f32 / 2.0,
                0.0,
            ];
            let face = node(trader.call_sign, &boxes::around(parts, voxel, centre), &bad)?;
            face.set_position(vector(behind(layout::FACE)));
            frozen.push(face);
        }
        Ok(Self {
            clean,
            large,
            camera: bad,
            goods,
            faces: frozen,
            chosen: None,
            since: 0.0,
        })
    }

    /// Call every frame. `time` is in seconds.
    pub fn update(&mut self, pages: &Pages, session: &Session, time: f32) {
        let ready = session.here() && session.starting().is_none();
        let chosen = chosen(pages).filter(|_| ready);
        if self.chosen != chosen {
            self.chosen = chosen;
            self.since = time;
        }
        let since = time - self.since;
        self.clean.draw_to(session.time() * DRAWING);
        self.camera
            .draw_to(layout::FACE.y + session.time() * DRAWING / 3.0);
        self.large.draw_to(layout::LARGE.y + since * DRAWING);

        let screen = pages.screen();
        for shown in &self.goods {
            let (trader, good) = shown.good;
            let listed = ready && screen == Screen::Trader(trader);
            shown.small.set_active(listed);
            if listed {
                let place = layout::small(pages.row_top(good));
                shown.small.set_position(vector(behind(place)));
            }
            let is_chosen = chosen == Some(shown.good);
            shown.large.set_active(is_chosen);
            if is_chosen {
                let turned = SIDEWAYS + since * TURNING;
                shown.large.set_euler(0.0, turned, 0.0);
            }
        }
        for (i, face) in self.faces.iter().enumerate() {
            let list = screen == Screen::Terminal(Tab::Traders);
            face.set_active(ready && list && pages.selected() == i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_there_and_fits_its_place() {
        for good in TRADERS.iter().flat_map(|trader| trader.sells) {
            let Some(folder) = good.model() else { continue };
            let model = models::load(folder).unwrap();
            let [wide, high] = half(layout::LARGE);
            let arrays = model.arrays([wide, high], TURNING_ROUND, FINE);
            assert!(!arrays.indices.is_empty(), "{folder}");
            for corner in arrays.vertices.chunks_exact(3) {
                // However it is turned.
                let around = corner[0].hypot(corner[2]);
                assert!(around <= wide * 1.001, "{folder}");
                assert!(corner[1].abs() + LEAN * around <= high * 1.001, "{folder}");
            }
            let [wide, high] = half(layout::small(0.0));
            let arrays = model.arrays([wide, high], Fit::Sideways, COARSE);
            for corner in arrays.vertices.chunks_exact(3) {
                assert!(corner[2].abs() <= wide * 1.001, "{folder}");
                assert!(corner[1].abs() <= high * 1.001, "{folder}");
            }
        }
    }
}
