//! How one's body is, at the top left: an outline of it in which every limb has the colour of
//! what is left of it, as on a picture of warmth.

use backup_sim::health::{Health, Limb};
use beam::Color;

use crate::menus::{Area, Boxes};

/// The left half of a body, with the middle column last. Each letter is a limb.
const HALF: [&str; 43] = [
    "..........HH",
    ".........HHH",
    "........HHHH",
    "........HHHH",
    "........HHHH",
    "........HHHH",
    ".........HHH",
    "..........HH",
    "........TTTT",
    "....AATTTTTT",
    "...AAATTTTTT",
    "..AAAATTTTTT",
    "..AAA.TTTTTT",
    "..AAA.TTTTTT",
    "..AAA.TTTTTT",
    "..AAA..TTTTT",
    ".AAAA..TTTTT",
    ".AAA...TTTTT",
    ".AAA...TTTTT",
    ".AAA..TTTTTT",
    ".AAA..TTTTTT",
    "AAAA..TTTTTT",
    "AAA...LLLLLL",
    "AAA...LLLLLL",
    "AAA...LLLLL.",
    "AAA...LLLLL.",
    "AA....LLLLL.",
    "......LLLLL.",
    "......LLLL..",
    "......LLLL..",
    "......LLLL..",
    "......LLLL..",
    "......LLLL..",
    "......LLLL..",
    "......LLLL..",
    "......LLL...",
    "......LLL...",
    "......LLL...",
    "......LLL...",
    "......LLL...",
    "......LLL...",
    ".....LLLL...",
    "....LLLLL...",
];
/// Where its first pixel is.
const AT: (f32, f32) = (9.0, 8.0);
/// Seconds for which a limb is bright after a hit.
const BRIGHT: f32 = 0.6;
/// The colours of a limb with nothing left, a third, two thirds, and all of it.
const HEAT: [[f32; 3]; 4] = [
    [200.0, 24.0, 24.0],
    [236.0, 110.0, 36.0],
    [228.0, 206.0, 64.0],
    [96.0, 214.0, 110.0],
];
const USELESS: [Color; 2] = [Color::new(30, 12, 12, 205), Color::new(120, 24, 24, 205)];

/// Pixels in a row, or several such rows, of one colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    limb: Limb,
    is_edge: bool,
    area: Area,
}

pub struct Figure {
    parts: Vec<Part>,
    /// Seconds for which each limb is still bright.
    bright: [f32; 4],
    /// The colours that it has now. It is only drawn again when they change.
    shown: Option<[[Color; 2]; 4]>,
}

impl Figure {
    pub fn new() -> Self {
        Self {
            parts: parts(),
            bright: [0.0; 4],
            shown: None,
        }
    }

    /// How many boxes it needs.
    pub fn most(&self) -> usize {
        self.parts.len()
    }

    /// Somebody hit it here.
    pub fn feel(&mut self, limb: Limb) {
        self.bright[limb as usize] = BRIGHT;
    }

    pub fn update(&mut self, delta: f32) {
        for bright in &mut self.bright {
            *bright = (*bright - delta).max(0.0);
        }
    }

    pub fn show(&mut self, health: &Health, boxes: &mut Boxes) {
        let colors = Limb::ALL.map(|limb| {
            let whole = f32::from(Health::PERSON[limb as usize]);
            let left = f32::from(health.left(limb)) / whole;
            colors(left, self.bright[limb as usize] / BRIGHT)
        });
        if self.shown == Some(colors) {
            return;
        }
        self.shown = Some(colors);
        boxes.clear();
        for part in &self.parts {
            let color = colors[part.limb as usize][usize::from(part.is_edge)];
            boxes.fill(part.area, color);
        }
    }

    pub fn hide(&mut self, boxes: &mut Boxes) {
        if self.shown.take().is_some() {
            boxes.clear();
        }
    }
}

