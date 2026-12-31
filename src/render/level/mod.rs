//! A level as meshes: some for each chunk, by material.

mod baked;
mod cars;
mod daylight;
mod light;
mod marks;
mod material;
mod meshes;
mod outdoors;
mod shown;
mod tops;

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use anyhow::{Context, Result};
use backup_sim::level::cells::CUBE;
use backup_sim::level::{BLOCK_SIZE, Car, Cell, Level};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager};

use baked::Baked;
pub use light::{Lights, SODIUM, to_color};
pub use marks::{Marks, soil};
use material::Material;
use meshes::{Meshes, tiles};
use outdoors::land::{self, Near};
pub use outdoors::{Sky, lift, lift_by, lifts, sheet};
use shown::Chunk;
pub use shown::{Shown, Sight};

use super::shaders::WorldShader;
use super::textures;
use super::voxel::{Corner, Tile, node};

/// The edge of a chunk, in blocks. Small enough to leave many out, and large enough for few
/// meshes.
const CHUNK: i32 = 16;
/// In a level that is longer than so many blocks one sees so many of them that they are as wide as
/// the squares of its ground, and as high as all of it.
const LARGE: i32 = 300;
const THREADS: usize = 12;

/// How many parts of a large level each thread has ready at most before they are taken. All of them at once
/// would take as much memory again as those that are drawn, and hardly any of that is given back later.
const AHEAD: usize = 4;

/// A level as it is worked out, which any thread can do. It is then added a chunk at a time, so
/// that something can be drawn meanwhile.
pub struct Building {
    /// Those that are still worked out, and those that come after them.
    making: Making,
    parts: VecDeque<Meshes>,
    /// The numbers of the next chunk and mesh, and how many of the last parts are cars.
    chunk: usize,
    mesh: usize,
    cars: usize,
    is_dry: bool,
    lamps: Vec<Vec3>,
    /// The squares of a large level as they are seen from afar, which come first, and those where
    /// one begins as they are.
    squares: Vec<[i32; 2]>,
    near: Vec<([i32; 2], Meshes)>,
}

/// One part of a level, by its lowest corner.
#[derive(Clone, Copy)]
enum Part {
    /// A square of a large one as it is seen from afar.
    Far([i32; 2]),
    Chunk(Cell),
}

impl Part {
    fn make(self, level: &Level, lights: &Lights) -> Meshes {
        match self {
            Self::Far(square) => {
                let mut meshes = Meshes::default();
                land::far::add(&mut meshes, level, lights, square);
                meshes.joined()
            }
            Self::Chunk(low) => chunk(level, lights, low),
        }
    }
}

/// Parts that several threads work out, a few ahead of whoever takes them. They come in order.
#[derive(Default)]
struct Making {
    from: Vec<Receiver<Meshes>>,
    taken: usize,
    left: usize,
    /// The next one, if it is there already.
    next: Option<Meshes>,
}

impl Making {
    fn new(parts: Vec<Part>, level: &Arc<Level>, lights: &Arc<Lights>) -> Result<Self> {
        let left = parts.len();
        let threads = THREADS.min(left);
        let parts = Arc::new(parts);
        let thread = |i: usize| -> Result<_> {
            let (done, from) = mpsc::sync_channel(AHEAD);
            let (parts, level, lights) = (parts.clone(), level.clone(), lights.clone());
            // Those beside each other take about as long, so every thread gets some from everywhere.
            let work = move || {
                for part in parts.iter().skip(i).step_by(threads) {
                    if done.send(part.make(&level, &lights)).is_err() {
                        return;
                    }
                }
            };
            let named = thread::Builder::new().name("building".into());
            named
                .spawn(work)
                .context("no thread for a part of the level")?;
            Ok(from)
        };
        Ok(Self {
            from: (0..threads).map(thread).collect::<Result<_>>()?,
            taken: 0,
            left,
            next: None,
        })
    }

    /// Whether nobody has to wait for the next one.
    fn is_ready(&mut self) -> bool {
        if self.left > 0 && self.next.is_none() {
            match self.from[self.taken % self.from.len()].try_recv() {
                Ok(next) => self.next = Some(next),
                Err(TryRecvError::Empty) => return false,
                // That is said when it is taken.
                Err(TryRecvError::Disconnected) => {}
            }
        }
        true
    }

    fn take(&mut self) -> Result<Meshes> {
        let next = match self.next.take() {
            Some(next) => next,
            None => self.from[self.taken % self.from.len()]
                .recv()
                .context("a part of the level could not be made")?,
        };
        self.taken += 1;
        self.left -= 1;
        Ok(next)
    }
}

