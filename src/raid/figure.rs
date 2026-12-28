//! How one's body is, at the top left or with numbers in the inventory: an outline of it in which every limb has the colour of
//! what is left of it, as on a picture of warmth. It is seen from behind, as one is oneself: the
//! left arm is on the left.

use backup_sim::health::{Health, Limb};
use beam::Color;

use crate::menus::stash::digits;
use crate::menus::{Area, Boxes};

/// The left half of a body, with the middle column last. Each letter is a limb, and the right
/// ones are on the other half.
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
    "AAA...LLLLLT",
    "AAA...LLLLLT",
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
/// What is behind it in the inventory, under the tiles of what is searched.
const PANEL: Area = Area {
    x: 13.0,
    y: 166.0,
    wide: 92.0,
    high: 49.0,
};
const BEHIND: Color = Color::new(10, 14, 12, 225);
/// Where the number of each limb is, from the first pixel of the body: beside it, and for the torso
/// on it.
const NUMBERS: [(Limb, f32, f32); Limb::COUNT] = [
    (Limb::Head, 17.0, 1.0),
    (Limb::Torso, 7.0, 13.0),
    (Limb::LeftArm, -8.0, 13.0),
    (Limb::RightArm, 22.0, 13.0),
    (Limb::LeftLeg, -4.0, 33.0),
    (Limb::RightLeg, 18.0, 33.0),
];
/// The room for a number of two digits.
const NUMBER: (f32, f32) = (9.0, 5.0);
/// Of the number on the torso, and of a limb with nothing left.
const LIGHT: Color = Color::rgb(232, 232, 212);
/// Seconds for which a limb is bright after a hit.
const BRIGHT: f32 = 0.6;
/// The colour of a weak limb, which is one that the rules call so, and those from there up to a
/// whole one, evenly.
const RED: [f32; 3] = [200.0, 24.0, 24.0];
const HEAT: [[f32; 3]; 3] = [
    [236.0, 110.0, 36.0],
    [228.0, 206.0, 64.0],
    [96.0, 214.0, 110.0],
];
/// The inside and the edge of one with nothing left: black, and still to be seen on a dark wall.
const BLACK: [[f32; 3]; 2] = [[6.0, 6.0, 7.0], [128.0, 126.0, 122.0]];
const BLACK_ALPHA: [f32; 2] = [235.0, 225.0];

/// Pixels in a row, or several such rows, of one colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    limb: Limb,
    is_edge: bool,
    area: Area,
}

/// Where it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// In a raid.
    Corner,
    /// With a number for every limb.
    Inventory,
}

impl Spot {
    /// Where its first pixel is.
    fn at(self) -> (f32, f32) {
        match self {
            Self::Corner => (9.0, 8.0),
            Self::Inventory => (47.0, 169.0),
        }
    }
}

/// All that it depends on how it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    spot: Spot,
    colors: [[Color; 2]; Limb::COUNT],
    left: [u16; Limb::COUNT],
}

pub struct Figure {
    parts: Vec<Part>,
    /// Seconds for which each limb is still bright.
    bright: [f32; Limb::COUNT],
    /// How it looks now. It is only drawn again when that changes.
    shown: Option<Look>,
}

impl Figure {
    pub fn new() -> Self {
        Self {
            parts: parts(),
            bright: [0.0; Limb::COUNT],
            shown: None,
        }
    }

