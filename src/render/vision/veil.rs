//! Being dazzled: a light that shines into night vision, or a shot right before it.

use backup_sim::utils::vec3::Vec3;

/// How much of it is gone after a second, as the part that is left.
const LEFT: f32 = 0.02;
/// A torch dazzles within this cone, by its cosine, and half as much at so many metres.
const CONE: (f32, f32) = (0.90, 0.995);
const HALF: f32 = 18.0;
/// The flash of a shot takes as much of the picture at most.
const SHOT: f32 = 0.55;
/// What a torch right in the eyes takes.
const MOST: f32 = 0.85;

#[derive(Clone, Copy, Debug, Default)]
pub struct Veil(f32);

/// How much a torch at `at` that points along `ahead` dazzles whoever has their eyes there. It has to be
/// free of walls between them.
pub fn dazzles([at, ahead]: [Vec3; 2], eye: Vec3) -> f32 {
    let way = eye - at;
    let far = way.length().max(0.01);
    let (from, to) = CONE;
    let part = ((way.dot(ahead) / far - from) / (to - from)).clamp(0.0, 1.0);
    part * part / (1.0 + (far / HALF) * (far / HALF))
}

impl Veil {
    /// Whatever shines now, and how brightly one's own shot does, from 0 to 1.
    pub fn follow(
        &mut self,
        torches: impl Iterator<Item = [Vec3; 2]>,
        flash: f32,
        eye: Vec3,
        delta: f32,
    ) -> f32 {
        let torches = torches.map(|torch| dazzles(torch, eye));
        let now = torches.fold(flash * SHOT, f32::max);
        self.0 = (self.0 * LEFT.powf(delta)).max(now);
        self.0 * MOST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_torch_that_points_at_somebody_dazzles_them() {
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        let at = |x: f32, z: f32| dazzles([Vec3::ZERO, ahead], Vec3::new(x, 0.0, z));
        assert!(at(0.0, -5.0) > 0.8);
        assert!(at(0.0, -5.0) > at(0.0, -40.0) && at(0.0, -40.0) > 0.0);
        assert_eq!((at(0.0, 5.0), at(5.0, -5.0)), (0.0, 0.0));
        let mut veil = Veil::default();
        let eye = Vec3::new(0.0, 0.0, -2.0);
        let shines = veil.follow([[Vec3::ZERO, ahead]].into_iter(), 0.0, eye, 0.01);
        let after = veil.follow(std::iter::empty(), 0.0, eye, 0.2);
        assert!(after > 0.2 && after < shines);
    }
}