impl Building {
    /// The parts are still worked out when this is done.
    pub fn new(level: &Arc<Level>, lights: &Arc<Lights>) -> Result<Self> {
        let (mut squares, mut near) = (Vec::new(), Vec::new());
        if is_large(level) {
            squares = land::squares(level);
            let first = land::near::first(level, level.spawn);
            let made = each(&first, |square| land::near::square(level, lights, square));
            near = first.into_iter().zip(made).collect();
        }
        let far = squares.iter().map(|square| Part::Far(*square));
        let parts = far.chain(chunks(level).map(Part::Chunk)).collect();
        let making = Making::new(parts, level, lights)?;
        Ok(Self {
            making,
            squares,
            near,
            ..Self::at_once(level, lights, Vec::new())?
        })
    }

    /// With these parts, and all that is around them.
    fn at_once(level: &Level, lights: &Lights, parts: Vec<Meshes>) -> Result<Self> {
        let mut parts = VecDeque::from(parts);
        parts.extend(outdoors::beyond(level, lights));
        parts.extend(outdoors::around(level, lights));
        let cars = cars::all(level, lights)?;
        Ok(Self {
            making: Making::default(),
            chunk: 0,
            mesh: 0,
            cars: cars.len(),
            is_dry: lights.is_dry,
            lamps: light::dying(level),
            squares: Vec::new(),
            near: Vec::new(),
            parts: parts.into_iter().chain(cars).collect(),
        })
    }

