//! Cars that somebody has left: what kinds there are, and how large each part of them is.
//!
//! They stand any way around and do not fill blocks. Shots, eyes and bodies are stopped by the
//! same few boxes, which are as large as what is drawn: one sees and shoots over a bonnet, below
//! a car and between its wheels.

mod hull;

pub use hull::Hull;

use super::upright::Upright;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarKind {
    Saloon,
    /// Short, with its boot behind a door.
    Hatchback,
    Van,
    Lorry,
}

/// From and up to, in metres from the middle of the car on the ground: to its right, up, and
/// back.
pub type Part = ([f32; 3], [f32; 3]);

/// Something of it that bodies run into: its width and where it begins and ends, in metres from
/// the middle of the car back, and how high it is in blocks.
type Footing = (f32, [f32; 2], i32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    pub kind: CarKind,
    /// Below its middle, on the ground.
    pub at: Vec3,
    /// Where its front points.
    pub facing: Turn,
    /// Which of the colours of its kind it has.
    pub paint: u8,
}

/// A pair of wheels, so far from the middle of the car back, below its body.
const fn wheels(wide: f32, thick: f32, back: f32, high: f32) -> [Part; 2] {
    let half = wide / 2.0;
    // Those of a lorry are larger.
    let long = if high > 0.35 { 0.4 } else { 0.24 };
    [
        ([-half, 0.0, back - long], [thick - half, high, back + long]),
        ([half - thick, 0.0, back - long], [half, high, back + long]),
    ]
}

const SALOON: [Part; 7] = {
    let [a, b] = wheels(1.76, 0.24, -1.36, 0.24);
    let [c, d] = wheels(1.76, 0.24, 1.36, 0.24);
    [
        ([-0.88, 0.24, -2.2], [0.88, 0.96, 2.2]),
        ([-0.8, 0.96, -0.92], [0.8, 1.2, 1.56]),
        ([-0.72, 1.2, -0.6], [0.72, 1.44, 1.24]),
        a,
        b,
        c,
        d,
    ]
};
const HATCHBACK: [Part; 7] = {
    let [a, b] = wheels(1.68, 0.24, -1.2, 0.24);
    let [c, d] = wheels(1.68, 0.24, 1.2, 0.24);
    [
        ([-0.84, 0.24, -1.92], [0.84, 0.96, 1.92]),
        ([-0.76, 0.96, -0.72], [0.76, 1.2, 1.84]),
        ([-0.68, 1.2, -0.4], [0.68, 1.52, 1.68]),
        a,
        b,
        c,
        d,
    ]
};
const VAN: [Part; 7] = {
    let [a, b] = wheels(1.92, 0.24, -1.68, 0.32);
    let [c, d] = wheels(1.92, 0.24, 1.6, 0.32);
    [
        ([-0.96, 0.32, -2.56], [0.96, 1.12, 2.56]),
        ([-0.96, 1.12, -1.76], [0.96, 1.6, 2.56]),
        ([-0.96, 1.6, -1.44], [0.96, 2.4, 2.56]),
        a,
        b,
        c,
        d,
    ]
};
const LORRY: [Part; 9] = {
    let [a, b] = wheels(2.4, 0.32, -2.88, 0.4);
    let [c, d] = wheels(2.24, 0.4, 2.56, 0.64);
    [
        ([-1.2, 0.4, -4.0], [1.2, 1.44, -2.08]),
        ([-1.2, 1.44, -3.84], [1.2, 2.64, -2.08]),
        // Below its box there is not much but a frame.
        ([-0.48, 0.64, -2.08], [0.48, 1.04, 4.0]),
        ([-1.2, 1.04, -1.84], [1.2, 3.36, 4.0]),
        a,
        b,
        c,
        d,
        // The tank below it.
        ([0.48, 0.48, -1.2], [1.04, 1.04, 0.16]),
    ]
};

impl CarKind {
    pub const ALL: [Self; 4] = [Self::Saloon, Self::Hatchback, Self::Van, Self::Lorry];
    /// How many colours there are of each.
    pub const PAINTS: u32 = 3;

    /// The boxes that it is made of. Its model is as large.
    pub fn parts(self) -> &'static [Part] {
        match self {
            Self::Saloon => &SALOON,
            Self::Hatchback => &HATCHBACK,
            Self::Van => &VAN,
            Self::Lorry => &LORRY,
        }
    }

    /// Its width and length.
    pub fn size(self) -> [f32; 2] {
        match self {
            Self::Saloon => [1.76, 4.4],
            Self::Hatchback => [1.68, 3.84],
            Self::Van => [1.92, 5.12],
            Self::Lorry => [2.4, 8.0],
        }
    }

    /// Nobody gets under it, and whoever is on it stands on a height that is whole in blocks.
    fn footings(self) -> &'static [Footing] {
        match self {
            Self::Saloon => &[(1.76, [-2.2, 2.2], 2), (1.6, [-0.76, 1.4], 3)],
            Self::Hatchback => &[(1.68, [-1.92, 1.92], 2), (1.52, [-0.56, 1.76], 3)],
            Self::Van => &[(1.92, [-2.56, 2.56], 2), (1.92, [-1.6, 2.56], 5)],
            Self::Lorry => &[(2.4, [-4.0, -2.08], 5), (2.4, [-2.08, 4.0], 7)],
        }
    }

    /// What of the pack says what is in it, by name.
    pub fn container(self) -> &'static str {
        match self {
            Self::Saloon | Self::Hatchback => "car",
            Self::Van => "van",
            Self::Lorry => "lorry",
        }
    }
}

impl Car {
    /// Where its front points, and its right side, both one long.
    pub fn axes(&self) -> [Vec3; 2] {
        let (sin, cos) = self.facing.sin_cos();
        [Vec3::new(sin, 0.0, -cos), Vec3::new(cos, 0.0, sin)]
    }

    /// Where something is that is so far to its right, up and back.
    pub fn place(&self, [right, up, back]: [f32; 3]) -> Vec3 {
        let [ahead, side] = self.axes();
        self.at + side * right + ahead * -back + Vec3::new(0.0, up, 0.0)
    }

    /// What bodies run into.
    pub fn uprights(&self) -> impl Iterator<Item = Upright> + '_ {
        self.kind.footings().iter().map(|(wide, [from, to], high)| {
            let foot = self.place([0.0, 0.0, (from + to) / 2.0]);
            let top = self.at.y + *high as f32 * super::BLOCK_SIZE;
            Upright::oblong(foot, top, [*wide, to - from], self.facing)
        })
    }
}
