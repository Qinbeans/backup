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
use std::thread;

use anyhow::Result;
use backup_sim::level::{BLOCK_SIZE, Car, Cell, Level};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager};

pub use light::{Lights, SODIUM, to_color};
pub use marks::Marks;
use material::Material;
use meshes::{Meshes, tiles};
pub use outdoors::Sky;
use shown::Chunk;
pub use shown::{Shown, Sight};

use super::shaders::WorldShader;
use super::textures;
use super::voxel::{Tile, node};

/// The edge of a chunk, in blocks. Small enough to leave many out, and large enough for few
/// meshes.
const CHUNK: i32 = 16;
/// The same for a level that is longer than so many blocks: from afar one sees so many of them.
const LARGE_CHUNK: i32 = 32;
const LARGE: i32 = 300;
const THREADS: usize = 8;

/// A level as it is worked out, which any thread can do. It is then added a chunk at a time, so
/// that something can be drawn meanwhile.
pub struct Building {
    parts: VecDeque<Meshes>,
    /// The numbers of the next chunk and mesh, and of the first car.
    chunk: usize,
    mesh: usize,
    first_car: usize,
    lamps: Vec<Vec3>,
}

impl Building {
    pub fn new(level: &Level, lights: &Lights) -> Result<Self> {
        let mut parts: VecDeque<_> = all(level, lights).into_iter().map(|(_, one)| one).collect();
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
        })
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

fn chunk_of(size: Cell) -> i32 {
    match size[0].max(size[2]) > LARGE {
        true => LARGE_CHUNK,
        false => CHUNK,
    }
}

fn chunks(size: Cell) -> impl Iterator<Item = Cell> {
    let steps = move |axis: usize| (0..size[axis]).step_by(chunk_of(size) as usize);
    steps(0).flat_map(move |x| steps(1).flat_map(move |y| steps(2).map(move |z| [x, y, z])))
}

/// The meshes of all chunks that have any. Several threads work them out.
fn all(level: &Level, lights: &Lights) -> Vec<(Cell, Meshes)> {
    let corners: Vec<Cell> = chunks(level.size()).collect();
    let each = corners.len().div_ceil(THREADS).max(1);
    let mut all: Vec<_> = thread::scope(|scope| {
        let work = |corners: &'_ [Cell]| {
            let corners = corners.to_vec();
            scope.spawn(move || {
                let made = corners
                    .into_iter()
                    .map(|low| (low, chunk(level, lights, low)));
                made.collect::<Vec<_>>()
            })
        };
        let working: Vec<_> = corners.chunks(each).map(work).collect();
        let done = working.into_iter().map(|one| one.join());
        // A panic there is one here too.
        done.flat_map(|part| part.unwrap_or_else(|why| std::panic::resume_unwind(why)))
            .collect()
    });
    all.retain(|(_, meshes)| !meshes.0.is_empty());
    all
}
/// The light at each corner and normal so far, as mostly four tiles share one.
type Lit = HashMap<(Cell, Cell), [f32; 3]>;

fn chunk(level: &Level, lights: &Lights, low: Cell) -> Meshes {
    let long = chunk_of(level.size());
    let high = std::array::from_fn(|axis| (low[axis] + long).min(level.size()[axis]));
    let mut meshes = Meshes::default();
    let mut lit = Lit::new();
    let cars = cars::near(level, low, high);
    for tile in tiles(low, high, |cell| Material::of(level.block(cell))) {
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
