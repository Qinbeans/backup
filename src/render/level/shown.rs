//! What of a level is drawn in a frame: not what is behind the eye, or lost in the fog.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Color, Manager, Mesh3D};

use super::outdoors::land::Near;
use crate::render::voxel::nothing;

/// How often a dying lamp decides whether it is on, in a second.
const TRIES: f32 = 14.0;
/// The panes of cars are bright. This makes them dark for as long as nobody has opened the car,
/// and then there is light inside.
const LAMP: Color = Color::rgb(150, 150, 150);
pub(super) const DARK: Color = Color::rgb(25, 46, 112);

/// What somebody can see.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub eye: Vec3,
    /// Where they look, one long.
    pub ahead: Vec3,
    /// From the middle of the picture to its corners: the cosine and the sine.
    pub corner: (f32, f32),
    /// Where the fog hides everything, in metres.
    pub ends: f32,
}

impl Sight {
    /// With a picture `wide` times as wide as it is high, which shows so many degrees from its
    /// top to its bottom.
    pub fn new(eye: Vec3, ahead: Vec3, degrees: f32, wide: f32, ends: f32) -> Self {
        let up = (degrees.to_radians() / 2.0).tan();
        let corner = up.hypot(up * wide).atan();
        Self {
            eye,
            ahead,
            corner: (corner.cos(), corner.sin()),
            ends,
        }
    }

    /// Whether any of a ball can be seen, as far as that is easy to say.
    pub fn has(&self, middle: Vec3, reach: f32) -> bool {
        let to = middle - self.eye;
        let far = to.length();
        if far <= reach {
            return true;
        }
        let along = to.dot(self.ahead);
        let aside = (far * far - along * along).max(0.0).sqrt();
        let (cos, sin) = self.corner;
        // How far it is out of the cone that has the picture in it.
        far - reach < self.ends && aside * cos - along * sin < reach
    }
}

pub(super) struct Chunk {
    pub nodes: Vec<Mesh3D>,
    pub middle: Vec3,
    pub reach: f32,
    pub is_shown: bool,
    /// Something else is drawn in its place.
    pub is_near: bool,
}

/// A level that has been added to a camera.
#[derive(Default)]
pub struct Shown {
    pub(super) chunks: Vec<Chunk>,
    /// The glass of the lamps that come on now and then, and where those are.
    pub(super) dying: Vec<Mesh3D>,
    pub(super) lamps: Vec<Vec3>,
    /// The windows of cars, each with the number of the car.
    pub(super) panes: Vec<(usize, Mesh3D)>,
    /// The ground of a large level around the eye, and which squares of it the first chunks are.
    pub(super) land: Option<(Near, Vec<[i32; 2]>)>,
}

impl Shown {
    /// Whoever looks is here now. In a large level that changes what is drawn as it is.
    pub fn follow(&mut self, eye: Vec3, manager: &Manager) -> Result<()> {
        if let Some((near, _)) = &mut self.land
            && near.follow(eye, manager)?
        {
            self.leave_out_what_is_near();
        }
        Ok(())
    }

    pub(super) fn leave_out_what_is_near(&mut self) {
        let Some((near, squares)) = &self.land else {
            return;
        };
        for (chunk, square) in self.chunks.iter_mut().zip(squares) {
            chunk.is_near = near.has(*square);
        }
    }

    /// Draw what can be seen from now on.
    pub fn see(&mut self, sight: &Sight) {
        if let Some((near, _)) = &mut self.land {
            near.see(sight);
        }
        for chunk in &mut self.chunks {
            let is_shown = !chunk.is_near && sight.has(chunk.middle, chunk.reach);
            if is_shown != chunk.is_shown {
                chunk.is_shown = is_shown;
                chunk
                    .nodes
                    .iter()
                    .for_each(|node| node.set_active(is_shown));
            }
        }
    }

    /// Let go of all of its meshes. beam keeps one under every name for as long as the game runs, so those are
    /// nothing then, until the next level takes their places.
    pub fn free(&self, manager: &Manager) -> Result<()> {
        let near = self.land.iter().flat_map(|(near, _)| near.nodes());
        for node in self
            .chunks
            .iter()
            .flat_map(|chunk| &chunk.nodes)
            .chain(near)
        {
            node.set_active(false);
            node.set_mesh(manager, &node.get_name(), nothing()?)?;
        }
        Ok(())
    }

    /// Leave the light on in a car that has been opened.
    pub fn light_up(&self, car: usize) {
        for (_, pane) in self.panes.iter().filter(|(one, _)| *one == car) {
            pane.set_tint(LAMP);
        }
    }

    /// Let the dying lamps flicker. Returns where the nearest is, and how bright it is now,
    /// from 0 to 1.
    pub fn flicker(&self, time: f32, eye: Vec3) -> Option<(Vec3, f32)> {
        let bright = flickers(time);
        let much = (20.0 + 235.0 * bright) as u8;
        for glass in &self.dying {
            glass.set_tint(Color::rgb(much, much, much));
        }
        let away = |at: &Vec3| (*at - eye).length();
        let near = self.lamps.iter().copied();
        let nearest = near.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        Some((nearest, bright))
    }
}

/// Mostly dark, with a few quick tries and now and then a second or two of light.
fn flickers(time: f32) -> f32 {
    let mix = |n: f32| {
        let mixed = (n as u32).wrapping_mul(0x9e37_79b9);
        ((mixed ^ mixed >> 15).wrapping_mul(0x85eb_ca6b) >> 16) as f32 / 65536.0
    };
    let (second, try_) = (time.floor(), (time * TRIES).floor());
    match mix(second + 7.0) {
        n if n < 0.45 => 0.0,
        n if n < 0.7 => 0.75 + 0.25 * mix(try_),
        _ if mix(try_) < 0.4 => 0.9,
        _ => 0.05,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_ahead_and_not_in_the_fog_is_seen() {
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        let sight = Sight::new(Vec3::ZERO, ahead, 60.0, 16.0 / 9.0, 20.0);
        for (at, seen) in [
            (Vec3::new(0.0, 0.0, -10.0), true),
            (Vec3::new(0.0, 0.0, 10.0), false),
            (Vec3::new(0.0, 0.0, 2.0), true),
            (Vec3::new(0.0, 0.0, -30.0), false),
            // 45.7 degrees are half of the picture's width.
            (Vec3::new(9.0, 0.0, -9.0), true),
            (Vec3::new(18.0, 0.0, -4.0), false),
        ] {
            assert_eq!(sight.has(at, 3.0), seen, "{at:?}");
        }
    }

    #[test]
    fn a_dying_lamp_is_on_and_off() {
        let bright: Vec<f32> = (0..600).map(|i| flickers(i as f32 * 0.1)).collect();
        let on = bright.iter().filter(|b| **b > 0.5).count();
        assert!((120..420).contains(&on), "{on}");
        assert!(bright.iter().all(|b| (0.0..=1.0).contains(b)));
    }
}
