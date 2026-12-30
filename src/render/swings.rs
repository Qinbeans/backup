//! What is only swung with both fists, such as a hammer: where it and the hands are at each part of a blow. Whoever
//! holds it and whoever sees that have one of their own.

use backup_sim::utils::vec3::Vec3;

use crate::content::models::Placed;
use crate::utils::rotation::Rotation;

/// How many numbers there are about how it is held.
const NUMBERS: usize = 18;
/// How far above the point `grip` of its model the left fist is, along the haft, in metres.
const LEFT: f32 = -0.035;

/// How it is held at a part of a blow, in metres. The wrists were kept straight when these were
/// worked out, which a test checks.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub part: f32,
    pub held: Held,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// The middle of the right fist.
    pub at: Vec3,
    /// From there to the head of it, and which way that strikes.
    pub haft: Vec3,
    pub face: Vec3,
    /// How far down the haft the left fist is.
    pub apart: f32,
    /// Which way the right and the left elbow would rather be. The left one is seen in a mirror.
    pub elbows: [Vec3; 2],
    /// How far their body leans ahead and turns to the left, in degrees. Nobody sees that of themselves.
    pub torso: [f32; 2],
}

pub const fn key(
    part: f32,
    at: [f32; 3],
    haft: [f32; 3],
    apart: f32,
    face: [f32; 3],
    elbows: [[f32; 3]; 2],
) -> Key {
    let [right, left] = elbows;
    Key {
        part,
        held: Held {
            at: place(at),
            haft: place(haft),
            face: place(face),
            apart,
            elbows: [place(right), place(left)],
            torso: [0.0; 2],
        },
    }
}

pub const fn place([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Key {
    /// With their body leaning ahead and turned to the left like this.
    pub const fn and_torso(mut self, lean: f32, left: f32) -> Self {
        self.held.torso = [lean, left];
        self
    }
}

impl Held {
    fn numbers(&self) -> [f32; NUMBERS] {
        let mut all = [self.apart; NUMBERS];
        let [right, left] = self.elbows;
        for (i, at) in [self.at, self.haft, self.face, right, left]
            .into_iter()
            .enumerate()
        {
            all[i * 3..][..3].copy_from_slice(&[at.x, at.y, at.z]);
        }
        all[NUMBERS - 2..].copy_from_slice(&self.torso);
        all
    }

    fn of(all: [f32; NUMBERS]) -> Self {
        let at = |i: usize| Vec3::new(all[i * 3], all[i * 3 + 1], all[i * 3 + 2]);
        Self {
            at: at(0),
            haft: at(1).normalized(),
            face: at(2),
            apart: all[15],
            elbows: [at(3), at(4)],
            torso: [all[16], all[17]],
        }
    }

    /// At this part of a blow. It never stops on its way, and never swings past where it should be.
    pub fn during(blow: &[Key], part: f32) -> Self {
        let part = part.clamp(0.0, 1.0);
        let last = blow.len() - 2;
        let i = blow
            .iter()
            .rposition(|key| key.part <= part)
            .unwrap_or(0)
            .min(last);
        let slope = |i: usize| -> [f32; NUMBERS] {
            let [a, b] = [&blow[i], &blow[i + 1]];
            let [from, to] = [a.held.numbers(), b.held.numbers()];
            std::array::from_fn(|n| (to[n] - from[n]) / (b.part - a.part))
        };
        // How fast it goes at one of them: as fast as before and after it, and not at all where it turns round.
        let speed = |i: usize| -> [f32; NUMBERS] {
            if i == 0 || i > last {
                return [0.0; NUMBERS];
            }
            let [before, after] = [slope(i - 1), slope(i)];
            std::array::from_fn(|n| match before[n] * after[n] {
                same if same > 0.0 => 2.0 * same / (before[n] + after[n]),
                _ => 0.0,
            })
        };
        let [a, b] = [&blow[i], &blow[i + 1]];
        let long = b.part - a.part;
        let u = (part - a.part) / long;
        let [from, to] = [a.held.numbers(), b.held.numbers()];
        let [leaves, comes] = [speed(i), speed(i + 1)];
        let (u2, u3) = (u * u, u * u * u);
        Self::of(std::array::from_fn(|n| {
            (2.0 * u3 - 3.0 * u2 + 1.0) * from[n]
                + (u3 - 2.0 * u2 + u) * long * leaves[n]
                + (3.0 * u2 - 2.0 * u3) * to[n]
                + (u3 - u2) * long * comes[n]
        }))
    }

    pub fn towards(&self, other: &Self, part: f32) -> Self {
        let [from, to] = [self.numbers(), other.numbers()];
        Self::of(std::array::from_fn(|n| from[n] + (to[n] - from[n]) * part))
    }

    /// The middle of each fist, the right one first.
    pub fn fists(&self) -> [Vec3; 2] {
        [self.at, self.at - self.haft * self.apart]
    }

    /// Where the point `grip` of it is if it is so many times as large as in life, and how it is turned: at rest its
    /// haft goes ahead, and it strikes down.
    pub fn whole(&self, scale: f32) -> Placed {
        let back = self.haft * -1.0;
        let up = (self.face - back * self.face.dot(back)).normalized();
        let [_, left] = self.fists();
        Placed {
            turn: Rotation::of_axes([up.cross(back), up, back]),
            by: left - self.haft * (LEFT * scale),
        }
    }
}
