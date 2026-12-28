//! The light in a red dot sight. It is not modelled, because it is no thing: it is very far away,
//! and only seen through the glass. It is finer than the small picture, so the screen draws it.

use backup_sim::utils::vec3::Vec3;

use super::plan::VOXEL;
use crate::content::pack;
use crate::render::shaders::Reticle;
use crate::render::voxel::{Model, Shade};

/// What the glass is painted with in the model. One cannot see through voxels.
const GLASS: Shade = [200, 134, 58];
/// How far a gun is up when its light begins to be seen, and when it is all there. Before that,
/// hands and the gun could be in front of it.
const SEEN: (f32, f32) = (0.4, 0.8);

pub struct Dot {
    dot: pack::Dot,
    away: f32,
    /// Half of the glass, in metres.
    half: [f32; 2],
}

impl Dot {
    /// `away` is how far the glass is from the eye, in metres.
    pub fn new(dot: pack::Dot, away: f32) -> Self {
        let half = dot.glass.map(|size| size / 2.0 * VOXEL);
        Self { dot, away, half }
    }

    pub fn away(&self) -> f32 {
        self.away
    }

    /// `glass` is where it is, and `ahead` where the gun points, both seen from the eye. The
    /// light is there too, but only if one sees that through the glass. `zoom` is how many
    /// halves of the picture's height something is up that is as far up as away.
    pub fn seen(&self, glass: Vec3, ahead: Vec3, aimed: f32, zoom: f32) -> Option<Reticle> {
        let strength = ((aimed - SEEN.0) / (SEEN.1 - SEEN.0)).clamp(0.0, 1.0);
        if ahead.z > -0.5 || strength <= 0.0 {
            return None;
        }
        let away = (-glass.z).max(0.05);
        let on_screen = |at: Vec3, away: f32| [at.x, at.y].map(|side| side / away * zoom);
        let (at, middle) = (on_screen(ahead, -ahead.z), on_screen(glass, away));
        let half = self.half.map(|half| half / away * zoom);
        let inside = (0..2).all(|i| (at[i] - middle[i]).abs() < half[i]);
        inside.then_some(Reticle {
            at,
            glass: (middle, half),
            strength,
            dot: self.dot,
        })
    }
}

pub fn without_glass(model: &Model) -> Model {
    model.without(GLASS)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: pack::Dot = pack::Dot {
        glass: [8.0, 10.0],
        light: [255, 40, 24],
        moa: 2.0,
        ring: None,
        mark: None,
    };

    #[test]
    fn the_light_is_only_seen_through_the_glass() {
        let dot = Dot::new(RED, 0.3);
        let glass = Vec3::new(0.0, 0.0, -0.3);
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        let seen = dot.seen(glass, ahead, 1.0, 2.0).unwrap();
        assert_eq!((seen.at, seen.strength), ([0.0, 0.0], 1.0));
        // Not from the hip, not beside the glass, and not when the gun points elsewhere.
        assert_eq!(dot.seen(glass, ahead, 0.2, 2.0), None);
        let beside = Vec3::new(0.02, 0.0, -0.3);
        assert_eq!(dot.seen(beside, ahead, 1.0, 2.0), None);
        assert_eq!(dot.seen(glass, Vec3::new(0.9, 0.0, -0.4), 1.0, 2.0), None);
    }

    #[test]
    fn it_stays_where_the_gun_points_and_not_on_the_glass() {
        let dot = Dot::new(RED, 0.3);
        let ahead = Vec3::new(0.01, 0.0, -1.0);
        let at = |x| {
            let seen = dot.seen(Vec3::new(x, 0.0, -0.3), ahead, 1.0, 2.0);
            seen.map(|seen| seen.at)
        };
        assert_eq!(at(0.0), Some([0.02, 0.0]));
        assert_eq!(at(0.005), at(0.0));
    }
}
