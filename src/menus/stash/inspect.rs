//! A thing looked at closely: its model, large, to be turned around with the mouse.

use anyhow::{Result, ensure};
use backup_sim::stash::Id;
use beam::{Camera3D, Color, Manager, Mesh3D, Scene, Vector3};

use super::card::lines;
use super::details::Details;
use super::layout::Area;
use super::pictures::Shown;
use super::view::Words;
use crate::content::models::Whose;
use crate::logging::events;
use crate::menus::boxes::Boxes;
use crate::menus::input::Input;
use crate::menus::turning::{ROOM, Turning};
use crate::render::shaders::CloseShader;
use crate::render::voxel::{MeshArrays, Model, Shade, boxes};
use crate::stage::Stage;
use crate::storage::stash::Locker;

/// From the right and a little from ahead and above, as things lie on their tiles.
const FIRST: (f32, f32) = (-112.0, -14.0);
/// How many meshes a model may take.
const MOST_PARTS: usize = 12;

pub const BACK: Color = Color::rgb(14, 19, 16);
pub const EDGE: Color = Color::rgb(168, 184, 152);
pub const NAME: Color = Color::rgb(232, 232, 212);
pub const PLAIN: Color = Color::rgb(168, 184, 152);
pub const FAINT: Color = Color::rgb(104, 118, 98);
pub const HOW: &str = "Drag turns   Right drag moves   Wheel: closer";
/// From the edge of the panel to its words.
pub const EDGES: f32 = 6.0;
pub const LINE: f32 = 10.0;

/// The panel. The way back is above it.
pub fn panel(width: f32) -> Area {
    Area {
        x: 14.0,
        y: 48.0,
        wide: width - 28.0,
        high: 184.0,
    }
}

/// Draw the panel, with two boxes.
pub fn frame(boxes: &mut Boxes, area: Area) {
    let grown = Area {
        x: area.x - 1.0,
        y: area.y - 1.0,
        wide: area.wide + 2.0,
        high: area.high + 2.0,
    };
    boxes.fill(grown, EDGE);
    boxes.fill(area, BACK);
}

/// What the player does with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inspect {
    pub id: Id,
    turning: Turning,
}

impl Inspect {
    pub fn new(id: Id) -> Self {
        let turning = Turning::new(FIRST, true);
        Self { id, turning }
    }

    /// Returns whether the player goes on looking.
    pub fn update(&mut self, input: &Input, delta: f32) -> bool {
        let area = panel(input.width);
        let begins = input.click || input.context;
        if begins && !area.holds(input.pointer) {
            return false;
        }
        let keys = f32::from(i8::from(input.up) - i8::from(input.down));
        self.turning.update(input, area, input.wheel + keys, delta);
        true
    }
}

/// A node that shows a part of the model, or nothing yet. Its mesh is kept under `key`.
struct Part {
    node: Mesh3D,
    key: String,
}

/// What is on the panel, to make it only when that changes.
struct Seen {
    id: Id,
    shown: Shown,
    name: String,
    about: String,
    /// The places whose parts are lit up, each in its colour.
    lit: Vec<(String, Color)>,
    /// How many of the parts it takes.
    parts: usize,
}

/// Draws it, over everything else.
pub struct Closeup {
    boxes: Boxes,
    camera: Camera3D,
    shader: CloseShader,
    parts: Vec<Part>,
    seen: Option<Seen>,
    manager: Manager,
}

/// A colour of a part that is lit up: also what is black is seen then, and its shape stays.
fn brighter([r, g, b]: Shade, light: Color) -> Shade {
    let mix = |own: u8, light: u8| {
        let own = f32::from(own);
        (own * 0.6 + f32::from(light) * 0.5).min(255.0) as u8
    };
    [mix(r, light.r), mix(g, light.g), mix(b, light.b)]
}

/// How large a voxel is, so that a model of this size has room.
pub fn voxel(size: [i32; 3]) -> f32 {
    let [right, up, back] = size.map(|n| n as f32 / 2.0);
    (ROOM[0] / right.hypot(back)).min(ROOM[1] / up)
}

impl Closeup {
    /// `name` tells its meshes from those of others.
    pub fn new(name: &str, scene: &Scene, stage: &Stage) -> Result<Self> {
        let boxes = Boxes::new(scene, 2);
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new(name, Vector3::default(), ahead);
        camera.set_clear_depth(true);
        camera.set_active(false);
        let shader = CloseShader::new()?;
        let part = |i| {
            let key = format!("{name} {i}");
            let nothing = boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()?;
            let node = Mesh3D::new(&stage.manager, &key, &key, nothing, Vector3::default());
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            anyhow::Ok(Part { node, key })
        };
        let parts = (0..MOST_PARTS).map(part).collect::<Result<_>>()?;
        scene.add(&camera);
        Ok(Self {
            boxes,
            camera,
            shader,
            parts,
            seen: None,
            manager: stage.manager.clone(),
        })
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.camera.set_active(false);
    }

