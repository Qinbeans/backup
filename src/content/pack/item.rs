use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use backup_sim::player::APART;
use backup_sim::{STEP_RATE, health, player};
use serde::Deserialize;
use serde_json::Value;

use super::{Grenade, Muzzle, file};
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
    /// If it is a launcher that hangs under a gun: the full id of the weapon that fires.
    pub launcher: Option<String>,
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
    /// If it is a stock that folds.
    pub folds: Option<Folds>,
    /// How many tiles longer its gun is with it.
    #[serde(default)]
    pub longer: u8,
    /// If it goes on a tube under a barrel: how many more shells there is room for.
    #[serde(default)]
    pub more_shells: u8,
    /// If it is a sight whose glass shows a light where the gun points.
    pub dot: Option<Dot>,
    /// If it is a second sight, which sits at an angle beside the first one.
    pub canted: Option<Canted>,
    /// If it stands behind a sight and enlarges what is seen through that.
    pub magnifier: Option<Magnifier>,
    /// If it can be switched on.
    pub shines: Option<Shines>,
    /// If it is worn before the eyes, on a helmet, and shows what little light there is.
    pub night: Option<Night>,
    /// If it is a trigger that each shot pushes forward again.
    pub again: Option<Again>,
    #[serde(default)]
    pub changes: Changes,
    /// If its gun fires something else with it on: a barrel of another calibre.
    pub muzzle: Option<Muzzle>,
    /// The only calibres that it goes with, if not all of them.
    #[serde(default)]
    pub calibres: Vec<String>,
    /// What has to be on its gun first: one part of each list, by its id or by a tag.
    #[serde(default)]
    pub needs: Vec<Vec<String>>,
    /// What cannot be on its gun together with it, by ids or tags.
    #[serde(default)]
    pub not_with: Vec<String>,
    /// If it protects whoever wears it.
    pub armour: Option<Armour>,
    /// The places on it for other things, such as plates, and the ids of what goes there.
    #[serde(default)]
    pub places: BTreeMap<String, Vec<String>>,
    /// What is there when it is new.
    #[serde(default)]
    pub comes_with: BTreeMap<String, String>,
    /// If it is worn on the hands: the folder in `arms` with how they look in it.
    pub hands: Option<String>,
    /// If it helps whoever is hurt. It is used up then.
    pub medicine: Option<Medicine>,
    /// If it is thrown, and goes off.
    pub grenade: Option<Grenade>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartOf {
    /// Its full id.
    pub gun: String,
    pub piece: String,
}

/// What is different when a stock is set the other way than it comes. How it moves is the clip
/// `fold` of its gun.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folds {
    pub ms: u32,
    /// How many tiles longer the gun is then. Fewer than none if it is folded.
    pub longer: i8,
    /// Only times, kick and spread.
    #[serde(default)]
    pub changes: Changes,
}

impl Folds {
    pub fn rules(self) -> player::Fold {
        let percent = |by: f32| (by * 100.0).round() as u16;
        let Changes {
            raise_ms,
            draw_ms,
            recoil,
            hip,
            aimed,
            ..
        } = self.changes;
        player::Fold {
            takes: (self.ms * STEP_RATE).div_ceil(1000) as u16,
            aim: percent(raise_ms),
            draw: percent(draw_ms),
            recoil: percent(recoil),
            spread: [hip, aimed].map(percent),
        }
    }
}

/// What holding a trigger that is pushed forward again on semi does, from the second shot on. Each
/// is a part of what the gun does otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Again {
    /// How fast it fires, compared with how fast the gun can. It is never faster.
    pub rate: f32,
    /// How much each shot kicks, and how far it strays from the hip and at the eye.
    pub recoil: f32,
    pub hip: f32,
    pub aimed: f32,
}

impl Again {
    fn check(self) -> Result<()> {
        let rate = self.rate;
        ensure!(
            (0.1..=1.0).contains(&rate),
            "rate is {rate}, and has to be from 0.1 to 1"
        );
        for (field, by) in [
            ("recoil", self.recoil),
            ("hip", self.hip),
            ("aimed", self.aimed),
        ] {
            ensure!(
                (0.1..=10.0).contains(&by),
                "{field} is {by}, and has to be from 0.1 to 10"
            );
        }
        Ok(())
    }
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
    /// Without one it is a plate or a mask, and covers the side of the torso that it is on, or the face. What
    /// covers arms or legs covers both, and wears by hits on either.
    pub limb: Option<Region>,
    pub level: Level,
    /// How many points it has. A hit that would do 60 damage takes 6 of them.
    pub lasts: u16,
}

