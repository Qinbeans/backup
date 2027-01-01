//! Goggles for the dark before the eyes: how they come down, and the round pictures in them.

use beam::Color;

use super::{Round, SETTLES, Sees, Tubes, gained, glare};
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::pack::{Night, Shows};
use crate::menus::{Area, Boxes};

/// Seconds in which they are turned down or up.
const TURNS: f32 = 0.6;
/// The part of that in which they move. Before it a hand gets to them, and after it that lets go.
const MOVES: (f32, f32) = (0.3, 0.8);
/// How far above the middle they are when they are up, in halves of the height of the picture: out of sight.
const RAISED: f32 = 2.3;
/// Where the edge of a picture in them begins to get dark, as parts of its size, and how dark it is there.
const EDGES: [(f32, f32); 2] = [(0.909, 0.28), (0.965, 0.55)];
/// The housing of a single tube around its picture, the guard around the eye that keeps its light in, and how dark it
/// is for the other eye beside that.
const HOUSING: (f32, f32) = (1.07, 0.98);
const GUARD: (f32, f32) = (1.17, 0.8);
const BESIDE: f32 = 0.45;
/// What a single tube hangs from, from above: how wide its parts are and where they begin and end, as parts of the way
/// from the top of the picture to the housing.
const MOUNT: [(f32, f32, f32); 4] = [
    (84.0, 0.0, 0.2),
    (34.0, 0.2, 0.72),
    (58.0, 0.72, 0.9),
    (96.0, 0.9, 1.12),
];
/// Its colour, and that of its edges on the left and on top, in pixels.
const METAL: [[u8; 3]; 2] = [[20, 22, 22], [40, 44, 43]];
const EDGE: f32 = 2.0;
/// Pixels.
const ROW: usize = 2;
/// One for the moment in which they are before the eyes, and what a row needs at most, on average.
pub const BOXES: usize = 1 + 3 * MOUNT.len() + 13 * (PICTURE_HEIGHT as usize).div_ceil(ROW);
const BLACK: [u8; 3] = [2, 3, 3];

/// Those of the player.
#[derive(Clone, Copy, Debug, Default)]
pub struct Goggles {
    /// The colour of their picture, if there are any on the helmet. The last ones stay until they
    /// are up.
    phosphor: Option<[f32; 3]>,
    tubes: Tubes,
    shows: Shows,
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
            self.shows = night.shows;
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
        match self.phosphor.filter(|_| self.down > 0.0) {
            Some(_) if self.shows == Shows::Warmth => Sees::Heat,
            Some(phosphor) => Sees::Night {
                gain: self.gain,
                phosphor,
                outlines: self.shows == Shows::Outlines,
            },
            None => Sees::Eye,
        }
    }

    /// Whether nothing of them is before the eyes any more.
    pub fn are_up(&self) -> bool {
        self.down <= 0.0
    }

    /// How much of their picture the day takes.
    pub fn glare(&self) -> f32 {
        self.glare
    }

    /// Whether one eye is free, for a scope.
    pub fn leaves_an_eye(&self) -> bool {
        self.tubes == Tubes::One
    }

    /// Whether what is beside their picture is seen without them: with the free eye, or as they are on their way up
    /// or down.
    pub fn leave_a_view(&self) -> bool {
        self.leaves_an_eye() || self.lowered() < 1.0
    }

    /// How far they are down. They begin and end slowly.
    pub fn lowered(&self) -> f32 {
        smooth((self.down - MOVES.0) / (MOVES.1 - MOVES.0))
    }

    /// How much of the way from the gun to them a hand is that turns them, from 0 to 1, and how far they are raised.
    pub fn hand(&self) -> (f32, f32) {
        let there = (self.down / MOVES.0).min((1.0 - self.down) / (1.0 - MOVES.1));
        (smooth(there), RAISED * (1.0 - self.lowered()))
    }

    pub fn round(&self, pixels: [f32; 2]) -> Round {
        Round {
            raised: RAISED * (1.0 - self.lowered()),
            ..self.tubes.round(pixels)
        }
    }
}

