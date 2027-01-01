//! How the pieces of a model move over time.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;

use crate::utils::rotation::Rotation;

/// Three numbers at a moment, in seconds.
type Key = (f32, [f32; 3]);

/// As the voxel editor writes it, with z up.
#[derive(Clone, Debug, Deserialize)]
pub struct Clip {
    #[serde(rename = "duration")]
    seconds: f32,
    tracks: Vec<Track>,
    #[serde(default)]
    markers: Vec<Marker>,
}

#[derive(Clone, Debug, Deserialize)]
struct Track {
    part: String,
    /// In degrees around x, then y, then z.
    #[serde(default)]
    keys: Vec<Key>,
    /// In voxels.
    #[serde(default)]
    moves: Vec<Key>,
}

#[derive(Clone, Debug, Deserialize)]
struct Marker {
    name: String,
    at: f32,
}

/// Where something is, compared with where it is at rest: first turned around the origin,
/// and then moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub turn: Rotation,
    pub by: Vec3,
}

impl Placed {
    pub const AT_REST: Self = Self {
        turn: Rotation::NONE,
        by: Vec3::ZERO,
    };

    pub fn put(self, at: Vec3) -> Vec3 {
        self.turn.turn(at) + self.by
    }

    /// Together with what it is on.
    pub fn on(self, parent: Self) -> Self {
        Self {
            turn: self.turn.then(parent.turn),
            by: parent.put(self.by),
        }
    }
}

impl Clip {
    /// Its tracks are of `pieces`, and its keys in order.
    pub(super) fn check(&self, pieces: &BTreeMap<&str, usize>) -> Result<()> {
        let within = |at: f32| (0.0..=self.seconds).contains(&at);
        ensure!(self.seconds > 0.0, "its duration is not more than 0");
        for Track { part, keys, moves } in &self.tracks {
            ensure!(
                pieces.contains_key(part.as_str()),
                "there is no part {part}"
            );
            for keys in [keys, moves] {
                let sorted = keys.windows(2).all(|pair| pair[0].0 <= pair[1].0);
                let all = keys.iter().all(|(at, _)| within(*at));
                ensure!(sorted && all, "the keys of {part} are out of order");
            }
        }
        for Marker { name, at } in &self.markers {
            ensure!(within(*at), "{name} is outside of it");
        }
        Ok(())
    }

    /// One that lasts as long and moves nothing yet.
    pub(super) fn empty(&self) -> Self {
        Self {
            seconds: self.seconds,
            tracks: Vec::new(),
            markers: Vec::new(),
        }
    }

    /// Move a piece of that name as `of` moves `piece`, which lasts as long.
    pub(super) fn take(&mut self, of: &Self, piece: &str, as_name: &str) {
        let tracks = of.tracks.iter().filter(|track| track.part == piece);
        self.tracks.extend(tracks.map(|track| Track {
            part: as_name.into(),
            ..track.clone()
        }));
    }

    pub fn seconds(&self) -> f32 {
        self.seconds
    }

    pub fn marker(&self, name: &str) -> Result<f32> {
        let marker = self.markers.iter().find(|marker| marker.name == name);
        marker
            .map(|marker| marker.at)
            .with_context(|| format!("there is no marker {name}"))
    }

    /// How a piece is turned around its joint at a moment, and how far it is moved. None if
    /// this clip has nothing to say about it.
    pub fn moved(&self, piece: &str, seconds: f32) -> Option<Placed> {
        let track = self.tracks.iter().find(|track| track.part == piece)?;
        // The editor's z is up and its y ahead; here up is y, and ahead -z.
        let [x, y, z] = between(&track.keys, seconds);
        let turn = Rotation::about(0, x)
            .then(Rotation::about(2, -y))
            .then(Rotation::about(1, z));
        let [x, y, z] = between(&track.moves, seconds);
        let by = Vec3::new(x, z, -y);
        Some(Placed { turn, by })
    }
}

/// Evenly from each key to the next.
fn between(keys: &[Key], at: f32) -> [f32; 3] {
    let next = keys.partition_point(|(key, _)| *key <= at);
    match (next.checked_sub(1).map(|last| keys[last]), keys.get(next)) {
        (None, None) => [0.0; 3],
        (Some((_, stays)), None) | (None, Some(&(_, stays))) => stays,
        (Some((from, a)), Some(&(to, b))) => {
            let part = (at - from) / (to - from);
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_evenly_from_key_to_key() {
        let keys = [(1.0, [0.0; 3]), (2.0, [4.0, 0.0, 0.0]), (2.0, [8.0; 3])];
        let x = |at| between(&keys, at)[0];
        assert_eq!(
            [x(0.0), x(1.0), x(1.5), x(2.0), x(9.0)],
            [0.0, 0.0, 2.0, 8.0, 8.0]
        );
        assert_eq!(between(&[], 1.0), [0.0; 3]);
    }

    #[test]
    fn what_is_on_something_goes_along() {
        let parent = Placed {
            turn: Rotation::about(0, 90.0),
            by: Vec3::new(0.0, 0.0, 5.0),
        };
        let child = Placed {
            turn: Rotation::NONE,
            by: Vec3::new(0.0, 1.0, 0.0),
        };
        let at = child.on(parent).put(Vec3::ZERO);
        assert!((at - Vec3::new(0.0, 0.0, 6.0)).length() < 1e-5, "{at:?}");
    }
}