/// How much damage takes one point of armour.
pub const POINT: u16 = 10;

/// The places of plates on what carries them, and what is worn before the face, in the order of [`health::Health::plates`].
pub const SIDES: [&str; health::PLATES] = ["front", "back", MASK];
pub const MASK: &str = "mask";
/// The place of goggles on a helmet.
pub const GOGGLES: &str = "goggles";

impl Armour {
    /// How much damage it can take when it is new.
    pub fn holds(self) -> u16 {
        self.lasts.saturating_mul(POINT)
    }

    /// What the rules have to know of one that can still take this much.
    pub fn rules(self, left: u16) -> health::Armour {
        health::Armour {
            holds: left,
            rating: self.level.rating(),
        }
    }
}

/// What it was tested against. The names are those of real armour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Level {
    I,
    #[serde(rename = "IIA")]
    IIa,
    II,
    #[serde(rename = "IIIA")]
    IIIa,
    III,
    #[serde(rename = "III+")]
    IIIPlus,
    IV,
}

impl Level {
    pub const ALL: [Self; 7] = [
        Self::I,
        Self::IIa,
        Self::II,
        Self::IIIa,
        Self::III,
        Self::IIIPlus,
        Self::IV,
    ];

    /// The most that a round can pierce and still be stopped.
    pub fn rating(self) -> u8 {
        match self {
            Self::I => 12,
            Self::IIa => 20,
            Self::II => 22,
            Self::IIIa => 26,
            Self::III => 30,
            Self::IIIPlus => 40,
            Self::IV => 50,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::I => "I",
            Self::IIa => "IIA",
            Self::II => "II",
            Self::IIIa => "IIIA",
            Self::III => "III",
            Self::IIIPlus => "III+",
            Self::IV => "IV",
        }
    }

    /// The worst that it still stops, in a few words.
    pub fn stops(self) -> &'static str {
        match self {
            Self::I => "buckshot",
            Self::IIa | Self::II => "9 mm ball",
            Self::IIIa => "slugs",
            Self::III => "rifle ball",
            Self::IIIPlus => "green tip",
            Self::IV => "rifle AP",
        }
    }
}

/// Everything that protects somebody. Two in one place do not add up: the last one counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Protection {
    pub armour: [health::Armour; 4],
    pub plates: [health::Armour; health::PLATES],
}

impl Protection {
    /// Put on something that can still take this much. A plate only counts at one of the
    /// [`SIDES`].
    pub fn add(&mut self, armour: Armour, place: Option<&str>, left: u16) {
        let side = SIDES.iter().position(|side| Some(*side) == place);
        let there = match (armour.limb, side) {
            (Some(region), _) => &mut self.armour[region.rules() as usize],
            (None, Some(side)) => &mut self.plates[side],
            (None, None) => return,
        };
        *there = armour.rules(left);
    }
}

/// Where a body can be hit, whichever side that is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    Head,
    Torso,
    Arms,
    Legs,
}

impl Region {
    pub const ALL: [Self; 4] = [Self::Head, Self::Torso, Self::Arms, Self::Legs];

    pub fn rules(self) -> health::Region {
        match self {
            Self::Head => health::Region::Head,
            Self::Torso => health::Region::Torso,
            Self::Arms => health::Region::Arms,
            Self::Legs => health::Region::Legs,
        }
    }
}

/// The names of the limbs, in the order of the rules.
pub const LIMBS: [(&str, health::Limb); health::Limb::COUNT] = [
    ("head", health::Limb::Head),
    ("torso", health::Limb::Torso),
    ("left_arm", health::Limb::LeftArm),
    ("right_arm", health::Limb::RightArm),
    ("left_leg", health::Limb::LeftLeg),
    ("right_leg", health::Limb::RightLeg),
];

/// What there is for each limb, by its name. All six have to be there.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "BTreeMap<String, T>")]
pub struct ByLimb<T>(pub [T; health::Limb::COUNT]);

