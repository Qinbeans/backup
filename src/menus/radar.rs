//! The radar diagram: how much there is of several things, each along its own axis. It is
//! drawn with rectangles, so it can be wherever they can.

use std::f32::consts::TAU;

use beam::Color;

use super::boxes::{Area, Fill};

/// Where it is, in pixels of the small picture.
#[derive(Clone, Copy, Debug)]
pub struct Radar {
    pub middle: (f32, f32),
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub grid: Color,
    pub fill: Color,
    pub edge: Color,
}

impl Radar {
    /// The end of an axis, or a part of the way there. The first one points up, and the
    /// others follow clockwise.
    fn point(self, axis: usize, of: usize, share: f32) -> (f32, f32) {
        let (sin, cos) = (TAU * axis as f32 / of as f32).sin_cos();
        let away = self.radius * share;
        let (x, y) = self.middle;
        ((x + sin * away).round(), (y - cos * away).round())
    }

    fn shape(self, shares: &[f32]) -> Vec<(f32, f32)> {
        let of = shares.len();
        let shares = shares.iter().enumerate();
        let points = shares.map(|(i, share)| self.point(i, of, share.clamp(0.0, 1.0)));
        points.collect()
    }

    /// Where the names of the axes go: the middle of each.
    pub fn names(self, of: usize, away: f32) -> impl Iterator<Item = (f32, f32)> {
        let around = Self {
            radius: self.radius + away,
            ..self
        };
        (0..of).map(move |axis| around.point(axis, of, 1.0))
    }

    /// `shares` are from 0, in the middle, to 1.
    pub fn draw(self, boxes: &mut impl Fill, shares: &[f32], colors: Colors) {
        let of = shares.len();
        for share in [0.5, 1.0] {
            for (a, b) in sides(&self.shape(&vec![share; of])) {
                // Every other row, so that it stays behind what matters.
                for run in line(a, b).into_iter().filter(|run| run.y % 2.0 == 0.0) {
                    boxes.fill(run, colors.grid);
                }
            }
        }
        for axis in 0..of {
            for run in line(self.middle, self.point(axis, of, 1.0)) {
                boxes.fill(run, colors.grid);
            }
        }
        let shape = self.shape(shares);
        for run in inside(&shape) {
            boxes.fill(run, colors.fill);
        }
        for (a, b) in sides(&shape) {
            for run in line(a, b) {
                boxes.fill(run, colors.edge);
            }
        }
    }

    /// Only the edge of another shape, to compare it with the one that is drawn.
    pub fn outline(self, boxes: &mut impl Fill, shares: &[f32], color: Color) {
        for (a, b) in sides(&self.shape(shares)) {
            for run in line(a, b) {
                boxes.fill(run, color);
            }
        }
    }
}

type Point = (f32, f32);

fn sides(shape: &[Point]) -> impl Iterator<Item = (Point, Point)> {
    let next = shape.iter().cycle().skip(1);
    shape.iter().copied().zip(next.copied())
}

/// A line one pixel wide, as one rectangle for each row or column that it goes through.
fn line(a: Point, b: Point) -> Vec<Area> {
    let (wide, high) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    let steps = wide.min(high);
    let along = |i: f32| {
        let part = i / (steps + 1.0);
        (a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part)
    };
    let runs = (0..=steps as u32).map(|i| {
        let (from, to) = (along(i as f32), along(i as f32 + 1.0));
        let (x, y) = (from.0.min(to.0).round(), from.1.min(to.1).round());
        let (x2, y2) = (from.0.max(to.0).round(), from.1.max(to.1).round());
        let [wide, high] = [(x2 - x).max(1.0), (y2 - y).max(1.0)];
        Area { x, y, wide, high }
    });
    runs.collect()
}

/// What is inside of a shape, row by row.
fn inside(shape: &[Point]) -> Vec<Area> {
    let ends = |pick: fn(f32, f32) -> f32, start| shape.iter().map(|p| p.1).fold(start, pick);
    let (top, bottom) = (ends(f32::min, f32::MAX), ends(f32::max, f32::MIN));
    let mut runs = Vec::new();
    let mut y = top;
    while y < bottom {
        let middle = y + 0.5;
        let crosses = sides(shape).filter(|(a, b)| (a.1 > middle) != (b.1 > middle));
        let at = crosses.map(|(a, b)| a.0 + (b.0 - a.0) * (middle - a.1) / (b.1 - a.1));
        let mut at: Vec<f32> = at.collect();
        at.sort_by(f32::total_cmp);
        for pair in at.chunks_exact(2) {
            let (x, end) = (pair[0].round(), pair[1].round());
            if end > x {
                let (wide, high) = (end - x, 1.0);
                runs.push(Area { x, y, wide, high });
            }
        }
        y += 1.0;
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADAR: Radar = Radar {
        middle: (100.0, 100.0),
        radius: 20.0,
    };

    #[test]
    fn axes_go_around_from_the_top() {
        let ends = [(100.0, 80.0), (120.0, 100.0), (100.0, 120.0), (80.0, 100.0)];
        assert_eq!(RADAR.shape(&[1.0; 4]), ends);
        assert_eq!(
            RADAR.shape(&[0.5, 2.0, 0.0, 1.0])[..2],
            [(100.0, 90.0), (120.0, 100.0)]
        );
        assert_eq!(RADAR.names(4, 5.0).last(), Some((75.0, 100.0)));
    }

    #[test]
    fn it_is_filled_to_its_edges() {
        let area = |runs: &[Area]| runs.iter().map(|run| run.wide * run.high).sum::<f32>();
        let whole = area(&inside(&RADAR.shape(&[1.0; 4])));
        assert!((whole - 800.0).abs() < 25.0, "{whole}");
        // Pulled in on one side it has a dent, and rows with two parts.
        let dented = inside(&RADAR.shape(&[1.0, 0.1, 1.0, 1.0, 1.0]));
        assert!(area(&dented) < area(&inside(&RADAR.shape(&[1.0; 5]))) * 0.85);
        assert!(inside(&RADAR.shape(&[0.0; 4])).is_empty());
    }

    #[test]
    fn lines_have_no_gaps() {
        for end in [(130.0, 104.0), (90.0, 60.0), (100.0, 130.0), (70.0, 100.0)] {
            let runs = line((100.0, 100.0), end);
            let has = |x: f32, y: f32| {
                let near = |run: &Area| {
                    (run.x - 1.0..=run.x + run.wide).contains(&x)
                        && (run.y - 1.0..=run.y + run.high).contains(&y)
                };
                runs.iter().any(near)
            };
            for i in 0..=30 {
                let part = i as f32 / 30.0;
                let at = |from: f32, to: f32| from + (to - from) * part;
                assert!(has(at(100.0, end.0), at(100.0, end.1)), "{end:?} at {part}");
            }
        }
    }
}