    /// Let the ground around whoever looks be drawn as it is from now on, in a large level. All parts
    /// have to be added before that.
    pub fn follow(
        &mut self,
        name: &str,
        shown: &mut Shown,
        (level, lights): (&Level, &Arc<Lights>),
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<()> {
        if self.squares.is_empty() {
            return Ok(());
        }
        let level = Arc::new(level.clone());
        let mut near = Near::new(name, level, lights.clone(), camera, shader, manager)?;
        for (square, meshes) in self.near.drain(..) {
            near.put(square, meshes, manager)?;
        }
        shown.land = Some((near, std::mem::take(&mut self.squares)));
        shown.leave_out_what_is_near();
        Ok(())
    }

    /// How many chunks are left.
    pub fn left(&self) -> usize {
        self.making.left + self.parts.len()
    }

    /// Whether the next one is there. Otherwise [`Self::add_next`] waits for it.
    pub fn is_ready(&mut self) -> bool {
        self.making.is_ready()
    }

    /// Nothing of it yet.
    pub fn shown(&self) -> Shown {
        Shown {
            lamps: self.lamps.clone(),
            ..Shown::default()
        }
    }

    /// Add the next chunk to `camera`. All that is there is drawn until [`Shown::see`] is told
    /// otherwise.
    ///
    /// A level of the same `name` that was shown before must be gone: this takes the place of
    /// its meshes. With a name for every raid, those of all raids would be kept.
    pub fn add_next(
        &mut self,
        name: &str,
        shown: &mut Shown,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<()> {
        // Cars come last.
        let car = self.cars.checked_sub(self.left());
        let mut meshes = match self.making.left {
            0 => self.parts.pop_front().unwrap_or_default(),
            _ => self.making.take()?,
        };
        // What is far away has a place in that order, whatever there is.
        if meshes.0.is_empty() && self.chunk >= self.squares.len() {
            return Ok(());
        }
        self.chunk += 1;
        let [low, high] = meshes.bounds().map(|[x, y, z]| Vec3::new(x, y, z));
        let mut nodes = Vec::new();
        for (material, arrays) in std::mem::take(&mut meshes.0) {
            let arrays = match material {
                Material::Water => arrays.flowing(),
                _ => arrays,
            };
            let name = format!("{name} {}", self.mesh);
            self.mesh += 1;
            // The corners are already where they belong in the world. Moving the node
            // instead would round differently in each chunk, and open cracks between.
            let node = node(&name, arrays.upload()?, manager)?;
            if let Some(texture) = material.texture(self.is_dry) {
                textures::load(manager, texture)?;
                node.set_texture(manager, texture)?;
            }
            node.set_shader(&shader.shader);
            camera.add(&node);
            if material == Material::DyingLamp {
                shown.dying.push(node.clone());
            }
            if material == Material::Pane {
                node.set_tint(shown::DARK);
                shown.panes.extend(car.map(|car| (car, node.clone())));
            }
            nodes.push(node);
        }
        shown.chunks.push(Chunk {
            nodes,
            middle: low.lerp(high, 0.5),
            reach: (high - low).length() / 2.0,
            is_shown: true,
            is_near: false,
        });
        Ok(())
    }
}

/// The same at once, for a level that is small.
pub fn show(
    name: &str,
    level: &Level,
    lights: &Lights,
    camera: &Camera3D,
    shader: &WorldShader,
    manager: &Manager,
) -> Result<Shown> {
    let mut building = Building::at_once(level, lights, all(level, lights))?;
    let mut shown = building.shown();
    while building.left() > 0 {
        building.add_next(name, &mut shown, camera, shader, manager)?;
    }
    Ok(shown)
}

fn is_large(level: &Level) -> bool {
    // Underground there are walls all around instead.
    level.has_sky && level.size()[0].max(level.size()[2]) > LARGE
}

/// How large the chunks of a level are.
fn chunk_of(level: &Level) -> Cell {
    match is_large(level) {
        true => [land::SQUARE, level.size()[1], land::SQUARE],
        false => [CHUNK; 3],
    }
}

fn chunks(level: &Level) -> impl Iterator<Item = Cell> + use<> {
    let (size, long) = (level.size(), chunk_of(level));
    let steps = move |axis: usize| (0..size[axis]).step_by(long[axis] as usize);
    steps(0).flat_map(move |x| steps(1).flat_map(move |y| steps(2).map(move |z| [x, y, z])))
}

/// Work something out for each of these. Several threads do that, and it comes back in order.
fn each<A: Copy + Sync, B: Send>(of: &[A], work: impl Fn(A) -> B + Sync) -> Vec<B> {
    let work = &work;
    // Those beside each other take about as long, so every thread gets some from everywhere.
    let threads = THREADS.min(of.len()).max(1);
    let mut parts: Vec<_> = thread::scope(|scope| {
        let some = |i: usize| of.iter().skip(i).step_by(threads);
        let working: Vec<_> = (0..threads)
            .map(|i| scope.spawn(move || some(i).map(|one| work(*one)).collect::<Vec<B>>()))
            .collect();
        let done = working.into_iter().map(|one| one.join());
        // A panic there is one here too.
        done.map(|part| part.unwrap_or_else(|why| std::panic::resume_unwind(why)))
            .map(Vec::into_iter)
            .collect()
    });
    let turns = (0..of.len()).map(|i| i % threads);
    turns.filter_map(|turn| parts[turn].next()).collect()
}

/// The meshes of all chunks that have any.
fn all(level: &Level, lights: &Lights) -> Vec<Meshes> {
    let corners: Vec<Cell> = chunks(level).collect();
    let mut all = each(&corners, |low| chunk(level, lights, low));
    all.retain(|meshes| !meshes.0.is_empty());
    all
}

/// How high the lowest and the highest of the blocks in a chunk are that are drawn as such.
fn rows(level: &Level, low: Cell, end: Cell) -> Option<[i32; 2]> {
    let steps = |axis: usize| (low[axis]..end[axis]).step_by(CUBE as usize);
    let cubes = steps(1).flat_map(|y| steps(2).flat_map(move |z| steps(0).map(move |x| [x, y, z])));
    let is_drawn = |block| Material::of(block).is_some();
    let full = cubes.filter(|corner| match level.same(*corner) {
        Some(block) => is_drawn(block),
        None => (0..CUBE * CUBE * CUBE).any(|i| {
            let [x, y, z] = [i % CUBE, i / CUBE % CUBE, i / CUBE / CUBE];
            is_drawn(level.block([corner[0] + x, corner[1] + y, corner[2] + z]))
        }),
    });
    let ends = full.map(|corner| [corner[1], (corner[1] + CUBE).min(end[1])]);
    ends.reduce(|all, one| [all[0].min(one[0]), all[1].max(one[1])])
}

/// The light at each corner and normal so far, as mostly four tiles share one.
type Lit = HashMap<(Cell, Cell), Baked>;

fn chunk(level: &Level, lights: &Lights, low: Cell) -> Meshes {
    let long = chunk_of(level);
    let mut high: Cell =
        std::array::from_fn(|axis| (low[axis] + long[axis]).min(level.size()[axis]));
    let mut meshes = Meshes::default();
    let mut lit = Lit::new();
    let cars = cars::near(level, low, high);
    let mut from = low;
    if is_large(level) {
        // Most of it is only air, and ground that is drawn by something else.
        [from[1], high[1]] = rows(level, low, high).unwrap_or([0; 2]);
    }
    for tile in tiles(from, high, |cell| Material::of(level.block(cell))) {
        push(&mut meshes, &tile, &cars, lights, &mut lit);
    }
    // Earth and sand can be indoors, too.
    if low[1] == 0 {
        outdoors::add(&mut meshes, level, lights, [low[0], low[2]]);
    }
    meshes.joined()
}

fn push(meshes: &mut Meshes, tile: &Tile<Material>, cars: &[Car], lights: &Lights, lit: &mut Lit) {
    let normal = tile.normal.map(|n| n as f32);
    let corners = tile
        .corners
        .map(|corner| corner.map(|n| n as f32 * BLOCK_SIZE));
    let under = corners.map(|at| match tile.normal {
        [0, 1, 0] => cars::shade(cars, at),
        _ => 1.0,
    });
    let colors: [Corner; 4] = std::array::from_fn(|i| {
        if let Some(glow) = tile.material.glow() {
            return glow.into();
        }
        let [x, y, z] = corners[i];
        let [nx, ny, nz] = normal;
        let known = lit.entry((tile.corners[i], tile.normal));
        let light =
            known.or_insert_with(|| lights.baked(Vec3::new(x, y, z), Vec3::new(nx, ny, nz)));
        let open = [0.45, 0.65, 0.85, 1.0][usize::from(tile.openness[i])];
        light.times(open * under[i]).into()
    });
    let uv = corners.map(|corner| tile.material.texcoord(corner, tile.normal));
    meshes.push(tile.material, tile, corners, uv, colors);
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Block;
    use backup_sim::level::rooms::{factory, test_room};

    use super::*;
    use crate::content::pack::Air;

    #[test]
    fn chunks_hold_every_tile_once() {
        let level = test_room(1);
        let whole = tiles([0; 3], level.size(), |c| Material::of(level.block(c)));
        let lights = Lights::of(&level, &Air::default());
        let parts: usize = chunks(&level)
            .flat_map(|corner| chunk(&level, &lights, corner).0)
            .map(|(_, arrays)| arrays.indices.len() / 6)
            .sum();
        assert_eq!(parts, whole.len());
    }

    #[test]
    fn parts_that_are_made_ahead_are_the_same_in_the_same_order() {
        let level = Arc::new(factory(1));
        let lights = Arc::new(Lights::of(&level, &Air::default()));
        let parts = chunks(&level).map(Part::Chunk).collect();
        let mut making = Making::new(parts, &level, &lights).unwrap();
        let mut made = Vec::new();
        while making.left > 0 {
            // However often somebody asks, none is lost.
            for _ in 0..3 {
                making.is_ready();
            }
            made.push(making.take().unwrap());
        }
        assert!(making.is_ready());
        made.retain(|meshes| !meshes.0.is_empty());
        let at_once = all(&level, &lights);
        assert_eq!(made.len(), at_once.len());
        assert!(
            made.iter()
                .zip(&at_once)
                .all(|(one, other)| one.0 == other.0)
        );
    }

    /// More than one mesh can hold.
    #[test]
    fn a_full_mesh_is_followed_by_another() {
        let mut level = Level::filled([32, 32, 32], Block::Air);
        for (x, y) in (0..32).flat_map(|x| (0..32).map(move |y| (x, y))) {
            for z in (0..32).filter(|z| (x + y + z) % 2 == 0) {
                level.set([x, y, z], Block::Crate);
            }
        }
        let lights = Lights::of(&Level::filled([32, 32, 32], Block::Air), &Air::default());
        let (mut meshes, mut lit) = (Meshes::default(), Lit::new());
        for tile in tiles([0; 3], [32; 3], |c| Material::of(level.block(c))) {
            push(&mut meshes, &tile, &[], &lights, &mut lit);
        }
        assert_eq!(meshes.0.len(), 6);
        assert!(
            meshes
                .0
                .iter()
                .all(|(_, one)| one.vertices.len() <= 3 << 16)
        );
    }

    /// The floor under a grating can be seen, and so can the wall behind a rail.
    #[test]
    fn what_is_behind_holes_is_drawn() {
        let mut level = Level::filled([3, 3, 3], Block::Air);
        level.set([1, 0, 1], Block::Concrete);
        level.set([1, 1, 1], Block::Grating);
        let tiles = tiles([0; 3], [3; 3], |c| Material::of(level.block(c)));
        let of = |one| tiles.iter().filter(|tile| tile.material == one).count();
        assert_eq!((of(Material::Concrete), of(Material::Grating)), (5, 5));
    }

    #[test]
    fn the_factory_is_not_too_much_to_draw() {
        let level = factory(1);
        let lights = Lights::of(&level, &Air::default());
        let chunks: Vec<_> = chunks(&level)
            .map(|low| chunk(&level, &lights, low))
            .collect();
        let meshes: usize = chunks.iter().map(|chunk| chunk.0.len()).sum();
        let tiles: usize = chunks
            .iter()
            .flat_map(|chunk| &chunk.0)
            .map(|(_, a)| a.indices.len() / 6)
            .sum();
        assert!(
            meshes < 700 && tiles < 60_000,
            "{meshes} meshes, {tiles} tiles"
        );
    }
}