    /// How many boxes it needs.
    pub fn most(&self) -> usize {
        1 + self.parts.len() + NUMBERS.len() * 2 * digits::MOST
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

    pub fn show(&mut self, health: &Health, spot: Spot, boxes: &mut Boxes) {
        let colors = Limb::ALL.map(|limb| {
            let bright = self.bright[limb as usize] / BRIGHT;
            colors(&State::of(health, limb), bright)
        });
        let left = Limb::ALL.map(|limb| health.left(limb));
        let look = Look { spot, colors, left };
        if self.shown == Some(look) {
            return;
        }
        self.shown = Some(look);
        boxes.clear();
        if spot == Spot::Inventory {
            boxes.fill(PANEL, BEHIND);
        }
        let (x, y) = spot.at();
        for part in &self.parts {
            let color = colors[part.limb as usize][usize::from(part.is_edge)];
            let area = Area {
                x: x + part.area.x,
                y: y + part.area.y,
                ..part.area
            };
            boxes.fill(area, color);
        }
        if spot == Spot::Inventory {
            for (limb, ..) in NUMBERS {
                let color = match limb {
                    Limb::Torso => LIGHT,
                    _ if health.is_broken(limb) => LIGHT,
                    _ => colors[limb as usize][1],
                };
                digits::write(boxes, number(limb), left[limb as usize], color);
            }
        }
    }

    pub fn hide(&mut self, boxes: &mut Boxes) {
        if self.shown.take().is_some() {
            boxes.clear();
        }
    }
}

/// Where the number of a limb is in the inventory.
fn number(limb: Limb) -> Area {
    let (left, top) = Spot::Inventory.at();
    let (_, x, y) = NUMBERS[limb as usize];
    Area {
        x: left + x,
        y: top + y,
        wide: NUMBER.0,
        high: NUMBER.1,
    }
}

/// How a limb is, as it is told by colours.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Broken,
    /// With this share left, from 0 to 1.
    Weak(f32),
    Better(f32),
}

impl State {
    fn of(health: &Health, limb: Limb) -> Self {
        let whole = f32::from(Health::PERSON[limb as usize]);
        let left = f32::from(health.left(limb)) / whole;
        if health.is_broken(limb) {
            Self::Broken
        } else if health.is_weak(limb, &Health::PERSON) {
            Self::Weak(left)
        } else {
            Self::Better(left)
        }
    }
}

/// Of the inside and of the edge of a limb. It is brighter just after a hit, from 1 to 0.
fn colors(state: &State, bright: f32) -> [Color; 2] {
    let color = |color: [f32; 3], strong: f32, alpha: f32| {
        let lit = color.map(|channel| (channel + (255.0 - channel) * bright * 0.8) * strong);
        let [r, g, b] = lit.map(|channel| channel as u8);
        Color::new(r, g, b, alpha as u8)
    };
    let (heat, left) = match *state {
        State::Broken => {
            let part = |i: usize| color(BLACK[i], 1.0, BLACK_ALPHA[i]);
            return [part(0), part(1)];
        }
        State::Weak(left) => (RED, left),
        State::Better(left) => {
            let weak = 1.0 / Health::WEAK as f32;
            let at = ((left - weak) / (1.0 - weak)).clamp(0.0, 1.0) * (HEAT.len() - 1) as f32;
            let low = (at as usize).min(HEAT.len() - 2);
            let mix =
                |i: usize| HEAT[low][i] + (HEAT[low + 1][i] - HEAT[low][i]) * (at - low as f32);
            (std::array::from_fn(mix), left)
        }
    };
    // The inside of a whole limb is nearly black, so that its edge is seen on any wall.
    let strong = (0.12 + 0.75 * (1.0 - left)).max(bright);
    let inside = 95.0 + 55.0 * (1.0 - left);
    [
        color(heat, strong, inside + (215.0 - inside) * bright),
        color(heat, 1.0, 225.0),
    ]
}

fn limb(letter: u8, is_right: bool) -> Option<Limb> {
    let side = usize::from(is_right);
    match letter {
        b'H' => Some(Limb::Head),
        b'T' => Some(Limb::Torso),
        b'A' => Some(Limb::ARMS[side]),
        b'L' => Some(Limb::LEGS[side]),
        _ => None,
    }
}

