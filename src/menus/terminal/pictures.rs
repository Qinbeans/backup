use std::time::Instant;

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D};

use super::character;
use super::faces;
use super::layout::{self, Area, WINDOW};
use super::view::Seen;
use crate::content::traders;
use crate::menus::booth::{COMPUTER, FIELD_OF_VIEW};
use crate::menus::pages::Pages;
use crate::menus::screens::{Screen, Tab};
use crate::menus::shop::{Counter, Offer};
use crate::menus::stash::Shown;
use crate::render::shaders::{PictureLook, PictureShader};
use crate::render::view::vector;
use crate::render::voxel::{Fit, MeshArrays, boxes};
use crate::stage::Stage;

/// How far from the eye they hang, just in front of the glass, in metres.
const AWAY: f32 = 0.382;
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
/// How long a thing stays chosen until its large picture is made, in seconds. While a key goes along
/// the list, none has to be.
const SETTLED: f32 = 0.09;
/// How long making small ones may take before the others wait for the next frame, in seconds.
const MAKING: f32 = 0.004;
/// From the side, with the front to the right.
const SIDEWAYS: f32 = -90.0;

/// The pictures on the computer's screen. They are models that hang in front of the glass,
/// where the words leave room for them.
pub struct Pictures {
    clean: PictureShader,
    /// For the large picture, which is drawn anew for each thing.
    large: PictureShader,
    camera: PictureShader,
    /// One for each row of a list that is on the glass.
    small: Vec<Picture>,
    /// Every small one that was made. They are all kept, since whoever goes along a list comes back.
    made: Vec<Shown>,
    chosen: Picture,
    /// What it is compared with in its details.
    beside: Picture,
    faces: Vec<Mesh3D>,
    /// What is chosen, and since when.
    since: (Option<Shown>, f32),
}

/// A node that shows a thing, or nothing yet.
struct Picture {
    node: Mesh3D,
    shows: Option<Shown>,
}

/// The offer whose large picture is shown.
pub fn chosen<'a>(pages: &Pages, counter: &'a Counter) -> Option<&'a Offer> {
    match pages.screen() {
        Screen::Buy(_) | Screen::Sell(_) => counter.offers().get(pages.selected()),
        _ => None,
    }
}

/// The small pictures that are on the glass: the row, its place among those seen, and what.
fn listed<'a>(pages: &Pages, counter: &'a Counter) -> Vec<(usize, usize, &'a Shown)> {
    if !matches!(pages.screen(), Screen::Buy(_) | Screen::Sell(_)) {
        return Vec::new();
    }
    let seen = counter.offers().iter().enumerate().skip(pages.scroll());
    let seen = seen.take(WINDOW).enumerate();
    let modelled = seen.filter_map(|(slot, (row, o))| Some((row, slot, o.picture.as_ref()?)));
    modelled.collect()
}

/// Whether the face of a trader is on the glass, and whose.
fn face(pages: &Pages) -> Option<usize> {
    let is_open = pages.screen() == Screen::Terminal(Tab::Traders);
    let who = pages.selected();
    (is_open && who < traders::all().len()).then_some(who)
}

