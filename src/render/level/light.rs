//! Light worked out once, at the corners of tiles, as the PS1 did. Walls stop it. What changes with the
//! time of the day is only worked out as shares: see [`Baked`].

use std::sync::{PoisonError, RwLock};
use std::thread;

use backup_sim::level::cells::Cells;
use backup_sim::level::{BLOCK_SIZE, Block, Cell, Level};
use backup_sim::utils::vec3::Vec3;

use super::baked::{Baked, WAYS, way};
use super::daylight::Daylight;
use super::tops::Tops;
use crate::content::pack::{Air, Day, Skylight};

/// Light has no upper end, but textures at most double in brightness.
pub const SODIUM: [f32; 3] = [2.0, 1.25, 0.5];
pub const GREEN: [f32; 3] = [0.75, 1.7, 0.95];

/// The distance at which a lamp has half its strength, and where nothing is left of it, in
/// metres.
const HALF: f32 = 2.2;
const ENDS: f32 = 14.0;
/// How many threads look for what the lamps reach.
const THREADS: usize = 12;

/// Nothing that throws a shadow is further off than this, in metres.
const FAR: f32 = 26.0;

struct Lamp {
    position: Vec3,
    color: [f32; 3],
}

impl Lamp {
    /// Its light on a surface, if nothing is in between.
    fn at(&self, point: Vec3, normal: Vec3) -> [f32; 3] {
        let towards = self.position - point;
        let distance = towards.length();
        if distance >= ENDS {
            return [0.0; 3];
        }
        // Some light gets around, so what faces away is not flat black.
        let facing = towards.normalized().dot(normal).max(0.0) * 0.85 + 0.15;
        let left = 1.0 - (distance / ENDS) * (distance / ENDS);
        let strength = facing * left * 1.3 / (1.0 + (distance / HALF) * (distance / HALF));
        self.color.map(|channel| channel * strength)
    }
}

/// All the lamps in a level, and where each of them can be seen from.
pub struct Lights {
    lamps: Vec<Lamp>,
    /// For each cell of the level which of the lists after it has its lamps. The first is empty.
    which: Cells<u32>,
    seen: Vec<Vec<u16>>,
    level: Level,
    /// Above which height the way to the sky is free.
    tops: Tops,
    /// How much of the light outdoors gets into rooms, if there are any.
    daylight: Option<Daylight>,
    /// The ways to the sun and the moon that shadows are known for.
    ways: Option<[Vec3; WAYS]>,
    /// Whether the ground is dry, see [`Air::dry`].
    pub is_dry: bool,
    /// What it is like now.
    now: RwLock<Now>,
}

/// What comes from everywhere, where daylight gets to and where it does not, and from the sky.
struct Now {
    around: [f32; 3],
    inside: [f32; 3],
    shines: Option<Skylight>,
}

impl Now {
    fn of(air: &Air) -> Self {
        Self {
            around: air.light,
            inside: air.inside.map_or([0.0; 3], |inside| inside.light),
            shines: air.shines,
        }
    }
}

