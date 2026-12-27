//! A thing looked at closely: its model, large, to be turned around with the mouse.

use anyhow::{Result, ensure};
use backup_sim::stash::Id;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D, Scene, Vector3};

use super::card::lines;
use super::details::Details;
use super::layout::Area;
use super::pictures::Shown;
use super::view::Words;
use crate::config::constants::PICTURE_HEIGHT;
use crate::logging::events;
use crate::menus::boxes::Boxes;
use crate::menus::input::Input;
use crate::render::shaders::CloseShader;
use crate::render::view::{self, Head};
use crate::render::voxel::{MeshArrays, Model, boxes};
use crate::stage::Stage;
use crate::storage::stash::Locker;

/// Of the eye, from top to bottom in degrees, before one gets any closer.
const FIELD_OF_VIEW: f32 = 50.0;
/// Half of what a model may be long, and high, in metres. The eye is 1 m from its middle.
const ROOM: [f32; 2] = [0.46, 0.22];
/// From the right and a little from ahead and above, as things lie on their tiles.
const FIRST: (f32, f32) = (-112.0, -14.0);
/// Degrees for each pixel that the mouse is dragged.
const TURNS: f32 = 1.1;
/// Degrees in a second, until it is taken hold of.
const BY_ITSELF: f32 = 16.0;
const STEEPEST: f32 = 89.0;
/// How much closer a notch of the wheel gets, and how close one can be.
const NOTCH: f32 = 1.2;
const CLOSENESS: (f32, f32) = (0.7, 8.0);
/// How quickly it follows the mouse. More is quicker.
const FOLLOWS: f32 = 20.0;
/// How many meshes a model may take.
const MOST_PARTS: usize = 12;

const BACK: Color = Color::rgb(14, 19, 16);
const EDGE: Color = Color::rgb(168, 184, 152);
const NAME: Color = Color::rgb(232, 232, 212);
const PLAIN: Color = Color::rgb(168, 184, 152);
const FAINT: Color = Color::rgb(104, 118, 98);
const HOW: &str = "Drag turns   Right drag moves   Wheel: closer";
/// From the edge of the panel to its words.
const EDGES: f32 = 6.0;
const LINE: f32 = 10.0;

/// The panel. The way back is above it.
fn panel(width: f32) -> Area {
    Area {
        x: 14.0,
        y: 48.0,
        wide: width - 28.0,
        high: 184.0,
    }
}

/// How one looks at it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    /// As those of a head, in degrees.
    yaw: f32,
    pitch: f32,
    closeness: f32,
    /// How far the eye is beside its middle, and above it, in metres.
    aside: (f32, f32),
}

impl Look {
    /// What a pixel of the small picture covers where the thing is, in metres.
    fn pixel(&self) -> f32 {
        let half = (FIELD_OF_VIEW / 2.0).to_radians().tan();
        half * 2.0 / PICTURE_HEIGHT as f32 / self.closeness
    }

    fn field_of_view(&self) -> f32 {
        let half = (FIELD_OF_VIEW / 2.0).to_radians().tan() / self.closeness;
        half.atan().to_degrees() * 2.0
    }
}

/// What the player does with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inspect {
    pub id: Id,
    /// Where it is, on its way to where it `goes`.
    look: Look,
    goes: Look,
    /// Where the pointer took hold of it a frame ago.
    held: Option<(f32, f32)>,
    is_touched: bool,
}

impl Inspect {
    pub fn new(id: Id) -> Self {
        let look = Look {
            yaw: FIRST.0,
            pitch: FIRST.1,
            closeness: 1.0,
            aside: (0.0, 0.0),
        };
        Self {
            id,
            look,
            goes: look,
            held: None,
            is_touched: false,
        }
    }

    /// Returns whether the player goes on looking.
    pub fn update(&mut self, input: &Input, delta: f32) -> bool {
        let begins = input.click || input.context;
        if begins && !panel(input.width).holds(input.pointer) {
            return false;
        }
        let goes = &mut self.goes;
        let is_dragged = input.holding || input.shoving;
        if let (true, Some(from)) = (is_dragged, self.held) {
            let by = (input.pointer.0 - from.0, input.pointer.1 - from.1);
            if input.shoving {
                let pixel = goes.pixel();
                let [aside, above] = ROOM;
                goes.aside.0 = (goes.aside.0 - by.0 * pixel).clamp(-aside, aside);
                goes.aside.1 = (goes.aside.1 + by.1 * pixel).clamp(-above, above);
            } else {
                // The eye goes round it, against the way that it is turned.
                goes.yaw += by.0 * TURNS;
                goes.pitch = (goes.pitch - by.1 * TURNS).clamp(-STEEPEST, STEEPEST);
            }
        }
        self.held = is_dragged.then_some(input.pointer);
        let keys = f32::from(i8::from(input.up) - i8::from(input.down));
        let closer = goes.closeness * NOTCH.powf(input.wheel + keys);
        goes.closeness = closer.clamp(CLOSENESS.0, CLOSENESS.1);
        self.is_touched |= is_dragged;
        if !self.is_touched {
            goes.yaw += BY_ITSELF * delta;
        }
        let part = 1.0 - (-FOLLOWS * delta).exp();
        let near = |from: f32, to: f32| from + (to - from) * part;
        self.look = Look {
            yaw: near(self.look.yaw, goes.yaw),
            pitch: near(self.look.pitch, goes.pitch),
            closeness: near(self.look.closeness, goes.closeness),
            aside: (
                near(self.look.aside.0, goes.aside.0),
                near(self.look.aside.1, goes.aside.1),
            ),
        };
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

/// How large a voxel is, so that a model of this size has room.
fn voxel(size: [i32; 3]) -> f32 {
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
    fn look_up(&mut self, locker: &Locker, id: Id) -> Result<()> {
        let shown = Shown::of(id, locker);
        let is_same = |seen: &Seen| seen.id == id && Some(&seen.shown) == shown.as_ref();
        if self.seen.as_ref().is_some_and(is_same) {
            return Ok(());
        }
        self.seen = None;
        let (Some(shown), Some(details)) = (shown, Details::of(locker, id, None)?) else {
            return Ok(());
        };
        let made = meshes(&shown.solid()?);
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
            parts: made.len(),
        });
        Ok(())
    }

