//! The way out: a green oval that turns in itself, with words above it.

mod shaft;

use std::f32::consts::TAU;

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::raid::{MOST_PORTALS, PORTAL_HIGH, PORTAL_WARNS, PORTAL_WIDE, Portal};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::shaders::WorldShader;
use super::view::vector;
use super::voxel::Shade;
use super::voxel::boxes::{self, Part};
use shaft::Shaft;

/// "Dare to leave."
const WORDS: &str = "EXIRE AUDE";
/// The edges of its voxels and of those of the words, in metres.
const VOXEL: f32 = 0.04;
const LETTER: f32 = 0.03;
/// Metres between it and the words, and between it and the floor.
const APART: f32 = 0.14;
const FLOATS: f32 = 0.05;
/// How many arms it has, each in so many shades that go round.
const ARMS: f32 = 2.0;
const SHADES: usize = 8;
/// Turns in a second, and pictures of it in a second, as in games of that time.
const TURNS: f32 = 0.9;
const POSES: f32 = 15.0;
/// Seconds until it is as bright as it gets.
const OPENS: f32 = 0.5;
/// Seconds before it closes in which it flickers and gets smaller.
const CLOSES: f32 = PORTAL_WARNS as f32 * STEP;
/// What it does to everything around it.
const GLOW: [f32; 3] = [0.16, 1.5, 0.34];

const RIM: Shade = [96, 220, 44];
const INSIDE: Shade = [12, 104, 12];

/// As many as can be open at once.
pub struct Gates {
    gates: Vec<Gate>,
    /// Over each of them, if there is more than one.
    shafts: Vec<Shaft>,
}

struct Gate {
    rim: Mesh3D,
    inside: Vec<Mesh3D>,
    words: Mesh3D,
}

/// The rows of a letter, from the top, as bits from the left.
fn letter(letter: char) -> [u8; 7] {
    match letter {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        _ => [0; 7],
    }
}

/// The voxels of some words, which are around the middle of their lower edge.
fn written(words: &str) -> Vec<Part> {
    let wide = words.len() as i32 * 6 - 1;
    let mut parts = Vec::new();
    for (i, letter) in (0..).zip(words.chars().map(letter)) {
        for (row, bits) in (0..).zip(letter) {
            for column in (0..5).filter(|column| bits & (0b10000 >> column) != 0) {
                let low = [i * 6 + column - wide / 2, 6 - row, 0];
                parts.push((low, low.map(|n| n + 1), RIM));
            }
        }
    }
    parts
}

/// The voxels of its rim, and of each shade inside it.
fn oval() -> (Vec<Part>, Vec<Vec<Part>>) {
    let half = [PORTAL_WIDE, PORTAL_HIGH].map(|size| size / 2.0 / VOXEL);
    let [wide, high] = half.map(|half| half.ceil() as i32);
    let (mut rim, mut inside) = (Vec::new(), vec![Vec::new(); SHADES]);
    for (x, y) in (-wide..wide).flat_map(|x| (-high..high).map(move |y| (x, y))) {
        let (across, up) = ((x as f32 + 0.5) / half[0], (y as f32 + 0.5) / half[1]);
        let out = across.hypot(up);
        if out > 1.0 {
            continue;
        }
        // The rim is as wide at the top as at the sides, and stands out.
        let edge = 1.0 - 2.0 / half[0].min(half[1]) * (across.abs() + up.abs() * 0.5) / out;
        if out > edge {
            rim.push(([x, y, -1], [x + 1, y + 1, 2], RIM));
            continue;
        }
        let around = up.atan2(across) / TAU * ARMS + out * 1.4;
        let shade = (around.rem_euclid(1.0) * SHADES as f32) as usize;
        inside[shade.min(SHADES - 1)].push(([x, y, 0], [x + 1, y + 1, 1], INSIDE));
    }
    (rim, inside)
}

impl Gates {
    pub fn new(
        count: usize,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let gates = (0..count).map(|number| Gate::new(number, camera, shader, manager));
        let shafts = (0..count).filter(|_| count > 1).map(|number| {
            let name = format!("over way out {number}");
            Shaft::new(&name, camera, shader, manager)
        });
        Ok(Self {
            gates: gates.collect::<Result<_>>()?,
            shafts: shafts.collect::<Result<_>>()?,
        })
    }

