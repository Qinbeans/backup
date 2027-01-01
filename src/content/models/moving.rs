//! What of a fitted sight moves: the ring that zooms a scope, and the leaves of folding irons.

use std::collections::BTreeMap;

use backup_sim::utils::vec3::Vec3;

use super::{Clip, Piece, Placed, Shape};

/// The clip of a scope's ring, from its least to its most, and the point on its lever.
pub const ZOOM: &str = "zoom";
/// The clip in which irons lie down.
const FLIP: &str = "flip";
const MOVING: [&str; 2] = [ZOOM, FLIP];

/// Whether this is a clip that a part brings along onto a gun.
pub(super) fn is_of_a_sight(clip: &str) -> bool {
    MOVING.contains(&clip)
}

/// A piece of a part that moves, before it is on a gun: with its number there.
pub(super) struct Moving {
    pub number: usize,
    pub piece: Piece,
}

impl Shape {
    /// Take out of a part what moves by itself, which leaves those pieces without a voxel here.
    pub(super) fn take_moving(&mut self) -> Vec<Moving> {
        let moves = |piece: &Piece| {
            let mut clips = MOVING.iter().filter_map(|name| self.clips.get(*name));
            clips.any(|clip| clip.moved(&piece.name, 0.0).is_some())
        };
        let numbers: Vec<_> = (0..self.pieces.len())
            .filter(|number| moves(&self.pieces[*number]))
            .collect();
        let take = |number: usize| {
            let piece = &mut self.pieces[number];
            let taken = piece.clone();
            piece.model = crate::render::voxel::Model::empty([0; 3]);
            Moving {
                number,
                piece: taken,
            }
        };
        numbers.into_iter().map(take).collect()
    }

    /// Have the clips of a part for one of its pieces, which is called `as_name` here.
    pub(super) fn take_clips(&mut self, of: &BTreeMap<String, Clip>, piece: &str, as_name: &str) {
        for name in MOVING {
            if let Some(clip) = of.get(name) {
                let all = self.clips.entry(name.into());
                all.or_insert_with(|| clip.empty())
                    .take(clip, piece, as_name);
            }
        }
    }

    /// Turn what moves of its sights. `zoomed` is how far the scope is turned, from its least to its
    /// most, and `other` how far the eye is at the second sight. Irons lie flat while the eye is at
    /// another sight on the same gun.
    pub fn turn_sights(&self, moved: &mut [Placed], [zoomed, other]: [f32; 2]) {
        for (piece, moved) in self.pieces.iter().zip(moved) {
            let is_second = self.second.as_deref().is_some_and(|second| {
                let rest = piece.name.strip_prefix(second);
                rest.is_some_and(|rest| rest.starts_with('/'))
            });
            let flat = match self.second {
                Some(_) if is_second => 1.0 - other,
                Some(_) => other,
                None => 0.0,
            };
            for (name, part) in [(ZOOM, zoomed), (FLIP, flat)] {
                let Some(clip) = self.clips.get(name) else {
                    continue;
                };
                if let Some(turned) = clip.moved(&piece.name, part * clip.seconds()) {
                    *moved = turned;
                }
            }
        }
    }

    /// Whether the grip under it that the other hand holds is beside the middle, and so leans over to
    /// that hand. One that stands in the middle is held with the palm below.
    pub fn leans(&self) -> bool {
        let beside = self.point("fore").zip(self.point("under"));
        beside.is_some_and(|(fore, under)| (fore[0] - under[0]).abs() > 0.5)
    }

    /// Where the lever on a scope's ring is when that is turned so far, and what it turns around.
    pub fn lever(&self, zoomed: f32) -> Option<[Vec3; 2]> {
        let piece = self.piece_with(ZOOM)?;
        let [x, y, z] = self.point(ZOOM)?;
        let mut moved = vec![Placed::AT_REST; self.pieces.len()];
        self.turn_sights(&mut moved, [zoomed, 0.0]);
        let placed = self.placed(&moved)[piece];
        Some([
            placed.put(Vec3::new(x, y, z)),
            placed.put(self.joint(piece)),
        ])
    }

    /// Whether this piece is one that those turn.
    pub fn is_turned_by_sights(&self, piece: &str) -> bool {
        let mut clips = MOVING.iter().filter_map(|name| self.clips.get(*name));
        clips.any(|clip| clip.moved(piece, 0.0).is_some())
    }
}