    /// Make its model, unless that is there already.
    fn look_up(
        &mut self,
        locker: &Locker,
        id: Id,
        whose: Option<&Whose>,
        lit: &[(String, Color)],
    ) -> Result<()> {
        let shown = Shown::of(id, locker);
        let is_same =
            |seen: &Seen| seen.id == id && Some(&seen.shown) == shown.as_ref() && seen.lit == lit;
        if self.seen.as_ref().is_some_and(is_same) {
            return Ok(());
        }
        self.seen = None;
        let (Some(shown), Some(details)) = (shown, Details::of(locker, id)?) else {
            return Ok(());
        };
        let mut model = shown.solid()?;
        for (place, color) in lit {
            if let Some(whose) = whose {
                whose.colour(&mut model, place, |shade| brighter(shade, *color));
            }
        }
        let made = meshes(&model);
        ensure!(made.len() <= self.parts.len(), "it takes too many meshes");
        for (i, Part { node, key }) in self.parts.iter().enumerate() {
            node.set_active(i < made.len());
            if let Some(mesh) = made.get(i) {
                node.set_mesh(&self.manager, key, mesh.upload()?)?;
            }
        }
        self.seen = Some(Seen {
            id,
            shown,
            name: details.name,
            about: details.about,
            lit: lit.to_vec(),
            parts: made.len(),
        });
        Ok(())
    }

    /// Only the model, in this area and with boxes of somebody else, with some of its parts lit up.
    /// Returns its name.
    pub fn show_in(
        &mut self,
        locker: &Locker,
        id: Id,
        turning: &Turning,
        room: Area,
        width: f32,
        (whose, lit): (Option<&Whose>, &[(String, Color)]),
    ) -> String {
        self.clear();
        if let Err(error) = self.look_up(locker, id, whose, lit) {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, error);
        }
        let Some(seen) = &self.seen else {
            return Default::default();
        };
        turning.aim(&self.camera, &self.shader, room, width);
        self.camera.set_active(seen.parts > 0);
        seen.name.clone()
    }

    /// Returns the words that go with it.
    pub fn show(&mut self, locker: &Locker, inspect: &Inspect, width: f32) -> Vec<Words> {
        self.clear();
        if let Err(error) = self.look_up(locker, inspect.id, None, &[]) {
            tracing::warn!(
                event = events::DETAILS_MISSING,
                error = format!("{error:#}")
            );
        }
        let area = panel(width);
        frame(&mut self.boxes, area);
        let mut words = Vec::new();
        let mut write = |text: &str, y: f32, color| {
            words.push(Words {
                words: text.into(),
                at: (area.x + EDGES, y),
                color,
            });
        };
        let foot = area.y + area.high - LINE - 3.0;
        write(HOW, foot, FAINT);
        let Some(Seen {
            name, about, parts, ..
        }) = &self.seen
        else {
            return words;
        };
        write(name, area.y + 4.0, NAME);
        let about = lines(about, area.wide - 2.0 * EDGES);
        let mut above = foot - 2.0;
        for line in about.iter().rev() {
            above -= LINE;
            write(line, above, PLAIN);
        }
        // Between the words, so that nothing is behind them.
        let top = area.y + LINE + 6.0;
        let room = Area {
            y: top,
            high: above - 2.0 - top,
            ..area
        };
        inspect.turning.aim(&self.camera, &self.shader, room, width);
        self.camera.set_active(*parts > 0);
        words
    }
}

/// All of a model, around the origin.
fn meshes(model: &Model) -> Vec<MeshArrays> {
    let size = model.size();
    model.whole(voxel(size), size.map(|n| n as f32 / 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::placeholders;

    fn middle() -> Input {
        Input {
            pointer: (160.0, 120.0),
            width: 320.0,
            ..Input::default()
        }
    }

    fn first() -> Inspect {
        let locker = Locker::with_everything().unwrap();
        let (id, _) = locker.stash.things().next().unwrap();
        Inspect::new(id)
    }

    #[test]
    fn a_click_beside_the_panel_closes_it() {
        let mut inspect = first();
        let mut input = middle();
        input.click = true;
        assert!(inspect.update(&input, 0.1));
        input.pointer = (100.0, 38.0);
        assert!(!inspect.update(&input, 0.1));
    }

    #[test]
    fn everything_with_a_model_can_be_seen_closely() {
        for (kind, _) in placeholders::tagged().unwrap() {
            let shown = Shown::new_of(kind);
            assert_eq!(shown.is_some(), Shown::is_there(kind), "{kind}");
            let Some(shown) = shown else { continue };
            let made = meshes(&shown.solid().unwrap());
            assert!(
                (1..=MOST_PARTS).contains(&made.len()),
                "{kind}: {}",
                made.len()
            );
            for corner in made.iter().flat_map(|part| part.vertices.chunks_exact(3)) {
                assert!(corner[0].hypot(corner[2]) <= ROOM[0] * 1.001, "{kind}");
                assert!(corner[1].abs() <= ROOM[1] * 1.001, "{kind}");
            }
        }
    }
}
