use anyhow::{Context, Result, ensure};
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;
use serde_json::Value;

use super::file;
use crate::config::paths;

/// The longest that a name and what is said of a map can be, so that they fit in the picture.
const NAME: usize = 12;
const SAYS: usize = 40;
/// Between these, a dot and its name are seen in a picture of any shape.
const ACROSS: [f32; 2] = [0.2, 0.66];
const DOWN: [f32; 2] = [0.12, 0.84];

/// `maps/<id>.json`: somewhere a raid can be.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    pub says: String,
    /// Where it is in the picture of the region, from the left and from the top, from 0 to 1.
    pub place: [f32; 2],
    /// The full ids of others that a way leads to.
    #[serde(default)]
    pub roads: Vec<String>,
    /// What builds it. Without one, nobody can go there yet.
    pub level: Option<String>,
    /// The full id of who comes there.
    pub raid: Option<String>,
    #[serde(default)]
    pub air: Air,
}

/// What one sees by, and through.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    /// The light that comes from everywhere: how much red, green and blue. 1.0 is as bright as
    /// things are painted.
    pub light: [f32; 3],
    pub fog: Fog,
    pub moon: Option<Moon>,
    /// Without one, there is a ceiling.
    pub sky: Option<Sky>,
    /// How loud the wind is, from 0, not to be heard, to 1.
    #[serde(default)]
    pub wind: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fog {
    pub color: [u8; 3],
    /// Where it starts and where it hides everything, in metres.
    pub from: f32,
    pub to: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moon {
    pub color: [f32; 3],
    /// The way to it: right, up and back.
    pub from: [f32; 3],
}

impl Moon {
    /// The same way, one long.
    pub fn towards(&self) -> Vec3 {
        let [x, y, z] = self.from;
        Vec3::new(x, y, z).normalized()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sky {
    /// Its colour straight up. Down at the horizon it is that of the fog.
    pub top: [u8; 3],
    #[serde(default)]
    pub stars: u16,
}

impl Default for Air {
    /// Indoors: near-black with a sick green.
    fn default() -> Self {
        Self {
            light: [0.12, 0.155, 0.135],
            fog: Fog {
                color: [9, 15, 11],
                from: 2.0,
                to: 13.0,
            },
            moon: None,
            sky: None,
            wind: 0.0,
        }
    }
}

impl Air {
    fn check(&self) -> Result<()> {
        let bright = |light: [f32; 3]| light.iter().all(|n| (0.0..=2.0).contains(n));
        ensure!(bright(self.light), "light has to be from 0 to 2");
        ensure!(
            (0.0..=1.0).contains(&self.wind),
            "wind has to be from 0 to 1"
        );
        let Fog { from, to, .. } = self.fog;
        ensure!(
            0.0 <= from && from < to && to <= 200.0,
            "fog has to begin before it hides everything, within 200 metres"
        );
        if let Some(Moon { color, from }) = self.moon {
            ensure!(bright(color), "moon: color has to be from 0 to 2");
            let is_up = from.iter().all(|n| n.is_finite()) && from[1] > 0.0;
            ensure!(is_up, "moon: from has to be above the ground");
        }
        if let Some(sky) = self.sky {
            ensure!(sky.stars <= 2000, "sky: stars are at most 2000");
        }
        Ok(())
    }
}

impl Map {
    /// From `maps/<id>.json` in the core pack.
    pub fn load(id: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(format!("maps/{id}.json"));
        let map: Self = file::json(&path)?;
        map.check(id)
            .with_context(|| format!("{} is broken", path.display()))?;
        Ok(map)
    }

    fn check(&self, id: &str) -> Result<()> {
        ensure!(self.id == id, "id is not the file's name");
        for (field, words, most) in [("name", &self.name, NAME), ("says", &self.says, SAYS)] {
            ensure!(
                (1..=most).contains(&words.len()),
                "{field}: {words:?} has to have from 1 to {most} letters"
            );
        }
        for (at, [low, high]) in self.place.iter().zip([ACROSS, DOWN]) {
            ensure!(
                (low..=high).contains(at),
                "place: {at} is not from {low} to {high}"
            );
        }
        ensure!(
            self.level.is_some() == self.raid.is_some(),
            "a level needs a raid, and a raid a level"
        );
        self.air.check().context("air")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mistakes_are_named() {
        let good = r#"{"id": "one", "name": "One", "says": "A.", "place": [0.5, 0.5],
            "level": "factory", "raid": "core:factory",
            "air": {"light": [0.1, 0.1, 0.1], "fog": {"color": [1, 2, 3], "from": 2, "to": 13},
            "moon": {"color": [0.1, 0.1, 0.1], "from": [1, 1, 0]}}}"#;
        let read = |text: &str| -> Result<()> { serde_json::from_str::<Map>(text)?.check("one") };
        read(good).unwrap();
        for (from, to, named) in [
            ("\"one\"", "\"two\"", "id"),
            ("\"One\"", "\"A name that is too long\"", "name"),
            ("[0.5, 0.5]", "[0.9, 0.5]", "place"),
            ("\"raid\": \"core:factory\",", "", "raid"),
            ("\"to\": 13", "\"to\": 1", "fog"),
            ("[1, 1, 0]", "[1, 0, 0]", "moon"),
            ("\"light\"", "\"lite\"", "lite"),
        ] {
            let error = format!("{:#}", read(&good.replace(from, to)).unwrap_err());
            assert!(error.contains(named), "{to}: {error}");
        }
    }
}