/// The whole body, from 0, in as few boxes as rows of the same width allow.
fn parts() -> Vec<Part> {
    let half = HALF[0].len();
    let wide = half * 2 - 1;
    let at = |x: usize, y: usize| {
        let row = HALF.get(y)?.as_bytes();
        let is_right = x >= half;
        let from_side = if is_right {
            wide.checked_sub(x + 1)?
        } else {
            x
        };
        limb(*row.get(from_side)?, is_right)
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
                x: x as f32,
                y: y as f32,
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
    fn each_side_is_a_limb_of_its_own_and_as_large_as_the_other() {
        let all = parts();
        let middle = (HALF[0].len() * 2 - 1) as f32 / 2.0;
        let size = |limb: Limb| {
            let own = all.iter().filter(move |part| part.limb == limb);
            own.map(|part| part.area.wide * part.area.high).sum::<f32>()
        };
        for [left, right] in [Limb::ARMS, Limb::LEGS] {
            assert!(size(left) > 50.0 && size(left) == size(right));
            for part in &all {
                let Area { x, wide, .. } = part.area;
                assert!(part.limb != left || x + wide < middle);
                assert!(part.limb != right || x > middle);
            }
        }
    }

    #[test]
    fn every_number_is_beside_its_own_limb_and_on_no_other() {
        let (x, y) = Spot::Inventory.at();
        let overlap = |one: &Area, other: &Area| {
            one.x < other.x + other.wide
                && other.x < one.x + one.wide
                && one.y < other.y + other.high
                && other.y < one.y + one.high
        };
        for (i, (limb, ..)) in NUMBERS.into_iter().enumerate() {
            assert_eq!(limb as usize, i);
            let own = number(limb);
            assert!(PANEL.holds((own.x, own.y)));
            assert!(PANEL.holds((own.x + own.wide, own.y + own.high)));
            let mut near = false;
            for part in parts() {
                let area = Area {
                    x: x + part.area.x,
                    y: y + part.area.y,
                    ..part.area
                };
                if limb != Limb::Torso {
                    assert!(!overlap(&own, &area), "{limb:?} on {:?}", part.limb);
                }
                let around = Area {
                    x: own.x - 3.0,
                    wide: own.wide + 6.0,
                    ..own
                };
                near |= part.limb == limb && overlap(&around, &area);
            }
            assert!(near, "{limb:?} is too far away");
        }
    }

    #[test]
    fn what_is_behind_it_is_off_the_places_of_what_is_worn() {
        for slot in backup_sim::stash::Slot::ALL {
            let area = crate::menus::stash::layout::slot(slot).0;
            let beside = PANEL.x >= area.x + area.wide || PANEL.x + PANEL.wide <= area.x;
            let below = PANEL.y >= area.y + area.high || PANEL.y + PANEL.high <= area.y;
            assert!(beside || below, "{slot:?}");
        }
    }

    #[test]
    fn a_limb_goes_from_green_to_red_and_then_black() {
        let at = |left| {
            let mut health = Health::default();
            health.left[Limb::Torso as usize] = left;
            let state = State::of(&health, Limb::Torso);
            let is_weak = health.is_weak(Limb::Torso, &Health::PERSON);
            (state, is_weak, colors(&state, 0.0))
        };
        let [_, whole] = at(90).2;
        assert!(whole.g > whole.r);
        assert!(at(36).2[0].a > at(80).2[0].a, "it fills up");
        // It is red exactly where the rules say that it is weak.
        for left in 1..=90 {
            let (_, is_weak, [_, edge]) = at(left);
            assert_eq!(is_weak, edge.r / 4 > edge.g, "{left}: {edge:?}");
            assert_eq!(is_weak, left <= 22, "{left}");
        }
        assert!(
            colors(&State::Better(1.0), 1.0)[1].r > 200,
            "it was just hit"
        );
    }

    #[test]
    fn a_broken_limb_is_black_with_an_edge() {
        let (state, is_weak, [inside, edge]) = {
            let mut health = Health::default();
            health.left[Limb::LeftLeg as usize] = 0;
            let state = State::of(&health, Limb::LeftLeg);
            let is_weak = health.is_weak(Limb::LeftLeg, &Health::PERSON);
            (state, is_weak, colors(&state, 0.0))
        };
        assert_eq!((state, is_weak), (State::Broken, false));
        assert!(inside.r.max(inside.g).max(inside.b) < 12 && inside.a > 200);
        assert!(edge.r.min(edge.g).min(edge.b) > 100 && edge.r - edge.b < 10);
        assert!(colors(&state, 1.0)[0].r > 200, "it was just hit");
    }
}
