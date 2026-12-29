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
    /// What lies low over water.
    pub mist: Option<Mist>,
    /// How those look that lie on a mountain. Where they are is a matter of the level.
    pub clouds: Option<Clouds>,
    /// What it is like where no daylight gets to. Without it, that is as bright as outdoors.
    pub inside: Option<Inside>,
    /// How much dust or mist there is for light to be seen in, from 0, clear, to 1.
    #[serde(default = "thick")]
    pub thick: f32,
    /// Where it is different.
    #[serde(default)]
    pub places: Places,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mist {
    /// Its height, and over how many metres it fades there.
    pub up_to: f32,
    pub fades: f32,
    /// How much of what is far away it hides, from 0 to 1.
    pub hides: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clouds {
    /// Their colour from above. From below they are duller.
    pub color: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inside {
    pub light: [f32; 3],
    pub fog: Fog,
}

/// Where a map does not say it: a beam is seen, but one has to look for it.
fn thick() -> f32 {
    0.25
}

/// The most that can be thicker or thinner in one map. `air.glsl` has room for as many.
const PLACES: usize = 8;

/// Later ones count for more where they overlap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(try_from = "Vec<Place>")]
pub struct Places([Option<Place>; PLACES]);

/// Air that is thicker or thinner than elsewhere. It becomes like the rest within a metre.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// Its lowest and its highest corner, in metres: x, up and z.
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub thick: f32,
}

impl Places {
    pub fn iter(&self) -> impl Iterator<Item = &Place> + Clone {
        self.0.iter().flatten()
    }
}

impl TryFrom<Vec<Place>> for Places {
    type Error = String;

    fn try_from(all: Vec<Place>) -> Result<Self, String> {
        if all.len() > PLACES {
            return Err(format!("there can be at most {PLACES} places"));
        }
        let mut all = all.into_iter();
        Ok(Self(std::array::from_fn(|_| all.next())))
    }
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
            mist: None,
            clouds: None,
            inside: None,
            thick: thick(),
            places: Places::default(),
        }
    }
}

/// Nothing is drawn further off than this, in metres.
const FURTHEST: f32 = 500.0;

impl Fog {
    fn check(&self) -> Result<()> {
        let Self { from, to, .. } = *self;
        ensure!(
            0.0 <= from && from < to && to <= FURTHEST,
            "fog has to begin before it hides everything, within {FURTHEST} metres"
        );
        Ok(())
    }
}

impl Air {
    /// The same for whoever stands where so much of the daylight gets to, from 0 to 1.
    pub fn with_daylight(&self, day: f32) -> Self {
        let Some(inside) = self.inside else {
            return *self;
        };
        let mix = |dark: f32, bright: f32| dark + (bright - dark) * day;
        let (dark, bright) = (inside.fog, self.fog);
        let color = std::array::from_fn(|i| {
            mix(f32::from(dark.color[i]), f32::from(bright.color[i])) as u8
        });
        Self {
            fog: Fog {
                color,
                from: mix(dark.from, bright.from),
                to: mix(dark.to, bright.to),
            },
            mist: self.mist.map(|mist| Mist {
                hides: mist.hides * day,
                ..mist
            }),
            ..*self
        }
    }

    fn check(&self) -> Result<()> {
        let bright = |light: [f32; 3]| light.iter().all(|n| (0.0..=2.0).contains(n));
        ensure!(bright(self.light), "light has to be from 0 to 2");
        ensure!(
            (0.0..=1.0).contains(&self.wind),
            "wind has to be from 0 to 1"
        );
        self.fog.check()?;
        if let Some(Mist { fades, hides, .. }) = self.mist {
            ensure!(
                fades > 0.0 && (0.0..=1.0).contains(&hides),
                "mist: fades has to be more than 0, and hides from 0 to 1"
            );
        }
        if let Some(Inside { light, fog }) = self.inside {
            ensure!(bright(light), "inside: light has to be from 0 to 2");
            fog.check().context("inside")?;
        }
        if let Some(Moon { color, from }) = self.moon {
            ensure!(bright(color), "moon: color has to be from 0 to 2");
            let is_up = from.iter().all(|n| n.is_finite()) && from[1] > 0.0;
            ensure!(is_up, "moon: from has to be above the ground");
        }
        if let Some(sky) = self.sky {
            ensure!(sky.stars <= 2000, "sky: stars are at most 2000");
        }
        let mut thick = self.places.iter().map(|place| place.thick);
        ensure!(
            thick.all(|n| (0.0..=1.0).contains(&n)) && (0.0..=1.0).contains(&self.thick),
            "thick has to be from 0 to 1"
        );
        for Place { from, to, .. } in self.places.iter() {
            ensure!(
                from.iter().zip(to).all(|(from, to)| from < to),
                "places: from has to be lower than to, in all three"
            );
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
            "moon": {"color": [0.1, 0.1, 0.1], "from": [1, 1, 0]},
            "mist": {"up_to": 2, "fades": 1, "hides": 0.5},
            "inside": {"light": [0, 0, 0], "fog": {"color": [1, 2, 3], "from": 1, "to": 9}},
            "thick": 0.5, "places": [{"from": [1, 0, 1], "to": [2, 3, 4], "thick": 0.9}]}}"#;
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
            ("\"hides\": 0.5", "\"hides\": 5", "mist"),
            ("\"to\": 9", "\"to\": 0", "inside"),
            ("0.5, \"places", "1.5, \"places", "thick"),
            ("0.9}", "-1}", "thick"),
            ("[2, 3, 4]", "[2, 0, 4]", "places"),
        ] {
            let error = format!("{:#}", read(&good.replace(from, to)).unwrap_err());
            assert!(error.contains(named), "{to}: {error}");
        }
    }

    /// Maps from before there was dust do not say anything of it.
    #[test]
    fn air_is_as_thick_as_the_map_says() {
        let read = |rest: &str| {
            let fog = r#""fog": {"color": [1, 2, 3], "from": 2, "to": 13}"#;
            serde_json::from_str::<Air>(&format!("{{\"light\": [0.1, 0.1, 0.1], {fog}{rest}}}"))
        };
        let old = read("").unwrap();
        assert_eq!(old.thick, Air::default().thick);
        assert_eq!(old.places.iter().count(), 0);
        let place = r#"{"from": [1, 0, 1], "to": [2, 3, 4], "thick": 0.9}"#;
        let new = read(&format!(r#", "thick": 0, "places": [{place}]"#)).unwrap();
        assert_eq!(new.thick, 0.0);
        let thick: Vec<f32> = new.places.iter().map(|place| place.thick).collect();
        assert_eq!(thick, [0.9]);
        let many = [place; PLACES + 1].join(", ");
        let error = read(&format!(r#", "places": [{many}]"#)).unwrap_err();
        assert!(error.to_string().contains("at most 8"), "{error}");
    }
}