impl Lights {
    pub fn of(level: &Level, air: &Air) -> Self {
        let lamps = lamps(level);
        let day: Option<&Day> = air.day.as_ref().filter(|_| level.has_sky);
        // Most cubes of a large level are far from any lamp.
        let near = level.cubes().filter_map(|(low, end, _)| {
            let near = |lamp: &Lamp| away([low, end], lamp.position) < ENDS + BLOCK_SIZE;
            let near = (0u16..).zip(&lamps).filter(|(_, lamp)| near(lamp));
            let near: Vec<u16> = near.map(|(i, _)| i).collect();
            (!near.is_empty()).then_some((low, end, near))
        });
        let near: Vec<_> = near.collect();
        let mut lights = Self {
            lamps,
            which: Cells::filled(level.size(), 0),
            seen: vec![Vec::new()],
            level: level.clone(),
            tops: Tops::of(level),
            daylight: air.inside.map(|_| Daylight::of(level)),
            ways: day.map(|day| std::array::from_fn(|i| day.towards(way(i)))),
            is_dry: air.dry,
            now: RwLock::new(Now::of(air)),
        };
        let parts: Vec<_> = thread::scope(|scope| {
            let look = |near: &'_ [Near]| {
                let (near, lamps) = (near.to_vec(), &lights.lamps);
                scope.spawn(move || seen_from(level, lamps, &near))
            };
            let each = near.len().div_ceil(THREADS).max(1);
            let looking: Vec<_> = near.chunks(each).map(look).collect();
            let done = looking.into_iter().map(|one| one.join());
            done.flat_map(|part| part.unwrap_or_else(|why| std::panic::resume_unwind(why)))
                .collect()
        });
        for (cell, seen) in parts {
            // Those beside each other mostly see the same.
            if lights.seen.last() != Some(&seen) {
                lights.seen.push(seen);
            }
            lights.which.set(cell, lights.seen.len() as u32 - 1);
        }
        lights
    }

    /// From now on it is like this.
    pub fn become_(&self, air: &Air) {
        *self.now.write().unwrap_or_else(PoisonError::into_inner) = Now::of(air);
    }

    /// The light on a surface at `point` now.
    pub fn at(&self, point: Vec3, normal: Vec3) -> [f32; 3] {
        let now = self.now.read().unwrap_or_else(PoisonError::into_inner);
        let (lamps, day) = (self.lamps(point, normal), self.day(point));
        let open = self.open(normal);
        let shines = now.shines.filter(|_| self.ways.is_some());
        let strength = shines.map_or(0.0, |one| self.shone_on(point, normal, one.towards, true));
        let color = shines.map_or([0.0; 3], |one| one.color);
        std::array::from_fn(|i| {
            let around = now.inside[i] + (now.around[i] - now.inside[i]) * day;
            around * open + color[i] * strength + lamps[i]
        })
    }

    /// The light on a surface that stays where it is, at all times.
    pub fn baked(&self, point: Vec3, normal: Vec3) -> Baked {
        self.bake(point, normal, true)
    }

    /// The same as if nothing stood between it and the sky.
    pub fn without_shadows(&self, point: Vec3, normal: Vec3) -> Baked {
        self.bake(point, normal, false)
    }

    fn bake(&self, point: Vec3, normal: Vec3, has_shadows: bool) -> Baked {
        let (day, open) = (self.day(point), self.open(normal));
        let shone_on = |to: Vec3| self.shone_on(point, normal, to, has_shadows);
        Baked {
            lamps: self.lamps(point, normal),
            around: open * day,
            inside: open * (1.0 - day),
            shines: self.ways.map_or([0.0; WAYS], |ways| ways.map(shone_on)),
        }
    }

    /// There is more light above than below, if it comes from the sky.
    fn open(&self, normal: Vec3) -> f32 {
        match self.ways {
            Some(_) => 0.8 + 0.2 * normal.y,
            None => 1.0,
        }
    }

    /// How much of what shines from there is on a surface.
    fn shone_on(&self, point: Vec3, normal: Vec3, to: Vec3, has_shadows: bool) -> f32 {
        let facing = to.dot(normal);
        // What it lies on is no shadow.
        let start = point + normal * 0.06;
        let is_lit =
            facing > 0.0 && (!has_shadows || self.tops.is_open(&self.level, start, to, FAR));
        if is_lit { facing } else { 0.0 }
    }

    /// How much of the daylight there is at a place, from 0 to 1.
    pub fn day(&self, at: Vec3) -> f32 {
        self.daylight.as_ref().map_or(1.0, |day| day.at(at))
    }

    /// The part of it that comes from lamps. What each of the open cells around the point sees
    /// of them counts by how near it is, so that shadows have soft edges.
    fn lamps(&self, point: Vec3, normal: Vec3) -> [f32; 3] {
        let at = [0, 1, 2].map(|axis| point[axis] / BLOCK_SIZE - 0.5);
        let low = at.map(|n| n.floor() as i32);
        let (mut sum, mut share) = ([0.0; 3], 0.0);
        for corner in 0..8 {
            let away = [corner & 1, corner >> 1 & 1, corner >> 2];
            let cell: Cell = std::array::from_fn(|i| low[i] + away[i]);
            let near = |i: usize| 1.0 - (at[i] - cell[i] as f32).abs();
            let much = near(0) * near(1) * near(2);
            let which = self.which.get(cell).filter(|_| much > 0.0);
            let Some(which) = which.filter(|_| !self.level.block(cell).stops_sight()) else {
                continue;
            };
            share += much;
            for lamp in &self.seen[which as usize] {
                let light = self.lamps[usize::from(*lamp)].at(point, normal);
                sum = std::array::from_fn(|i| sum[i] + light[i] * much);
            }
        }
        sum.map(|channel| channel / f32::max(share, 1e-6))
    }
}