    /// Returns how brightly the nearest lights a place: how much red, green and blue.
    pub fn show(
        &self,
        portals: &[Option<Portal>; MOST_PORTALS],
        eye: Vec3,
        shader: &WorldShader,
    ) -> [f32; 3] {
        let mut nearest = (f32::INFINITY, Vec3::ZERO, [0.0; 3]);
        for (i, gate) in self.gates.iter().enumerate() {
            let portal = portals.get(i).and_then(Option::as_ref);
            let shown = gate.show(portal, eye);
            if let Some(shaft) = self.shafts.get(i) {
                match portal.filter(|portal| !portal.is_taken) {
                    Some(portal) => {
                        let since = portal.since as f32 * STEP;
                        shaft.show(portal.position, eye, since, brightness(portal));
                    }
                    None => shaft.hide(),
                }
            }
            if let Some((middle, glow)) = shown {
                let away = (eye - middle).length();
                if away < nearest.0 {
                    nearest = (away, middle, glow);
                }
            }
        }
        // There is room for the light of one of them, and the others are far from it.
        let (away, middle, glow) = nearest;
        shader.glow(middle, glow);
        if away.is_infinite() {
            return [0.0; 3];
        }
        glow.map(|much| much / (1.0 + away * away * 0.5))
    }
}

/// How bright one is, from 0 to 1: it comes on, and flickers faster and faster towards the end.
fn brightness(portal: &Portal) -> f32 {
    let (since, left) = (portal.since as f32 * STEP, portal.left as f32 * STEP);
    let dying = 1.0 - (left / CLOSES).min(1.0);
    let blinks = (dying * dying * 60.0).sin().abs() * dying * 0.7;
    (since / OPENS).min(1.0) * (left / OPENS).min(1.0) * (1.0 - blinks)
}

impl Gate {
    fn new(
        number: usize,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let add = |name: &str, parts: &[Part], voxel| -> Result<Mesh3D> {
            let name = format!("way out {number}: {name}");
            let mesh = boxes::closed(parts, voxel).upload()?;
            let mesh = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(mesh)
        };
        let (rim, inside) = oval();
        let inside = inside.iter().enumerate();
        let inside = inside.map(|(i, parts)| add(&format!("shade {i}"), parts, VOXEL));
        Ok(Self {
            rim: add("rim", &rim, VOXEL)?,
            inside: inside.collect::<Result<_>>()?,
            words: add("words", &written(WORDS), LETTER)?,
        })
    }

    /// Returns where its middle is and how it lights what is around it, if it is there.
    fn show(&self, portal: Option<&Portal>, eye: Vec3) -> Option<(Vec3, [f32; 3])> {
        let all = [&self.rim, &self.words].into_iter().chain(&self.inside);
        all.for_each(|mesh| mesh.set_active(portal.is_some()));
        let portal = portal?;
        let since = portal.since as f32 * STEP;
        let time = (since * POSES).floor() / POSES;
        let bright = brightness(portal);
        let middle = portal.position + Vec3::new(0.0, FLOATS + PORTAL_HIGH / 2.0, 0.0);
        let turned = f32::from(portal.facing.0) * 360.0 / 65536.0;
        // The words are for whoever looks, from either side.
        let (sin, cos) = turned.to_radians().sin_cos();
        let away = eye - middle;
        let ahead = away.z * cos - away.x * sin > 0.0;
        let words = if ahead { -turned } else { 180.0 - turned };
        let color = |[r, g, b]: [f32; 3]| {
            let part = |much: f32| (much * bright * 255.0).clamp(0.0, 255.0) as u8;
            Color::rgb(part(r), part(g), part(b))
        };
        for mesh in self.inside.iter().chain([&self.rim]) {
            mesh.set_position(vector(middle));
            mesh.set_euler(0.0, -turned, 0.0);
        }
        for (i, mesh) in self.inside.iter().enumerate() {
            let wave = ((i as f32 / SHADES as f32 - time * TURNS) * TAU).cos();
            let much = 0.55 + 0.45 * wave;
            mesh.set_tint(color([much * much, much, much]));
        }
        let flicker = 0.9 + 0.1 * (time * 9.0).sin() * (time * 23.0).cos();
        self.rim.set_tint(color([flicker; 3]));
        let above = Vec3::new(0.0, PORTAL_HIGH / 2.0 + APART, 0.0);
        self.words.set_position(vector(middle + above));
        self.words.set_euler(0.0, words, 0.0);
        self.words.set_tint(color([flicker; 3]));
        Some((middle, GLOW.map(|much| much * bright * flicker)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_an_oval_as_large_as_a_person() {
        let (rim, inside) = oval();
        let all = || rim.iter().chain(inside.iter().flatten());
        let long = |axis: usize| {
            let low = all().map(|part| part.0[axis]).min().unwrap();
            let high = all().map(|part| part.1[axis]).max().unwrap();
            (high - low) as f32 * VOXEL
        };
        assert!((long(0) - PORTAL_WIDE).abs() < 0.09, "{}", long(0));
        assert!((long(1) - PORTAL_HIGH).abs() < 0.09, "{}", long(1));
        assert!(inside.iter().all(|shade| shade.len() > 30), "all shades");
        assert!(rim.len() * 2 < inside.iter().flatten().count());
    }

    #[test]
    fn every_letter_is_known() {
        for one in WORDS.chars().filter(|c| *c != ' ') {
            assert_ne!(letter(one), [0; 7], "{one}");
        }
        assert!(written(WORDS).len() > 80);
    }
}