impl<T> ByLimb<T> {
    pub fn iter(&self) -> impl Iterator<Item = (health::Limb, &T)> {
        health::Limb::ALL.into_iter().zip(&self.0)
    }
}

impl<T> TryFrom<BTreeMap<String, T>> for ByLimb<T> {
    type Error = String;

    fn try_from(mut all: BTreeMap<String, T>) -> Result<Self, String> {
        for old in ["arms", "legs"] {
            if all.contains_key(old) {
                let one = old.trim_end_matches('s');
                return Err(format!(
                    "{old}: each side has its own now, left_{one} and right_{one}"
                ));
            }
        }
        let limbs = LIMBS.map(|(name, _)| all.remove(name).ok_or(name));
        if let Some(wrong) = all.keys().next() {
            return Err(format!("{wrong} is not a limb"));
        }
        let limbs: Result<Vec<T>, _> = limbs.into_iter().collect();
        let limbs = limbs.map_err(|name| format!("{name} is missing"))?;
        limbs.try_into().map(Self).map_err(|_| "limbs".into())
    }
}

/// What is seen in the glass of a sight.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dot {
    /// How wide and high the glass is around its `aim` point, in voxels.
    pub glass: [f32; 2],
    /// Red, green and blue.
    pub light: [u8; 3],
    /// What it can show, one after the other with a key.
    pub sets: Vec<Set>,
    /// How many times nearer everything seems, for each way to set it. This makes it a scope,
    /// and not a glass to look past.
    #[serde(default)]
    pub zoom: Vec<f32>,
    /// How far off it can be set for, in metres. Without it, it stays as it is.
    pub ranges_to_m: Option<u16>,
    /// How far off it measures how far away something is, to set itself for that, in metres.
    pub finds_range_to_m: Option<u16>,
    /// It shows how warm everything is, and no light.
    #[serde(default)]
    pub thermal: bool,
}

/// What is seen through a sight with this behind it, until it is swung aside.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Magnifier {
    pub zoom: f32,
    /// How wide the view in it is, as a part of that in a scope.
    pub view: f32,
    /// How long it takes to raise the gun to the eye, and how far off shots are there, as parts of how
    /// it is while it is aside.
    pub raise_ms: f32,
    pub aimed: f32,
}

/// How a gun is aimed with its second sight, as parts of how it is without any sight on its rail.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Canted {
    /// How long it takes to raise it to the eye.
    pub raise_ms: f32,
    /// How far off shots are there.
    pub aimed: f32,
}

/// One of the things that a sight can show.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    /// How wide the dot is, in minutes of angle. One of them is 3 cm at 100 metres. In a scope,
    /// that is how much it covers at the highest zoom.
    pub moa: f32,
    /// How wide the ring around the dot is, in the same, if it has one.
    pub ring: Option<f32>,
    /// What is on the ring.
    pub mark: Option<Mark>,
    /// From 0 to 1.
    #[serde(default = "Set::usual")]
    pub bright: f32,
}

impl Set {
    fn usual() -> f32 {
        1.0
    }
}

impl Dot {
    /// Its size, as it is written on a box.
    pub fn size(&self) -> String {
        let Some(first) = self.sets.first() else {
            return "none".into();
        };
        match first.ring {
            Some(ring) => format!("{} MOA, ring {ring}", first.moa),
            None => format!("{} MOA", first.moa),
        }
    }

    /// How many ways there are to set it.
    pub fn settings(&self) -> usize {
        self.sets.len().max(self.zoom.len())
    }

    /// For how many distances it can be set.
    pub fn ranges(&self) -> u8 {
        self.ranges_to_m.map_or(1, |to| (to / APART) as u8)
    }

    /// What it shows when it is set in this way.
    pub fn set(&self, setting: u8) -> Option<Set> {
        let last = self.sets.last();
        self.sets.get(usize::from(setting)).or(last).copied()
    }

    pub fn is_scope(&self) -> bool {
        !self.zoom.is_empty()
    }

    /// How many times nearer everything seems then.
    pub fn zoom(&self, setting: u8) -> f32 {
        self.zoom.get(usize::from(setting)).copied().unwrap_or(1.0)
    }

