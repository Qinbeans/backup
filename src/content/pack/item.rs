use anyhow::{Context, Result, ensure};
use backup_sim::{STEP_RATE, health};
use serde::Deserialize;
use serde_json::Value;

use super::{Muzzle, file};
use crate::config::paths;

/// `items/<id>/item.json`. Things that are fitted to guns, and armour.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    /// What is said about it to whoever looks closer.
    #[serde(default)]
    pub description: String,
    /// What a new one costs.
    pub price: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Beside this file, if it has one. Its point with the name of a place on a gun goes there, and if it
    /// has an `aim` point too, that is where one looks from then on.
    pub model: Option<String>,
    /// If a gun comes with it: which piece of that one's model it is, instead of a model of its
    /// own.
    pub part_of: Option<PartOf>,
    /// If it is a sight whose glass shows a light where the gun points.
    pub dot: Option<Dot>,
    /// If it can be switched on.
    pub shines: Option<Shines>,
    #[serde(default)]
    pub changes: Changes,
    /// If its gun fires something else with it on: a barrel of another calibre.
    pub muzzle: Option<Muzzle>,
    /// The only calibres that it goes with, if not all of them.
    #[serde(default)]
    pub calibres: Vec<String>,
    /// If it protects whoever wears it.
    pub armour: Option<Armour>,
    /// If it is worn on the hands: the folder in `arms` with how they look in it.
    pub hands: Option<String>,
    /// If it helps whoever is hurt. It is used up then.
    pub medicine: Option<Medicine>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartOf {
    /// Its full id.
    pub gun: String,
    pub piece: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Medicine {
    /// How much health it gives back in all, to what is hurt worst first.
    pub heals: u16,
    /// Whether it helps a limb that has nothing left.
    pub mends: bool,
    pub ms: u32,
}

impl Medicine {
    pub fn rules(self) -> health::Medicine {
        health::Medicine {
            heals: self.heals,
            mends: self.mends,
            takes: (self.ms * STEP_RATE).div_ceil(1000) as u16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armour {
    pub limb: Limb,
    /// In percent.
    pub stops: u8,
    /// How much damage it can stop until it is broken.
    pub holds: u16,
    /// The most that a round can pierce and still be stopped.
    pub rating: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limb {
    Head,
    Torso,
    Arms,
    Legs,
}

impl Limb {
    pub fn rules(self) -> health::Limb {
        match self {
            Self::Head => health::Limb::Head,
            Self::Torso => health::Limb::Torso,
            Self::Arms => health::Limb::Arms,
            Self::Legs => health::Limb::Legs,
        }
    }
}

/// What the rules have to know about everything that somebody wears. Two on one limb do not
/// add up: the last one counts.
pub fn armour<'a>(items: impl IntoIterator<Item = &'a Item>) -> [health::Armour; 4] {
    let mut all = [health::Armour::default(); 4];
    for worn in items.into_iter().filter_map(|item| item.armour) {
        let Armour {
            limb,
            stops,
            holds,
            rating,
        } = worn;
        all[limb.rules() as usize] = health::Armour {
            stops,
            holds,
            rating,
        };
    }
    all
}

/// What is seen in the glass of a sight.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dot {
    /// How wide and high the glass is around its `aim` point, in voxels.
    pub glass: [f32; 2],
    /// Red, green and blue.
    pub light: [u8; 3],
    /// With a ring around the dot.
    #[serde(default)]
    pub ring: bool,
}

/// A torch or a laser.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shines {
    #[serde(rename = "as")]
    pub kind: Shine,
    /// Red, green and blue.
    pub light: [u8; 3],
    /// How much further off enemies see whoever has it on.
    pub seen: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shine {
    /// Lights up what it is pointed at.
    Torch,
    /// Puts a dot there.
    Laser,
}

/// What it multiplies on its gun.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Changes {
    /// How long it takes to load a shell, and to put a magazine in.
    pub shell_ms: f32,
    pub magazine_ms: f32,
    /// How long it takes to let the slide or bolt of an empty gun go forward.
    pub slide_ms: f32,
    /// How long it takes to raise it to the eye, and to take it out.
    pub raise_ms: f32,
    pub draw_ms: f32,
    /// How far a shot throws it, and how far off shots are at the hip and at the eye.
    pub recoil: f32,
    pub hip: f32,
    pub aimed: f32,
    /// How loud a shot is, and how bright its flash.
    pub loud: f32,
    pub flash: f32,
    /// How fast what is fired leaves it.
    pub speed: f32,
}

impl Default for Changes {
    fn default() -> Self {
        Self {
            shell_ms: 1.0,
            magazine_ms: 1.0,
            slide_ms: 1.0,
            raise_ms: 1.0,
            draw_ms: 1.0,
            recoil: 1.0,
            hip: 1.0,
            aimed: 1.0,
            loud: 1.0,
            flash: 1.0,
            speed: 1.0,
        }
    }
}

impl Changes {
    pub(super) fn check(&self) -> Result<()> {
        for (field, by) in self.all() {
            // Only a shot can be without a sound or a flash.
            let least = if matches!(field, "loud" | "flash") {
                0.0
            } else {
                0.1
            };
            ensure!(
                (least..=10.0).contains(&by),
                "{field} is {by}, and has to be from {least} to 10"
            );
        }
        Ok(())
    }

    fn all(&self) -> [(&'static str, f32); 11] {
        [
            ("shell_ms", self.shell_ms),
            ("magazine_ms", self.magazine_ms),
            ("slide_ms", self.slide_ms),
            ("raise_ms", self.raise_ms),
            ("draw_ms", self.draw_ms),
            ("recoil", self.recoil),
            ("hip", self.hip),
            ("aimed", self.aimed),
            ("loud", self.loud),
            ("flash", self.flash),
            ("speed", self.speed),
        ]
    }

    /// Of several things on one gun.
    pub fn together(changes: impl IntoIterator<Item = Self>) -> Self {
        changes.into_iter().fold(Self::default(), |all, more| Self {
            shell_ms: all.shell_ms * more.shell_ms,
            magazine_ms: all.magazine_ms * more.magazine_ms,
            slide_ms: all.slide_ms * more.slide_ms,
            raise_ms: all.raise_ms * more.raise_ms,
            draw_ms: all.draw_ms * more.draw_ms,
            recoil: all.recoil * more.recoil,
            hip: all.hip * more.hip,
            aimed: all.aimed * more.aimed,
            loud: all.loud * more.loud,
            flash: all.flash * more.flash,
            speed: all.speed * more.speed,
        })
    }
}

impl Item {
    /// From its folder in the core pack, such as `items/red_dot`.
    pub fn load(folder: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(folder).join("item.json");
        let item: Self = file::json(&path)?;
        let shown = path.display();
        let is_named = folder.rsplit('/').next() == Some(&item.id);
        ensure!(is_named, "{shown}: id is not the folder's name");
        let changes = item.changes.check();
        changes.with_context(|| format!("{shown}: changes"))?;
        ensure!(
            item.model.is_none() || item.part_of.is_none(),
            "{shown}: it is part_of a gun, and has a model too"
        );
        if let Some(muzzle) = &item.muzzle {
            muzzle.check().with_context(|| shown.to_string())?;
        }
        let seen = item.shines.map_or(1.0, |shines| shines.seen);
        ensure!(
            (1.0..=5.0).contains(&seen),
            "{shown}: shines.seen is {seen}, and has to be from 1 to 5"
        );
        let stops = item.armour.map_or(0, |armour| armour.stops);
        ensure!(stops <= 100, "{shown}: armour.stops is over 100");
        let takes = item.medicine.map_or(0, |medicine| medicine.ms);
        ensure!(takes <= 60_000, "{shown}: medicine.ms is {takes}");
        if let Some(hands) = &item.hands {
            let looks = paths::core_pack()?.join("arms").join(hands);
            let is_name = !hands.contains(['/', '\\', '.']);
            ensure!(
                is_name && looks.is_dir(),
                "{shown}: hands: there is no arms/{hands}"
            );
        }
        if let Some(model) = &item.model {
            file::beside(&path, model).with_context(|| format!("{shown}: model"))?;
        }
        Ok(item)
    }

    /// The folder of an id such as `core:red_dot`.
    pub fn folder(id: &str) -> Result<String> {
        Ok(format!("items/{}", super::name(id)?))
    }
}
