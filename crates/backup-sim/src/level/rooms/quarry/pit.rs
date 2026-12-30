//! The pit: a stair of rock faces that winds down like a screw with two threads. Each thread is a
//! road, and half way down from one to the next there is a ledge.

use super::lay::*;
use super::{Spot, between};
use crate::level::BLOCK_SIZE;
use crate::level::rooms::terrain::{noise, rise};
use crate::utils::angle::Turn;

/// How deep it is, in metres.
const DEEP: f32 = (RIM - BOTTOM) as f32 * BLOCK_SIZE;
/// So much of the way from its edge to its foot lies between one road and the next.
const APART: f32 = 0.5 / TURNS;
/// A rock face leans out by so much from its foot to its top, in metres.
const LEANS: f32 = 0.7;

/// What a place in the pit is a part of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Around,
    Road,
    Ledge,
    Face,
    Scree,
    Bottom,
}

pub struct Place {
    pub part: Part,
    /// How high it is, in metres.
    pub high: f32,
}

fn around(spot: Spot) -> Turn {
    Turn::towards(spot[0] - PIT[0], spot[1] - PIT[1]).unwrap_or_default()
}

fn varied(far: f32, by: &[(f32, u16, f32)], turn: Turn) -> f32 {
    let each = by.iter().map(|(by, times, from)| {
        let (_, cos) = Turn(
            turn.0
                .wrapping_sub(Turn::from_degrees(*from).0)
                .wrapping_mul(*times),
        )
        .sin_cos();
        by * cos
    });
    far + each.sum::<f32>()
}

/// How far the edge and the foot are from the middle, on the side a spot is on.
pub fn ends(spot: Spot) -> [f32; 2] {
    let turn = around(spot);
    [
        varied(EDGE, &EDGE_VARIES, turn),
        varied(FOOT, &FOOT_VARIES, turn),
    ]
}

/// How far a spot is from the middle of a scree that goes down there, less half of its width.
fn from_scree(spot: Spot) -> f32 {
    let far = between(spot, PIT);
    let each = SCREES.iter().map(|(degrees, [from, to])| {
        let (sin, cos) = Turn::from_degrees(*degrees).sin_cos();
        let far = far.clamp(*from, *to);
        between(spot, [PIT[0] + sin * far, PIT[1] - cos * far])
    });
    each.fold(f32::INFINITY, f32::min) - SCREE - (noise(spot, 4.0, 40) - 0.5) * 3.0
}

/// How high the rock is that was left standing in the middle, in metres, if a spot is on it.
fn stump(spot: Spot) -> Option<f32> {
    let far = between(spot, STUMP) + (noise(spot, 6.0, 44) - 0.5) * 7.0;
    let (low, high) = (BOTTOM as f32 * BLOCK_SIZE, STUMP_HIGH as f32 * BLOCK_SIZE);
    let share = match STUMP_WIDE - far {
        n if n < 0.0 => return None,
        n if n < 2.5 => 0.3,
        n if n < 4.5 => 0.68,
        _ => 1.0,
    };
    Some(low + (high - low) * share + (noise(spot, 3.0, 45) - 0.5) * 2.0)
}

pub fn at(spot: Spot) -> Place {
    if let Some(high) = stump(spot) {
        return Place {
            part: Part::Face,
            high,
        };
    }
    let rim = RIM as f32 * BLOCK_SIZE;
    let [edge, foot] = ends(spot);
    let far = between(spot, PIT);
    let wide = edge - foot;
    let down = (edge - far) / wide;
    let turn = f32::from(around(spot).0.wrapping_sub(Turn::from_degrees(BEGINS).0)) / 65536.0;
    // So many roads further in than where the first one is on this side.
    let roads = (down - turn / TURNS) / APART;
    let road = (roads + 0.5).floor();
    let metre = 1.0 / (APART * wide);
    // From the middle of the nearest road, in metres: further down is more.
    let off = (roads - road) / metre;
    let half = 0.5 / metre;
    let (part, step) = if off.abs() <= ROAD {
        (Part::Road, 0.0)
    } else if off.abs() >= half - LEDGE {
        (Part::Ledge, 0.5)
    } else {
        // The face stands somewhere between the two, not in one line.
        let room = half - LEDGE - ROAD;
        let past = off.abs() - ROAD;
        let stands = LEANS + noise(spot, 9.0, 41) * (room - LEANS * 2.0).max(0.0);
        let stands = if off > 0.0 {
            stands.min(room * 0.45)
        } else {
            stands.max(room * 0.5)
        };
        let up = rise(stands - LEANS / 2.0, stands + LEANS / 2.0, past);
        let part = match up {
            n if n < 0.02 => Part::Road,
            n if n > 0.98 => Part::Ledge,
            _ => Part::Face,
        };
        (part, 0.5 * up)
    };
    let loose = rise(1.2, -1.2, from_scree(spot));
    let even = (off.abs() - ROAD).max(0.0) / (half - ROAD) * 0.5;
    let is_scree = loose > 0.5 && off.abs() > ROAD;
    let step = (step + (even - step) * loose) * if off < 0.0 { -1.0 } else { 1.0 };
    let deep = (turn / TURNS + (road + step) * APART) * DEEP;
    let part = match part {
        _ if deep <= 0.0 => Part::Around,
        _ if deep >= DEEP - 0.01 => Part::Bottom,
        _ if is_scree => Part::Scree,
        part => part,
    };
    Place {
        part,
        high: rim - deep.clamp(0.0, DEEP),
    }
}