    /// What the key for it does.
    pub fn switches(&self) -> Option<&'static str> {
        if self.settings() < 2 {
            return None;
        }
        let rings = self.sets.iter().map(|set| set.ring.is_some());
        let rings: Vec<_> = rings.collect();
        Some(if self.is_scope() {
            "zoom"
        } else if rings.windows(2).any(|two| two[0] != two[1]) {
            "ring"
        } else {
            "brightness"
        })
    }

    /// Which way through the settings it gets closer, or brighter: 1 on, or -1 back.
    pub fn up(&self) -> i8 {
        if self.is_scope() { 1 } else { -1 }
    }

    /// Whether it zooms, and how far, as the two halves of a line.
    pub fn zooms(&self) -> (&'static str, String) {
        match (self.zoom.first(), self.zoom.last()) {
            (Some(first), Some(last)) if first < last => ("Zooms", format!("{first}x to {last}x")),
            (Some(only), _) if *only > 1.0 => ("Zooms", format!("{only}x, always")),
            _ => ("Does not zoom", String::new()),
        }
    }

    /// What is said when it was set in this way.
    pub fn says(&self, setting: u8) -> String {
        let Some(set) = self.set(setting) else {
            return String::new();
        };
        match self.switches() {
            Some("zoom") => format!("{}x", self.zoom(setting)),
            Some("ring") if set.ring.is_some() => "Ring and dot".into(),
            Some("ring") => "Dot only".into(),
            _ if set.bright < 1.0 => "Dim".into(),
            _ => "Bright".into(),
        }
    }

    pub fn check(&self) -> Result<()> {
        ensure!(!self.sets.is_empty(), "dot: there is nothing in sets");
        ensure!(
            self.is_scope() || !self.thermal,
            "dot: only a scope is thermal"
        );
        ensure!(
            self.sets.len() == 1 || self.zoom.is_empty(),
            "dot: only one of sets and zoom can have several"
        );
        ensure!(
            self.zoom.iter().all(|zoom| (1.0..=12.0).contains(zoom)),
            "dot: zoom is from 1 to 12"
        );
        ensure!(
            self.ranges_to_m
                .is_none_or(|to| (2 * APART..=1000).contains(&to) && to % APART == 0),
            "dot: ranges_to_m is from 100 to 1000 in steps of {APART}"
        );
        ensure!(
            self.finds_range_to_m.is_none_or(|to| {
                (100..=1000).contains(&to) && self.is_scope() && self.ranges_to_m.is_none()
            }),
            "dot: finds_range_to_m is from 100 to 1000, for a scope without ranges_to_m"
        );
        ensure!(
            self.zoom.is_sorted(),
            "dot: zoom goes from the furthest to the closest"
        );
        ensure!(
            self.sets
                .windows(2)
                .all(|two| two[0].bright >= two[1].bright),
            "dot: sets go from the brightest to the dimmest"
        );
        for set in &self.sets {
            ensure!(set.moa > 0.0 && set.moa <= 30.0, "dot: moa is up to 30");
            ensure!(
                set.ring.is_none_or(|ring| ring > set.moa),
                "dot: the ring goes around the dot"
            );
            ensure!(
                set.bright > 0.0 && set.bright <= 1.0,
                "dot: bright is up to 1"
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    /// A line outwards at its top, bottom and sides.
    Lines,
    /// A triangle at its bottom. That is where shots go at a few metres.
    Triangle,
    /// Black lines to the sides and down, as they are etched into the glass of a scope.
    Cross,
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
    /// Only night vision shows it.
    #[serde(default)]
    pub infrared: bool,
}

/// Goggles for the dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Night {
    /// The colour of its picture: red, green and blue, of which the brightest is 255.
    pub phosphor: [u8; 3],
    /// How many tubes it has: 1 before one eye, 2, or 4 for a wide picture.
    pub tubes: u8,
    #[serde(default)]
    pub shows: Shows,
}

/// What of the world goggles show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shows {
    /// What little light there is, made much of.
    #[default]
    Light,
    /// How warm everything is.
    Warmth,
    /// The same as with light, but only the edges of everything, and those of what is warm shine.
    Outlines,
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
    /// How far the pellets of a shell spread, and how many times wider than high.
    pub pattern: f32,
    pub flat: f32,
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
            pattern: 1.0,
            flat: 1.0,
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

    fn all(&self) -> [(&'static str, f32); 13] {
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
            ("pattern", self.pattern),
            ("flat", self.flat),
        ]
    }

    /// Of several things on one gun.
    pub fn together(changes: impl IntoIterator<Item = Self>) -> Self {
        let both = |all: f32, more: f32| all * more;
        changes
            .into_iter()
            .fold(Self::default(), |all, more| all.each(more, both))
    }

    /// Of several that do the same: the best of what they make better, and all that they make worse.
    /// Less is better in everything that such things change.
    pub fn of_alike(changes: impl IntoIterator<Item = Self>) -> Self {
        let none = (Self::default(), Self::default());
        let (best, worse) = changes.into_iter().fold(none, |(best, worse), more| {
            (
                best.each(more, f32::min),
                worse.each(more, |all, more| all * more.max(1.0)),
            )
        });
        Self::together([best, worse])
    }

    fn each(self, other: Self, both: impl Fn(f32, f32) -> f32) -> Self {
        Self {
            shell_ms: both(self.shell_ms, other.shell_ms),
            magazine_ms: both(self.magazine_ms, other.magazine_ms),
            slide_ms: both(self.slide_ms, other.slide_ms),
            raise_ms: both(self.raise_ms, other.raise_ms),
            draw_ms: both(self.draw_ms, other.draw_ms),
            recoil: both(self.recoil, other.recoil),
            hip: both(self.hip, other.hip),
            aimed: both(self.aimed, other.aimed),
            loud: both(self.loud, other.loud),
            flash: both(self.flash, other.flash),
            speed: both(self.speed, other.speed),
            pattern: both(self.pattern, other.pattern),
            flat: both(self.flat, other.flat),
        }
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
        let again = item.again.map_or(Ok(()), Again::check);
        again.with_context(|| format!("{shown}: again"))?;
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
        if let Some(night) = item.night {
            let brightest = night.phosphor.into_iter().max();
            ensure!(
                brightest == Some(255),
                "{shown}: night.phosphor has no channel that is 255"
            );
            ensure!(
                [1, 2, 4].contains(&night.tubes),
                "{shown}: night.tubes has to be 1, 2 or 4"
            );
        }
        if let Some(dot) = &item.dot {
            dot.check().with_context(|| shown.to_string())?;
        }
        if let Some(Magnifier {
            zoom,
            view,
            raise_ms,
            aimed,
        }) = item.magnifier
        {
            ensure!(
                (1.0..=12.0).contains(&zoom) && (0.3..=1.0).contains(&view),
                "{shown}: a magnifier has a zoom from 1 to 12, and a view from 0.3 to 1"
            );
            ensure!(
                [raise_ms, aimed].iter().all(|by| (0.1..=10.0).contains(by)),
                "{shown}: what a magnifier changes has to be from 0.1 to 10"
            );
        }
        if let Some(canted) = &item.canted {
            let all = [canted.raise_ms, canted.aimed];
            ensure!(
                all.iter().all(|by| (0.1..=10.0).contains(by)),
                "{shown}: canted is {all:?}, and has to be from 0.1 to 10"
            );
            let is_plain = item
                .dot
                .as_ref()
                .is_none_or(|dot| !dot.is_scope() && dot.settings() == 1);
            ensure!(
                is_plain,
                "{shown}: a second sight cannot be set, and does not zoom"
            );
        }
        let lasts = item.armour.map_or(1, |armour| armour.lasts);
        ensure!(
            (1..=1000).contains(&lasts),
            "{shown}: armour.lasts is {lasts}, and has to be from 1 to 1000"
        );
        for (place, with) in &item.comes_with {
            let takes = item.places.get(place);
            ensure!(
                takes.is_some_and(|takes| takes.contains(with)),
                "{shown}: comes_with: {with} does not go on {place}"
            );
        }
        let takes = item.medicine.map_or(0, |medicine| medicine.ms);
        ensure!(takes <= 60_000, "{shown}: medicine.ms is {takes}");
        if let Some(grenade) = item.grenade {
            let checked = grenade.check();
            checked.with_context(|| format!("{shown}: grenade"))?;
        }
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
