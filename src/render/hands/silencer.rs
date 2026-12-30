//! A silencer glows after many quick shots, most in its middle and least at its front. It is drawn in
//! slices, as each has a colour of its own.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::VOXEL;
use crate::content::kit;
use crate::content::models::{Placed, Shape};
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Model;

/// How hot each slice gets, from the barrel to the front.
const SLICES: [f32; 6] = [0.8, 1.0, 1.0, 0.86, 0.66, 0.42];
/// Dull and dark, then brighter: what is added to its own colour.
const GLOWS: [[f32; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [96.0, 10.0, 4.0],
    [186.0, 30.0, 8.0],
    [250.0, 74.0, 20.0],
];
/// Less than this is not seen, and it is drawn like the rest of the gun.
const LEAST: f32 = 0.02;
/// A little less than all says that it shines by itself, see `world.frag`.
const SHINES: u8 = 250;
/// What makes this much less noise is a silencer.
const QUIET: f32 = 0.6;
/// On a friend's gun it lies over their own one.
const OVER: f32 = 1.04;

struct Slice {
    mesh: Mesh3D,
    /// Its middle, in metres from the grip.
    middle: Vec3,
    gets: f32,
    /// What it looks like without any glow, on average.
    own: [f32; 3],
}

pub struct Silencer {
    /// Which piece of the gun it is.
    pub piece: usize,
    slices: Vec<Slice>,
}

/// Which piece of a gun is its silencer.
pub fn piece(gun: &kit::Gun, shape: &Shape) -> Result<Option<usize>> {
    let items = gun.items()?;
    let fitted = gun.fitted.iter().filter(|(place, _)| {
        let item = items.iter().find(|(own, _)| own == place);
        item.is_some_and(|(_, item)| item.changes.loud < QUIET)
    });
    // A piece is called like its place on the gun, or like what is there.
    let names: Vec<&str> = fitted
        .flat_map(|(place, item)| [place.as_str(), item])
        .collect();
    Ok(shape.pieces.iter().position(|piece| {
        let is_one = piece.name == "silencer" || names.contains(&piece.name.as_str());
        is_one && piece.model.size() != [0; 3]
    }))
}

/// The voxels from one place along it to another.
fn cut(model: &Model, from: i32, to: i32) -> Model {
    let size = model.size();
    let mut slice = Model::empty(size);
    for z in from..to {
        for (x, y) in (0..size[0]).flat_map(|x| (0..size[1]).map(move |y| (x, y))) {
            if let Some(shade) = model.at([x, y, z]) {
                slice.paint([x, y, z], shade);
            }
        }
    }
    slice
}

fn average(model: &Model) -> Option<[f32; 3]> {
    let shades = model.shades();
    let count = shades.len() as f32;
    let sum = |i: usize| shades.iter().map(|shade| f32::from(shade[i])).sum::<f32>();
    (count > 0.0).then(|| std::array::from_fn(|i| sum(i) / count))
}

/// The colour of a slice that glows so much, from 0 to 1.
fn glowing(own: [f32; 3], light: Color, much: f32) -> Color {
    let at = much * (GLOWS.len() - 1) as f32;
    let (first, part) = ((at as usize).min(GLOWS.len() - 2), at.fract());
    let part = if at >= (GLOWS.len() - 1) as f32 {
        1.0
    } else {
        part
    };
    let light = [light.r, light.g, light.b];
    let [r, g, b] = std::array::from_fn(|i| {
        let adds = GLOWS[first][i] + (GLOWS[first + 1][i] - GLOWS[first][i]) * part;
        // Half is neutral for the light, and for what shines by itself.
        // The brighter it glows, the less is seen of its own colour.
        let lit = own[i] * f32::from(light[i]) / 127.5 * (1.0 - 0.8 * much);
        ((lit + adds) / 1.3).min(255.0) as u8
    });
    Color::new(r, g, b, SHINES)
}

impl Silencer {
    /// None if the gun has none. `name` tells it from others.
    pub fn new(
        name: &str,
        gun: &kit::Gun,
        shape: &Shape,
        (camera, shader, manager): (&Camera3D, &WorldShader, &Manager),
    ) -> Result<Option<Self>> {
        let Some(piece) = piece(gun, shape)? else {
            return Ok(None);
        };
        let grip = shape.point("grip").unwrap_or_default();
        let own = &shape.pieces[piece];
        let size = own.model.size();
        let count = SLICES.len() as i32;
        let mut slices = Vec::new();
        for (i, gets) in (0..count).zip(SLICES) {
            // The front has the lowest numbers.
            let (from, to) = (count - 1 - i, count - i);
            let (from, to) = (size[2] * from / count, size[2] * to / count);
            let model = cut(&own.model, from, to);
            let Some(average) = average(&model) else {
                continue;
            };
            let middle = [size[0], size[1], from + to].map(|n| n as f32 / 2.0);
            let from_grip = |i: usize| (middle[i] + own.at[i] as f32 - grip[i]) * VOXEL;
            for (part, arrays) in model.whole(VOXEL, middle).iter().enumerate() {
                let name = format!("silencer {i} {part} of {name}");
                let mesh = crate::render::voxel::node(&name, arrays.upload()?, manager)?;
                mesh.set_shader(&shader.shader);
                mesh.set_active(false);
                camera.add(&mesh);
                slices.push(Slice {
                    mesh,
                    middle: Vec3::new(from_grip(0), from_grip(1), from_grip(2)),
                    gets,
                    own: average,
                });
            }
        }
        Ok(Some(Self { piece, slices }))
    }

    /// `at` is where the piece is, from the grip. `red` is how much it glows, from 0 to 1.
    pub fn show(&self, at: Placed, red: f32, light: Color) {
        self.put(at, red, light, 1.0);
    }

    /// The same over one that is drawn already, and only while it glows.
    pub fn show_over(&self, at: Placed, red: f32, light: Color) {
        if red < LEAST {
            return self.hide();
        }
        self.put(at, red, light, OVER);
    }

    fn put(&self, at: Placed, red: f32, light: Color, scale: f32) {
        let [x, y, z] = at.turn.euler();
        for slice in &self.slices {
            let much = (red * slice.gets).min(1.0);
            let color = match much < LEAST {
                true => light,
                false => glowing(slice.own, light, much),
            };
            slice.mesh.set_position(vector(at.put(slice.middle)));
            slice.mesh.set_euler(x, y, z);
            slice.mesh.set_scale(vector(Vec3::new(scale, scale, scale)));
            slice.mesh.set_tint(color);
            slice.mesh.set_active(true);
        }
    }

    pub fn hide(&self) {
        for slice in &self.slices {
            slice.mesh.set_active(false);
        }
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Mesh3D> {
        self.slices.iter().map(|slice| &slice.mesh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_glows_red_and_the_front_least() {
        let light = Color::rgb(127, 127, 127);
        let own = [40.0, 41.0, 42.0];
        let at = |much| glowing(own, light, much);
        assert!(at(0.05).r < at(0.5).r && at(0.5).r < at(1.0).r);
        assert!(at(0.5).r > 3 * at(0.5).b, "it is red");
        assert!(SLICES[5] < SLICES[1] && SLICES[0] < SLICES[1]);
        // In the dark only what glows is seen.
        let dark = glowing(own, Color::rgb(4, 4, 4), 0.5);
        assert!(dark.r > 60 && dark.g < 30, "{dark:?}");
    }

    #[test]
    fn silencers_are_found_and_nothing_is_lost_where_they_are_cut() {
        for (gun, parts) in [
            ("weapons/smg9", &[("muzzle", "items/hush_can")][..]),
            (
                "weapons/mk4",
                &[
                    ("muzzle", "items/jaymack_brake"),
                    ("silencer", "items/sandbag_can"),
                ],
            ),
            (
                "weapons/xrc",
                &[
                    ("muzzle", "items/sherry_bomb_xrc"),
                    ("silencer", "items/pork_shop"),
                ],
            ),
        ] {
            let gun = parts.iter().fold(kit::Gun::new(gun), |gun, (place, item)| {
                gun.with(place, item)
            });
            let shape = Shape::of_gun(&gun).unwrap();
            let own = &shape.pieces[piece(&gun, &shape).unwrap().unwrap()];
            let count = |model: &Model| {
                let [x, y, z] = model.size();
                let cells =
                    (0..x).flat_map(|x| (0..y).flat_map(move |y| (0..z).map(move |z| [x, y, z])));
                cells.filter(|cell| model.at(*cell).is_some()).count()
            };
            let long = own.model.size()[2];
            println!(
                "{} at {:?}, {:?}, {}",
                own.name,
                own.at,
                own.model.size(),
                count(&own.model)
            );
            let slices = (0..6).map(|i| count(&cut(&own.model, long * i / 6, long * (i + 1) / 6)));
            let slices: Vec<_> = slices.collect();
            assert!(
                slices.iter().all(|slice| *slice > 0),
                "{}: {slices:?}",
                gun.folder
            );
            assert_eq!(slices.iter().sum::<usize>(), count(&own.model));
        }
        let gun = kit::Gun::new("weapons/smg9");
        assert_eq!(piece(&gun, &Shape::of_gun(&gun).unwrap()).unwrap(), None);
    }
}