fn smooth(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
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
    let round = goggles.round([wide, high]);
    let beside = match goggles.tubes {
        Tubes::One => (BESIDE * goggles.lowered(), HOUSING.1, GUARD.1),
        Tubes::Two | Tubes::Four => (1.0, 1.0, 1.0),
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
    if goggles.tubes == Tubes::One {
        let ends = high / 2.0 * (1.0 - round.radius * HOUSING.0);
        mount(boxes, wide / 2.0, ends, round.raised * high / 2.0);
    }
}

/// What a tube hangs from, down to `ends` if it is not `raised`.
fn mount(boxes: &mut Boxes, middle: f32, ends: f32, raised: f32) {
    let [metal, edge] = METAL.map(|[r, g, b]| Color::new(r, g, b, 255));
    for (wide, from, to) in MOUNT {
        let (x, y) = (
            (middle - wide / 2.0).round(),
            (from * ends - raised).round(),
        );
        let high = (to * ends - raised).round() - y;
        let whole = Area { x, y, wide, high };
        boxes.fill(whole, metal);
        boxes.fill(
            Area {
                high: EDGE,
                ..whole
            },
            edge,
        );
        boxes.fill(
            Area {
                wide: EDGE,
                ..whole
            },
            edge,
        );
    }
}

/// What is dark in a row of the picture: from where to where, in pixels, and how much. `beside` is how dark it is
/// beside the round pictures, right around them, and around that.
fn row(round: &Round, beside: (f32, f32, f32), y: f32) -> Vec<(f32, f32, f32)> {
    let [wide, high] = round.pixels;
    let half = high / 2.0;
    let up = 1.0 - y / half;
    let above = up - round.raised;
    if above < -round.radius * GUARD.0 && beside.0 >= 1.0 {
        // They are on their way, and this is below them.
        return Vec::new();
    }
    let steps = [EDGES[0].0, EDGES[1].0, 1.0, HOUSING.0, GUARD.0];
    // Between these places nothing changes.
    let mut places = vec![0.0, wide];
    for at in round.at {
        for step in steps {
            let size = step * round.radius;
            let far = (size * size - above * above).max(0.0).sqrt();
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
            away if away >= GUARD.0 => beside.0,
            away if away >= HOUSING.0 => beside.2,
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
            shows: Shows::Light,
        }));
        goggles.follow(true, [0.1; 2], TURNS * 0.4);
        assert!(goggles.round([4.0, 3.0]).raised > 1.0 && !goggles.are_up());
        goggles.follow(true, [0.1; 2], TURNS);
        assert!(matches!(goggles.sees(), Sees::Night { gain, .. } if gain > 2.0));
        assert!(!goggles.leave_a_view());
        // Whoever puts the helmet down sees with their own eyes.
        goggles.wear(None);
        goggles.follow(true, [0.1; 2], TURNS);
        assert_eq!(goggles.sees(), Sees::Eye);
    }

    #[test]
    fn thermal_ones_show_warmth_as_soon_as_they_come_down() {
        let mut goggles = Goggles::default();
        goggles.wear(Some(Night {
            phosphor: [255; 3],
            tubes: 2,
            shows: Shows::Warmth,
        }));
        assert_eq!(goggles.sees(), Sees::Eye);
        goggles.follow(true, [1.0; 2], TURNS * 0.5);
        assert!(goggles.sees() == Sees::Heat && goggles.leave_a_view());
        goggles.follow(true, [1.0; 2], TURNS);
        assert!(goggles.sees() == Sees::Heat && !goggles.leave_a_view());
    }

    #[test]
    fn there_are_boxes_enough_for_every_kind() {
        for tubes in [Tubes::One, Tubes::Two, Tubes::Four] {
            for wide in [320.0, 427.0, 560.0] {
                let round = tubes.round([wide, PICTURE_HEIGHT as f32]);
                let rows = (0..PICTURE_HEIGHT as usize).step_by(ROW);
                let all = rows.map(|y| row(&round, (1.0, 0.5, 0.7), y as f32 + 1.0).len());
                let all: usize = all.sum();
                assert!(all < BOXES, "{tubes:?} {wide}: {all}");
            }
        }
    }
}