/// Of the inside and of the edge of a limb with this much left, from 0 to 1.
fn colors(left: f32, bright: f32) -> [Color; 2] {
    if left <= 0.0 && bright <= 0.0 {
        return USELESS;
    }
    let at = left.clamp(0.0, 1.0) * (HEAT.len() - 1) as f32;
    let low = (at as usize).min(HEAT.len() - 2);
    let color = |strong: f32, alpha: f32| {
        let [r, g, b] = std::array::from_fn(|i| {
            let heat = HEAT[low][i] + (HEAT[low + 1][i] - HEAT[low][i]) * (at - low as f32);
            ((heat + (255.0 - heat) * bright * 0.8) * strong) as u8
        });
        Color::new(r, g, b, alpha as u8)
    };
    // The inside of a whole limb is nearly black, so that its edge is seen on any wall.
    let strong = (0.12 + 0.75 * (1.0 - left)).max(bright);
    let inside = 95.0 + 55.0 * (1.0 - left);
    [
        color(strong, inside + (215.0 - inside) * bright),
        color(1.0, 225.0),
    ]
}

fn limb(letter: u8) -> Option<Limb> {
    match letter {
        b'H' => Some(Limb::Head),
        b'T' => Some(Limb::Torso),
        b'A' => Some(Limb::Arms),
        b'L' => Some(Limb::Legs),
        _ => None,
    }
}

/// The whole body in as few boxes as rows of the same width allow.
fn parts() -> Vec<Part> {
    let half = HALF[0].len();
    let wide = half * 2 - 1;
    let at = |x: usize, y: usize| {
        let row = HALF.get(y)?.as_bytes();
        limb(*row.get(if x < half {
            x
        } else {
            wide.checked_sub(x + 1)?
        })?)
    };
    let pixel = |x: usize, y: usize| {
        let own = at(x, y)?;
        let beside = [
            at(x + 1, y),
            x.checked_sub(1).and_then(|x| at(x, y)),
            at(x, y + 1),
            y.checked_sub(1).and_then(|y| at(x, y)),
        ];
        Some((own, beside.iter().any(|other| *other != Some(own))))
    };
    let mut parts: Vec<Part> = Vec::new();
    for y in 0..HALF.len() {
        let mut x = 0;
        while x < wide {
            let Some((limb, is_edge)) = pixel(x, y) else {
                x += 1;
                continue;
            };
            let same = (x..wide).take_while(|x| pixel(*x, y) == Some((limb, is_edge)));
            let count = same.count();
            let area = Area {
                x: AT.0 + x as f32,
                y: AT.1 + y as f32,
                wide: count as f32,
                high: 1.0,
            };
            // It goes on what is right above it, if that is as wide.
            let above = parts.iter_mut().find(|part| {
                let Area { x, y, wide, high } = part.area;
                (part.limb, part.is_edge) == (limb, is_edge)
                    && (x, wide, y + high) == (area.x, area.wide, area.y)
            });
            match above {
                Some(part) => part.area.high += 1.0,
                None => parts.push(Part {
                    limb,
                    is_edge,
                    area,
                }),
            }
            x += count;
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pixel_of_the_body_is_drawn_once() {
        let letters = HALF.iter().map(|row| {
            let own = row.bytes().filter(|letter| *letter != b'.').count();
            own * 2 - usize::from(!row.ends_with('.'))
        });
        let drawn = parts();
        let drawn: f32 = drawn.iter().map(|p| p.area.wide * p.area.high).sum();
        assert_eq!(drawn as usize, letters.sum::<usize>());
        assert!(parts().len() < 160, "{}", parts().len());
        assert!(HALF.iter().all(|row| row.len() == HALF[0].len()));
    }

    #[test]
    fn a_limb_goes_from_green_to_red_and_then_dark() {
        let [_, whole] = colors(1.0, 0.0);
        let [_, bad] = colors(0.1, 0.0);
        assert!(whole.g > whole.r && bad.r > bad.g * 2);
        assert!(colors(0.4, 0.0)[0].a > colors(0.9, 0.0)[0].a, "it fills up");
        assert_eq!(colors(0.0, 0.0), USELESS);
        assert!(colors(1.0, 1.0)[1].r > 200, "it was just hit");
    }
}