/// Where words and glass leave room for pictures.
pub fn places(seen: Seen) -> Vec<Area> {
    let Seen {
        pages,
        counter,
        closely,
        ..
    } = seen;
    let mut places: Vec<Area> = character::figure(seen).into_iter().collect();
    if let Some((first, other)) = closely.pictures() {
        let is_there = chosen(pages, counter).is_some_and(|offer| offer.picture.is_some());
        places.extend(is_there.then_some(first));
        places.extend(other.map(|_| layout::SECOND));
        return places;
    }
    if face(pages).is_some() {
        places.push(layout::FACE);
    }
    let rows = listed(pages, counter).into_iter();
    places.extend(rows.map(|(row, ..)| layout::small(pages.row_top(row))));
    if chosen(pages, counter).is_some_and(|offer| offer.picture.is_some()) {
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

/// Whether it turns round when it is large. A still picture is flat.
fn turns(thing: &Shown) -> bool {
    matches!(thing, Shown::Model(..))
}

fn arrays(thing: &Shown, large: bool) -> Result<MeshArrays> {
    let model = thing.model()?;
    Ok(match (large, turns(thing)) {
        (true, true) => model.arrays(half(layout::LARGE), TURNING_ROUND, FINE),
        (true, false) => model.arrays(half(layout::LARGE), Fit::Sideways, FINE),
        (false, _) => model.arrays(half(layout::small(0.0)), Fit::Sideways, COARSE),
    })
}

/// Under which the meshes of the large pictures are kept.
const LARGEST: &str = "chosen";
const OTHER: &str = "compared";

impl Picture {
    /// Show it large, turned as far as it is after so many seconds.
    fn show(
        &mut self,
        thing: &Shown,
        place: Area,
        time: f32,
        key: &str,
        manager: &Manager,
    ) -> Result<()> {
        if self.shows.as_ref() != Some(thing) {
            let mesh = arrays(thing, true)?.upload()?;
            self.node.set_mesh(manager, key, mesh)?;
            self.shows = Some(thing.clone());
        }
        let turned = if turns(thing) { time * TURNING } else { 0.0 };
        self.node.set_euler(0.0, SIDEWAYS + turned, 0.0);
        self.node.set_position(vector(behind(place)));
        self.node.set_active(true);
        Ok(())
    }
}

impl Pictures {
    /// Show a small picture in this place among those on the glass. It is made if that never was,
    /// for which there may be no `time` left. Returns whether it is there.
    fn show(
        &mut self,
        slot: usize,
        thing: &Shown,
        may_make: bool,
        manager: &Manager,
    ) -> Result<bool> {
        let node = &self.small[slot].node;
        if self.small[slot].shows.as_ref() != Some(thing) {
            let key = |at: usize| format!("small picture {at}");
            if let Some(at) = self.made.iter().position(|made| made == thing) {
                node.use_mesh(manager, &key(at))?;
            } else if may_make {
                let mesh = arrays(thing, false)?.upload()?;
                node.set_mesh(manager, &key(self.made.len()), mesh)?;
                self.made.push(thing.clone());
            } else {
                return Ok(false);
            }
            self.small[slot].shows = Some(thing.clone());
        }
        self.small[slot].node.set_active(true);
        Ok(true)
    }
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
        let nothing = boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001);
        let spare = |key: String, shader: &PictureShader| -> Result<Picture> {
            Ok(Picture {
                node: node(&key, &nothing, shader)?,
                shows: None,
            })
        };
        let small = (0..WINDOW)
            .map(|slot| spare(format!("for sale {slot}"), &clean))
            .collect::<Result<_>>()?;
        let chosen = spare(LARGEST.into(), &large)?;
        let beside = spare(OTHER.into(), &large)?;
        let mut frozen = Vec::new();
        for trader in traders::all() {
            let voxel = layout::FACE.wide * layout::METRES / faces::SIZE[0] as f32;
            let centre = [
                faces::SIZE[0] as f32 / 2.0,
                faces::SIZE[1] as f32 / 2.0,
                0.0,
            ];
            let parts = boxes::around(faces::of(trader.id), voxel, centre);
            let face = node(&format!("face of {}", trader.id), &parts, &bad)?;
            face.set_position(vector(behind(layout::FACE)));
            frozen.push(face);
        }
        Ok(Self {
            clean,
            large,
            camera: bad,
            small,
            made: Vec::new(),
            chosen,
            beside,
            faces: frozen,
            since: (None, 0.0),
        })
    }

    /// Call every frame. `time` is in seconds.
    pub fn update(&mut self, seen: Seen, time: f32, manager: &Manager) -> Result<()> {
        let Seen {
            pages,
            session,
            counter,
            closely,
            ..
        } = seen;
        let ready = session.here() && session.starting().is_none();
        let details = closely.pictures().filter(|_| ready);
        for picture in &self.small {
            picture.node.set_active(false);
        }
        if ready && details.is_none() {
            let began = Instant::now();
            for (row, slot, thing) in listed(pages, counter) {
                let may_make = began.elapsed().as_secs_f32() < MAKING;
                if self.show(slot, thing, may_make, manager)? {
                    let node = &self.small[slot].node;
                    node.set_euler(0.0, SIDEWAYS, 0.0);
                    let place = layout::small(pages.row_top(row));
                    node.set_position(vector(behind(place)));
                }
            }
        }
        let thing = chosen(pages, counter).and_then(|offer| offer.picture.as_ref());
        let thing = thing.filter(|_| ready);
        if self.since.0.as_ref() != thing {
            self.since = (thing.cloned(), time);
        }
        let for_so_long = time - self.since.1;
        let is_there = self.chosen.shows.as_ref() == thing;
        match thing.filter(|_| is_there || for_so_long >= SETTLED) {
            Some(thing) => {
                let place = details.map_or(layout::LARGE, |(place, _)| place);
                self.chosen
                    .show(thing, place, for_so_long, LARGEST, manager)?;
            }
            None => self.chosen.node.set_active(false),
        }
        // Not both in the same frame.
        let other = details.and_then(|(_, other)| other);
        let is_made = |other: &&Shown| is_there || self.beside.shows.as_ref() == Some(*other);
        match other.filter(is_made) {
            Some(other) => {
                self.beside
                    .show(other, layout::SECOND, for_so_long, OTHER, manager)?;
            }
            None => self.beside.node.set_active(false),
        }
        self.clean.draw_to(session.time() * DRAWING);
        self.camera
            .draw_to(layout::FACE.y + session.time() * DRAWING / 3.0);
        self.large.draw_to(layout::LARGE.y + for_so_long * DRAWING);

        let shown = face(pages).filter(|_| ready);
        for (i, face) in self.faces.iter().enumerate() {
            face.set_active(shown == Some(i));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::placeholders;

    #[test]
    fn every_model_is_there_and_fits_its_place() {
        for (kind, _) in placeholders::tagged().unwrap() {
            let Some(thing) = Shown::new_of(kind) else {
                continue;
            };
            let large = arrays(&thing, true).unwrap();
            let [wide, high] = half(layout::LARGE);
            assert!(!large.indices.is_empty(), "{kind}");
            for corner in large.vertices.chunks_exact(3) {
                if turns(&thing) {
                    // However it is turned.
                    let around = corner[0].hypot(corner[2]);
                    assert!(around <= wide * 1.001, "{kind}");
                    assert!(corner[1].abs() + LEAN * around <= high * 1.001, "{kind}");
                } else {
                    assert!(corner[2].abs() <= wide * 1.001, "{kind}");
                    assert!(corner[1].abs() <= high * 1.001, "{kind}");
                }
            }
            let [wide, high] = half(layout::small(0.0));
            for corner in arrays(&thing, false).unwrap().vertices.chunks_exact(3) {
                assert!(corner[2].abs() <= wide * 1.001, "{kind}");
                assert!(corner[1].abs() <= high * 1.001, "{kind}");
            }
        }
    }
}
