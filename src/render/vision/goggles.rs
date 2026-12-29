//! Night vision goggles before the eyes: how they come down, and the round picture in them.

use beam::Color;

use super::{Round, SETTLES, Sees, Tubes, gained, glare};
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::pack::Night;
use crate::menus::{Area, Boxes};

/// Seconds in which they are turned down or up.
const TURNS: f32 = 0.45;
/// Where the edge of a picture in them begins to get dark, as parts of its size, and how dark it is there.
const EDGES: [(f32, f32); 2] = [(0.909, 0.28), (0.965, 0.55)];
/// The housing of a single tube around its picture, and how dark it is for the other eye beside that.
const HOUSING: (f32, f32) = (1.05, 0.85);
const BESIDE: f32 = 0.12;
/// Pixels.
const ROW: usize = 2;
/// One for the moment in which they are before the eyes, and what a row needs at most, on average.
pub const BOXES: usize = 1 + 11 * (PICTURE_HEIGHT as usize).div_ceil(ROW);
const BLACK: [u8; 3] = [2, 3, 3];

/// Those of the player.
#[derive(Clone, Copy, Debug, Default)]
pub struct Goggles {
    /// The colour of their picture, if there are any on the helmet. The last ones stay until they
    /// are up.
    phosphor: Option<[f32; 3]>,
    tubes: Tubes,
    has_any: bool,
    /// How far they are down, from 0 to 1.
    down: f32,
    gain: f32,
    /// How much the day blinds, from 0 to 1.
    glare: f32,
}

impl Goggles {
    /// These are on the helmet from now on, or none.
    pub fn wear(&mut self, night: Option<Night>) {
        self.has_any = night.is_some();
        if let Some(night) = night {
            let phosphor = night.phosphor.map(|channel| f32::from(channel) / 255.0);
            (self.phosphor, self.tubes) = (Some(phosphor), Tubes::of(night.tubes));
        }
    }

    pub fn has_any(&self) -> bool {
        self.has_any
    }

    /// Let them follow what the player wants. `light` is how much there is in the shadow and on what lies open.
    pub fn follow(&mut self, wanted: bool, light: [f32; 2], delta: f32) {
        let step = delta / TURNS;
        let goal = f32::from(u8::from(wanted && self.has_any));
        self.down += (goal - self.down).clamp(-step, step);
        let [shadow, open] = light;
        self.gain = gained(self.gain.max(1.0), shadow, delta);
        let goal = glare(open);
        self.glare = goal + (self.glare - goal) * (-delta / SETTLES).exp();
    }

    /// What one sees with them now.
    pub fn sees(&self) -> Sees {
        match self.phosphor.filter(|_| self.down > 0.5) {
            Some(phosphor) => Sees::Night {
                gain: self.gain,
                phosphor,
                tubes: self.tubes,
            },
            None => Sees::Eye,
        }
    }

    /// How much of their picture the day takes.
    pub fn glare(&self) -> f32 {
        self.glare
    }

    /// Whether one eye is free, for a scope.
    pub fn leaves_an_eye(&self) -> bool {
        self.tubes == Tubes::One
    }

    pub fn round(&self, pixels: [f32; 2]) -> Round {
        self.tubes.round(pixels)
    }

    /// How much of the view they take on their way down or up, from 0 to 1.
    fn passes(&self) -> f32 {
        (self.down * std::f32::consts::PI).sin().max(0.0)
    }
}

/// `wide` is how wide the picture is, in its pixels.
pub fn show(goggles: &Goggles, boxes: &mut Boxes, wide: f32, is_in_the_way: bool) {
    boxes.clear();
    if goggles.down <= 0.0 || !is_in_the_way {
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
    let round = goggles.round([wide, high]);
    let beside = match goggles.tubes {
        Tubes::One => (BESIDE, HOUSING.1),
        Tubes::Two | Tubes::Four => (1.0, 1.0),
    };
    for y in (0..PICTURE_HEIGHT as usize).step_by(ROW) {
        for (from, to, much) in row(&round, beside, y as f32 + ROW as f32 / 2.0) {
            let area = Area {
                x: from,
                y: y as f32,
                wide: to - from,
                high: ROW as f32,
            };
            boxes.fill(area, shade(much));
        }
    }
}

/// What is dark in a row of the picture: from where to where, in pixels, and how much. `beside` is how dark it is
/// beside the round pictures, and right around them.
fn row(round: &Round, beside: (f32, f32), y: f32) -> Vec<(f32, f32, f32)> {
    let [wide, high] = round.pixels;
    let half = high / 2.0;
    let up = y / half - 1.0;
    let steps = [EDGES[0].0, EDGES[1].0, 1.0, HOUSING.0];
    // Between these places nothing changes.
    let mut places = vec![0.0, wide];
    for at in round.at {
        for step in steps {
            let size = step * round.radius;
            let far = (size * size - up * up).max(0.0).sqrt();
            places.extend(
                [at - far, at + far].map(|x| (wide / 2.0 + x * half).round().clamp(0.0, wide)),
            );
        }
    }
    places.sort_by(f32::total_cmp);
    let mut dark: Vec<(f32, f32, f32)> = Vec::new();
    for ends in places.windows(2) {
        let (from, to) = (ends[0], ends[1]);
        let away = round.outwards(((from + to) / 2.0 - wide / 2.0) / half, up);
        let much = match away {
            away if away >= HOUSING.0 => beside.0,
            away if away >= 1.0 => beside.1,
            away if away >= EDGES[1].0 => EDGES[1].1,
            away if away >= EDGES[0].0 => EDGES[0].1,
            _ => 0.0,
        };
        if to <= from || much <= 0.0 {
            continue;
        }
        match dark
            .last_mut()
            .filter(|last| last.1 == from && last.2 == much)
        {
            Some(last) => last.1 = to,
            None => dark.push((from, to, much)),
        }
    }
    dark
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_only_come_down_if_there_are_any() {
        let mut goggles = Goggles::default();
        goggles.follow(true, [0.1; 2], 1.0);
        assert_eq!(goggles.sees(), Sees::Eye);
        goggles.wear(Some(Night {
            phosphor: [64, 255, 80],
            tubes: 2,
        }));
        goggles.follow(true, [0.1; 2], TURNS * 0.4);
        assert!(goggles.sees() == Sees::Eye && goggles.passes() > 0.5);
        goggles.follow(true, [0.1; 2], TURNS);
        assert!(matches!(goggles.sees(), Sees::Night { gain, .. } if gain > 2.0));
        // Whoever puts the helmet down sees with their own eyes.
        goggles.wear(None);
        goggles.follow(true, [0.1; 2], TURNS);
        assert_eq!(goggles.sees(), Sees::Eye);
    }

    #[test]
    fn there_are_boxes_enough_for_every_kind() {
        for tubes in [Tubes::One, Tubes::Two, Tubes::Four] {
            for wide in [320.0, 427.0, 560.0] {
                let round = tubes.round([wide, PICTURE_HEIGHT as f32]);
                let rows = (0..PICTURE_HEIGHT as usize).step_by(ROW);
                let all = rows.map(|y| row(&round, (1.0, 0.5), y as f32 + 1.0).len());
                let all: usize = all.sum();
                assert!(all < BOXES, "{tubes:?} {wide}: {all}");
            }
        }
    }
}