    /// Returns the words that go with it.
    pub fn show(&mut self, locker: &Locker, inspect: &Inspect, width: f32) -> Vec<Words> {
        self.clear();
        if let Err(error) = self.look_up(locker, inspect.id) {
            tracing::warn!(
                event = events::DETAILS_MISSING,
                error = format!("{error:#}")
            );
        }
        let area = panel(width);
        let grown = Area {
            x: area.x - 1.0,
            y: area.y - 1.0,
            wide: area.wide + 2.0,
            high: area.high + 2.0,
        };
        self.boxes.fill(grown, EDGE);
        self.boxes.fill(area, BACK);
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
        let look = inspect.look;
        let mut head = Head {
            eye: Vec3::ZERO,
            yaw: look.yaw,
            pitch: look.pitch,
            roll: 0.0,
        };
        let middle = (
            room.x + room.wide / 2.0 - width / 2.0,
            room.y + room.high / 2.0 - PICTURE_HEIGHT as f32 / 2.0,
        );
        let pixel = look.pixel();
        head.eye = head.turn(Vec3::new(
            look.aside.0 - middle.0 * pixel,
            look.aside.1 + middle.1 * pixel,
            1.0,
        ));
        view::aim(&self.camera, head);
        self.camera.set_fovy(look.field_of_view());
        let (right, bottom) = (room.x + room.wide, room.y + room.high);
        self.shader.within(room.x, room.y, right, bottom);
        self.shader.light_from(head.turn(Vec3::new(-0.5, 0.7, 0.8)));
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

    /// Long enough for it to get to where it goes.
    fn settle(inspect: &mut Inspect, input: &Input) {
        assert!(inspect.update(input, 2.0));
    }

    #[test]
    fn it_turns_by_itself_until_it_is_taken_hold_of() {
        let mut inspect = first();
        settle(&mut inspect, &middle());
        assert!(inspect.look.yaw > FIRST.0 + BY_ITSELF);
        let mut input = middle();
        (input.click, input.holding) = (true, true);
        settle(&mut inspect, &input);
        let before = inspect.goes;
        input.click = false;
        input.pointer = (170.0, 220.0);
        settle(&mut inspect, &input);
        assert!((inspect.goes.yaw - before.yaw - 10.0 * TURNS).abs() < 1e-3);
        assert_eq!(inspect.goes.pitch, -STEEPEST, "no further than from above");
        settle(&mut inspect, &middle());
        let goes = inspect.goes;
        settle(&mut inspect, &middle());
        assert_eq!(inspect.goes, goes, "it stays as it was let go of");
    }

    #[test]
    fn it_is_moved_as_far_as_the_pointer_and_never_out_of_sight() {
        let mut inspect = first();
        for _ in 0..3 {
            let wheel = 1.0;
            settle(&mut inspect, &Input { wheel, ..middle() });
        }
        assert!((inspect.goes.closeness - NOTCH.powi(3)).abs() < 1e-3);
        let mut input = Input {
            shoving: true,
            context: true,
            ..middle()
        };
        settle(&mut inspect, &input);
        let yaw = inspect.goes.yaw;
        input.context = false;
        input.pointer = (150.0, 120.0);
        settle(&mut inspect, &input);
        let moved = inspect.goes.aside.0 / inspect.goes.pixel();
        assert!((moved - 10.0).abs() < 1e-3, "{moved}");
        assert_eq!(inspect.goes.yaw, yaw);
        input.pointer = (-9000.0, 9000.0);
        settle(&mut inspect, &input);
        assert_eq!(inspect.goes.aside, (ROOM[0], ROOM[1]));
        for wheel in [90.0, -90.0] {
            settle(&mut inspect, &Input { wheel, ..middle() });
            let goes = inspect.goes.closeness;
            assert!(goes == CLOSENESS.0 || goes == CLOSENESS.1);
        }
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