/// A cube of cells from the lowest to the end of it, and the lamps that may reach it.
type Near = (Cell, Cell, Vec<u16>);

/// How far a place is from a cube of cells.
fn away([low, end]: [Cell; 2], at: Vec3) -> f32 {
    let off = |i: usize| {
        let [low, end] = [low[i], end[i]].map(|n| n as f32 * BLOCK_SIZE);
        (low - at[i]).max(at[i] - end).max(0.0)
    };
    Vec3::new(off(0), off(1), off(2)).length()
}

/// The lamps that each cell of some cubes sees, for those that see any.
fn seen_from(level: &Level, lamps: &[Lamp], cubes: &[Near]) -> Vec<(Cell, Vec<u16>)> {
    let mut all = Vec::new();
    for (low, end, near) in cubes {
        let rows = (low[1]..end[1]).flat_map(|y| (low[2]..end[2]).map(move |z| (y, z)));
        for cell in rows.flat_map(|(y, z)| (low[0]..end[0]).map(move |x| [x, y, z])) {
            if level.block(cell).stops_sight() {
                continue;
            }
            let middle = middle(cell);
            let seen = near.iter().copied().filter(|lamp| {
                let lamp = &lamps[usize::from(*lamp)];
                (lamp.position - middle).length() < ENDS + BLOCK_SIZE
                    && level.is_open(middle, lamp.position)
            });
            let seen: Vec<u16> = seen.collect();
            if !seen.is_empty() {
                all.push((cell, seen));
            }
        }
    }
    all
}

fn middle([x, y, z]: Cell) -> Vec3 {
    Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * BLOCK_SIZE
}

/// The colour of the light of a block that shines.
fn color(block: Block) -> [f32; 3] {
    match block {
        Block::GreenLamp => GREEN,
        _ => SODIUM,
    }
}

/// Every group of blocks that touch and shine all the time is one lamp.
fn lamps(level: &Level) -> Vec<Lamp> {
    let lamps = level.lamps(Block::shines).into_iter();
    let lamp = |lamp: backup_sim::level::Lamp| {
        // A lamp of two blocks is an ordinary one.
        let much = lamp.blocks as f32 / 2.0;
        Lamp {
            position: lamp.at,
            color: color(lamp.block).map(|channel| channel * much),
        }
    };
    lamps.map(lamp).collect()
}

/// Where lamps are that only come on now and then.
pub fn dying(level: &Level) -> Vec<Vec3> {
    let lamps = level.lamps(|block| block == Block::DyingLamp);
    lamps.into_iter().map(|lamp| lamp.at).collect()
}

/// A brightness as a vertex colour, where 1.0 is half of the range.
pub fn to_color(brightness: f32) -> u8 {
    (brightness * 127.5).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

    /// 10 m by 4 m, a lamp at one end, and perhaps a wall across the middle.
    fn room(wall: bool) -> Level {
        let mut level = Level::filled([20, 8, 8], Block::Air);
        level.fill([4, 7, 4], [6, 8, 5], Block::SodiumLamp);
        if wall {
            level.fill([10, 0, 0], [11, 8, 8], Block::Concrete);
        }
        level
    }

    #[test]
    fn walls_stop_the_light() {
        let beyond = Vec3::new(7.0, 0.0, 2.25);
        let [open, _, _] = Lights::of(&room(false), &Air::default()).at(beyond, UP);
        assert!(open > Air::default().light[0] * 1.5, "{open}");
        assert_eq!(
            Lights::of(&room(true), &Air::default()).at(beyond, UP),
            Air::default().light
        );
    }

    #[test]
    fn it_is_brightest_under_the_lamp_and_changes_smoothly() {
        let lights = Lights::of(&room(true), &Air::default());
        let at = |i: i32| lights.at(Vec3::new(0.05 * i as f32, 0.0, 2.25), UP)[0];
        let brightest = (1..98).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap();
        assert!((48..=52).contains(&brightest), "{brightest}");
        assert!((1..97).all(|i| (at(i + 1) - at(i)).abs() < 0.04));
    }

    #[test]
    fn a_lamp_is_all_of_its_blocks() {
        let mut level = room(false);
        assert_eq!(lamps(&level).len(), 1);
        assert!((lamps(&level)[0].position - Vec3::new(2.5, 3.25, 2.25)).length() < 1e-5);
        level.fill([12, 7, 4], [14, 8, 6], Block::DyingLamp);
        assert_eq!((lamps(&level).len(), dying(&level).len()), (1, 1));
    }
}
