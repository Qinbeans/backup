//! A level as meshes: some for each chunk, by material.

mod cars;
mod daylight;
mod light;
mod marks;
mod material;
mod meshes;
mod outdoors;
mod shown;

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::thread;

use anyhow::Result;
use backup_sim::level::cells::CUBE;
use backup_sim::level::{BLOCK_SIZE, Car, Cell, Level};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager};

pub use light::{Lights, SODIUM, to_color};
pub use marks::Marks;
use material::Material;
use meshes::{Meshes, tiles};
pub use outdoors::Sky;
use outdoors::land::{self, Near};
use shown::Chunk;
pub use shown::{Shown, Sight};

use super::shaders::WorldShader;
use super::textures;
use super::voxel::{Tile, node};

/// The edge of a chunk, in blocks. Small enough to leave many out, and large enough for few
/// meshes.
const CHUNK: i32 = 16;
/// In a level that is longer than so many blocks one sees so many of them that they are as wide as
/// the squares of its ground, and as high as all of it.
const LARGE: i32 = 300;
const THREADS: usize = 12;

/// A level as it is worked out, which any thread can do. It is then added a chunk at a time, so
/// that something can be drawn meanwhile.
pub struct Building {
    parts: VecDeque<Meshes>,
    /// The numbers of the next chunk and mesh, and of the first car.
    chunk: usize,
    mesh: usize,
    first_car: usize,
    lamps: Vec<Vec3>,
    /// The squares of a large level as they are seen from afar, which come first, and those where
    /// one begins as they are.
    squares: Vec<[i32; 2]>,
    near: Vec<([i32; 2], Meshes)>,
}

impl Building {
    pub fn new(level: &Level, lights: &Lights) -> Result<Self> {
        let (mut squares, mut near) = (Vec::new(), Vec::new());
        let mut parts = VecDeque::new();
        if is_large(level.size()) {
            squares = land::squares(level);
            parts.extend(each(&squares, |square| {
                let mut meshes = Meshes::default();
                land::far::add(&mut meshes, level, lights, square);
                meshes
            }));
            let first = land::near::first(level, level.spawn);
            let made = each(&first, |square| land::near::square(level, lights, square));
            near = first.into_iter().zip(made).collect();
        }
        parts.extend(all(level, lights));
        parts.extend(outdoors::beyond(level, lights));
        parts.extend(outdoors::around(level, lights));
        let first_car = parts.len();
        parts.extend(cars::all(level, lights)?);
        Ok(Self {
            parts,
            chunk: 0,
            mesh: 0,
            first_car,
            lamps: light::dying(level),
            squares,
            near,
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
        self.parts.len()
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
        let Some(mut meshes) = self.parts.pop_front() else {
            return Ok(());
        };
        let i = self.chunk;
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
            if let Some(texture) = material.texture() {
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
                shown.panes.push((i - self.first_car, node.clone()));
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
    let mut building = Building::new(level, lights)?;
    let mut shown = building.shown();
    while building.left() > 0 {
        building.add_next(name, &mut shown, camera, shader, manager)?;
    }
    Ok(shown)
}

fn is_large(size: Cell) -> bool {
    size[0].max(size[2]) > LARGE
}

/// How large the chunks of a level of this size are.
fn chunk_of(size: Cell) -> Cell {
    match is_large(size) {
        true => [land::SQUARE, size[1], land::SQUARE],
        false => [CHUNK; 3],
    }
}

fn chunks(size: Cell) -> impl Iterator<Item = Cell> {
    let steps = move |axis: usize| (0..size[axis]).step_by(chunk_of(size)[axis] as usize);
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
    let corners: Vec<Cell> = chunks(level.size()).collect();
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
type Lit = HashMap<(Cell, Cell), [f32; 3]>;

fn chunk(level: &Level, lights: &Lights, low: Cell) -> Meshes {
    let long = chunk_of(level.size());
    let mut high: Cell =
        std::array::from_fn(|axis| (low[axis] + long[axis]).min(level.size()[axis]));
    let mut meshes = Meshes::default();
    let mut lit = Lit::new();
    let cars = cars::near(level, low, high);
    let mut from = low;
    if is_large(level.size()) {
        // Most of it is only air, and ground that is drawn by something else.
        [from[1], high[1]] = rows(level, low, high).unwrap_or([0; 2]);
    }
    for tile in tiles(from, high, |cell| Material::of(level.block(cell))) {
        push(&mut meshes, &tile, &cars, lights, &mut lit);
    }
    if level.has_sky && low[1] == 0 {
        outdoors::add(&mut meshes, level, lights, [low[0], low[2]]);
    }
    meshes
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
    let colors = std::array::from_fn(|i| {
        if let Some(glow) = tile.material.glow() {
            return glow;
        }
        let [x, y, z] = corners[i];
        let [nx, ny, nz] = normal;
        let known = lit.entry((tile.corners[i], tile.normal));
        let light = known.or_insert_with(|| lights.at(Vec3::new(x, y, z), Vec3::new(nx, ny, nz)));
        let open = [0.45, 0.65, 0.85, 1.0][usize::from(tile.openness[i])];
        light.map(|channel| to_color(channel * open * under[i]))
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
        let parts: usize = chunks(level.size())
            .flat_map(|corner| chunk(&level, &lights, corner).0)
            .map(|(_, arrays)| arrays.indices.len() / 6)
            .sum();
        assert_eq!(parts, whole.len());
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
        let chunks: Vec<_> = chunks(level.size())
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

#[cfg(test)]
mod counting {
    use super::*;
    /// How much there is to draw, to look at by hand.
    #[test]
    #[ignore = "it only prints"]
    fn what_is_there_to_draw() {
        for (name, level) in [
            ("dam", backup_sim::level::rooms::dam(3)),
            ("moor", backup_sim::level::rooms::moor(3)),
        ] {
            let since = std::time::Instant::now();
            let air = &crate::content::maps::open()
                .unwrap()
                .iter()
                .find(|m| m.id == name)
                .unwrap()
                .air;
            let lights = Lights::of(&level, air);
            println!("{name}: lights {:?}", since.elapsed());
            let since = std::time::Instant::now();
            let b = Building::new(&level, &lights).unwrap();
            println!("building {:?}", since.elapsed());
            let count = |parts: &mut dyn Iterator<Item = &Meshes>| {
                let (mut p, mut m, mut v, mut i) = (0, 0, 0, 0);
                for one in parts {
                    p += 1;
                    for (_, a) in &one.0 {
                        m += 1;
                        v += a.vertices.len() / 3;
                        i += a.indices.len() / 3;
                    }
                }
                format!("{p} parts, {m} meshes, {v} corners, {i} triangles")
            };
            let n = b.squares.len();
            println!("far: {}", count(&mut b.parts.iter().take(n)));
            println!("else: {}", count(&mut b.parts.iter().skip(n)));
            println!("near: {}", count(&mut b.near.iter().map(|(_, m)| m)));
            println!(
                "most in one near square: {:?}",
                b.near.iter().map(|(_, m)| m.0.len()).max()
            );
            let mut by: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
            for one in b.parts.iter() {
                for (k, a) in &one.0 {
                    let e = by.entry(format!("{k:?}")).or_default();
                    e.0 += 1;
                    e.1 += a.indices.len() / 3;
                }
            }
            println!("{by:?}");
        }
    }
}
