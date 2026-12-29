//! Night vision goggles before the eyes: how they come down, and the round picture in them.

use beam::Color;

use super::{Sees, gained};
use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::{Area, Boxes};

/// Seconds in which they are turned down or up.
const TURNS: f32 = 0.45;
/// How large the picture in them is, in halves of the height of the whole one, and where its edge begins
/// to get dark.
pub const RADIUS: f32 = 0.99;
const EDGE: [f32; 2] = [0.955, 0.90];
const EDGES: [f32; 2] = [0.55, 0.28];
/// Pixels.
const ROW: usize = 2;
/// One for the moment in which they are before the eyes, and on each side of each row the dark and two edges.
pub const BOXES: usize = 1 + 6 * (PICTURE_HEIGHT as usize).div_ceil(ROW);
const BLACK: [u8; 3] = [2, 3, 3];

/// Those of the player.
#[derive(Clone, Copy, Debug, Default)]
pub struct Goggles {
    /// The colour of their picture, if there are any on the helmet. The last ones stay until they
    /// are up.
    phosphor: Option<[f32; 3]>,
    has_any: bool,
    /// How far they are down, from 0 to 1.
    down: f32,
    gain: f32,
}

impl Goggles {
    /// These are on the helmet from now on, or none.
    pub fn wear(&mut self, phosphor: Option<[u8; 3]>) {
        self.has_any = phosphor.is_some();
        let phosphor = phosphor.map(|all| all.map(|channel| f32::from(channel) / 255.0));
        self.phosphor = phosphor.or(self.phosphor);
    }

    pub fn has_any(&self) -> bool {
        self.has_any
    }

    /// Let them follow what the player wants, in so much light.
    pub fn follow(&mut self, wanted: bool, light: f32, delta: f32) {
        let step = delta / TURNS;
        let goal = f32::from(u8::from(wanted && self.has_any));
        self.down += (goal - self.down).clamp(-step, step);
        self.gain = gained(self.gain.max(1.0), light, delta);
    }

    /// What one sees with them now.
    pub fn sees(&self) -> Sees {
        match self.phosphor.filter(|_| self.down > 0.5) {
            Some(phosphor) => Sees::Night {
                gain: self.gain,
                phosphor,
            },
            None => Sees::Eye,
        }
    }

    /// How much of the view they take on their way down or up, from 0 to 1.
    fn passes(&self) -> f32 {
        (self.down * std::f32::consts::PI).sin().max(0.0)
    }
}

/// `wide` is how wide the picture is, in its pixels.
pub fn show(goggles: &Goggles, boxes: &mut Boxes, wide: f32) {
    boxes.clear();
    if goggles.down <= 0.0 {
        return;
    }
    let shade = |much: f32| {
        let [r, g, b] = BLACK;
        Color::new(r, g, b, (much.clamp(0.0, 1.0) * 255.0) as u8)
    };
    let high = PICTURE_HEIGHT as f32;
    if goggles.down < 1.0 {
        let all = Area {
            x: 0.0,
            y: 0.0,
            wide,
            high,
        };
        boxes.fill(all, shade(goggles.passes()));
    }
    if goggles.down <= 0.5 {
        return;
    }
    let (middle, size) = (wide / 2.0, high / 2.0);
    for y in (0..PICTURE_HEIGHT as usize).step_by(ROW) {
        let up = (y as f32 + ROW as f32 / 2.0) / size - 1.0;
        let half = |radius: f32| ((radius * radius - up * up).max(0.0).sqrt() * size).round();
        let mut both = |from: f32, to: f32, much: f32| {
            if to <= from {
                return;
            }
            for x in [middle - to, middle + from] {
                let area = Area {
                    x,
                    y: y as f32,
                    wide: to - from,
                    high: ROW as f32,
                };
                boxes.fill(area, shade(much));
            }
        };
        let [rim, outer, inner] = [RADIUS, EDGE[0], EDGE[1]].map(half);
        both(rim, middle.max(rim), 1.0);
        both(outer, rim, EDGES[0]);
        both(inner, outer, EDGES[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_only_come_down_if_there_are_any() {
        let mut goggles = Goggles::default();
        goggles.follow(true, 0.1, 1.0);
        assert_eq!(goggles.sees(), Sees::Eye);
        goggles.wear(Some([64, 255, 80]));
        goggles.follow(true, 0.1, TURNS * 0.4);
        assert!(goggles.sees() == Sees::Eye && goggles.passes() > 0.5);
        goggles.follow(true, 0.1, TURNS);
        assert!(matches!(goggles.sees(), Sees::Night { gain, .. } if gain > 2.0));
        // Whoever puts the helmet down sees with their own eyes.
        goggles.wear(None);
        goggles.follow(true, 0.1, TURNS);
        assert_eq!(goggles.sees(), Sees::Eye);
    }
}
