use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{
    self, Calls, Charge, Current, Faction, Flees, Guard, HitBox, HitBoxes, Kind, Load, Lobs, Mends,
    PATTERN, Quake, Role, Serves, Spray, Stalks, Tactics, Wits,
};
use backup_sim::health::Health;
use backup_sim::level::collision::Body;
use backup_sim::player::{self, Loading, Round, Weapon};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;
use serde_json::Value;

use super::item::{ByLimb, LIMBS, Level, Region};
use super::launches::Launching;
use super::throws::Throwing;
use super::{Ammo, Item, Magazine, Protection, extends, file};
use crate::config::paths;
use crate::content::kit::Gun;
use crate::content::models::Shape;
use crate::content::placeholders::{self, Loads};

/// How many rounds there are in a gun, and which, if that is said.
#[derive(Default)]
struct Loaded {
    holds: u8,
    pattern: [Option<Load>; PATTERN],
}

/// What this thing is to the rules, if it is a magazine.
fn magazine(item: &str) -> Result<Option<player::Magazine>> {
    let loads = placeholders::loads(placeholders::kind(item)?);
    let Some(Loads::Magazine(magazine, round)) = loads else {
        return Ok(None);
    };
    Magazine::load(magazine)?.rules(round).map(Some)
}

/// The part that stands for what is in its hand, where that is a model of its own.
pub const HELD: &str = "held";
/// How the parts of a model are called that sleeves and the skirt of a vest do not reach.
const LOW_PARTS: [&str; 3] = ["forearm_", "hand_", "shin_"];

/// The two parts of a model that show sleeves or a skirt, by the full id of those.
fn pair(id: &str) -> [String; 2] {
    let name = id.rsplit(':').next().unwrap_or(id);
    ["left", "right"].map(|side| format!("{name}_{side}"))
}

/// `npcs/<id>.json`
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Npc {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    /// What somebody learns from killing one.
    pub experience: u32,
    /// Beside this file, and several can share one. Its point `feet` is on the floor between
    /// its feet, and `hand` where it holds things. See [`crate::render::creature`] for its hands.
    model: String,
    /// Those whom it stands together with, against everybody of the other factions.
    #[serde(default)]
    faction: Option<Side>,
    /// The folder of its sounds, beside this file.
    sounds: String,
    /// The edge of a voxel, in metres.
    pub voxel: f32,
    /// How much of red, green and blue light it throws back.
    #[serde(default = "plain")]
    pub tint: [f32; 3],
    /// How large the gun in its hand is drawn, 1 for as everybody has it.
    #[serde(default = "whole")]
    pub gun_size: f32,
    health: ByLimb<u16>,
    /// The parts of the model that belong to each limb.
    limbs: ByLimb<Vec<String>>,
    /// Others that are only seen, and that nothing hits.
    #[serde(default)]
    shown: Vec<String>,
    /// Those of the limbs that are plate, which does not wear.
    #[serde(default)]
    guards: BTreeMap<String, Plate>,
    /// Those that are a weak point, and how many times as much a hit there does.
    #[serde(default)]
    weak: BTreeMap<String, u8>,
    /// The one that it holds before the others, and at times puts aside.
    cover: Option<String>,
    /// The one that its current comes out of.
    air: Option<Air>,
    /// As much damage in one step stops it for a moment.
    #[serde(default)]
    flinches: u16,
    /// And as much makes it stagger, whatever it was about to do.
    #[serde(default = "staggers")]
    staggers: u16,
    #[serde(default)]
    wears: Vec<Carried>,
    equipped: Option<Carried>,
    #[serde(default)]
    inventory: Vec<Carried>,
    moves: Moves,
    senses: Senses,
    /// Whoever only runs away has none.
    #[serde(default)]
    attack: Attack,
    /// Whether it is one, with sparks and smoke instead of blood and breath.
    #[serde(default)]
    machine: bool,
    /// If it hunts the player over a large level.
    hunts: Option<Hunts>,
    /// If it is an animal, that grazes and runs away.
    flees: Option<Fleeing>,
    /// If it calls others to a player whom it sees.
    calls: Option<Calling>,
    /// If it runs out of sight once it is badly hurt, and treats the wound there.
    mends: Option<Mending>,
    /// Whether it runs from a grenade that lies near it. Whoever is a machine or an animal does not.
    evades: Option<bool>,
    /// How well it fights. Without it, by ways of its own.
    #[serde(default)]
    tactics: Skill,
    /// If it throws grenades at whoever stays hidden. How many it has is what its inventory says.
    throws: Option<Throwing>,
    /// If it fires a launcher.
    launches: Option<Launching>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Skill {
    #[default]
    None,
    Clumsy,
    Trained,
    Drilled,
    Expert,
}

impl From<Skill> for Tactics {
    fn from(skill: Skill) -> Self {
        match skill {
            Skill::None => Self::None,
            Skill::Clumsy => Self::Clumsy,
            Skill::Trained => Self::Trained,
            Skill::Drilled => Self::Drilled,
            Skill::Expert => Self::Expert,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Side {
    Bandits,
    Raiders,
    Hunters,
    Solenya,
}

impl From<Side> for Faction {
    fn from(side: Side) -> Self {
        match side {
            Side::Bandits => Self::Bandits,
            Side::Raiders => Self::Raiders,
            Side::Hunters => Self::Hunters,
            Side::Solenya => Self::Solenya,
        }
    }
}

/// Something that it has with it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Carried {
    /// Its full id.
    pub item: String,
    /// The part of the model that shows it.
    pub part: Option<String>,
    /// If it is a gun, or carries plates: what is on it, by the names of the places, and not
    /// what it comes with.
    #[serde(default)]
    pub fitted: BTreeMap<String, String>,
    /// The chance that it can be taken from the body, in percent.
    pub(super) loot: u8,
    /// If it is in a container: the full id of the only map where it can be.
    pub on: Option<String>,
    /// If it is rounds or a magazine: the least and the most there are of them. All that there
    /// can be, if it does not say.
    count: Option<[u16; 2]>,
    /// If it is a magazine or a gun with a tube: the loose rounds in it by their full ids, from the bottom
    /// up and over again. An enemy fires them in that order, the last one first.
    #[serde(default)]
    pub pattern: Vec<String>,
    /// If it is armour: how much of it is still good, in percent, with the plates in it.
    #[serde(default = "all")]
    left: u8,
}

fn all() -> u8 {
    100
}

fn plain() -> [f32; 3] {
    [1.0; 3]
}

fn staggers() -> u16 {
    Kind::STAGGERS
}

fn strides() -> [f32; 2] {
    Kind::STRIDES
}

/// What stands in front of a part for good.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Plate {
    /// How much of the damage it takes, in percent.
    stops: u8,
    /// What does not pierce that is stopped so far.
    level: Level,
}

/// Coils that break.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Air {
    part: String,
    /// How much damage it takes.
    holds: u16,
    /// What is seen instead once it is broken.
    torn: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Moves {
    half_width: f32,
    height: f32,
    roams: f32,
    hunts: f32,
    turns_per_second: f32,
    /// Metres from one footstep to the next in the clips `walk` and `run`.
    #[serde(default = "strides")]
    strides: [f32; 2],
    /// How far to either side it swerves when it is after somebody, in degrees.
    #[serde(default)]
    weaves: f32,
    /// How far it goes from its own place for somebody, in metres, if it comes to one with `place` in a raid.
    #[serde(default)]
    keeps: u8,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Senses {
    eyes: f32,
    sees: f32,
    hears: f32,
    startled_ms: u32,
    /// It always knows where the player is.
    #[serde(default)]
    tracks: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attack {
    reach: f32,
    wind_up_ms: u32,
    recover_ms: u32,
    /// What the usual round of its gun does, if it does not say.
    damage: Option<u16>,
    /// Where its blows or its fire land: how often each, beside the others. The side is the one
    /// that they come from.
    #[serde(default)]
    limbs: BTreeMap<Region, u8>,
    /// What its blows or shots get through armour with. That of its rounds, if it does not say.
    penetration: Option<u8>,
    /// If it shoots: how many of a hundred shots hit somebody close by who stands still.
    hits: Option<u8>,
    /// And how many it fires one after another, with this much time from one to the next.
    #[serde(default = "one")]
    shots: u8,
    #[serde(default)]
    between_ms: u32,
    /// How long it stands there with an empty gun until the next magazine is in it, if it does not hunt.
    /// Without this it takes no time.
    #[serde(default)]
    reload_ms: u32,
    /// If it sprays fire.
    sprays: Option<Sprays>,
    /// If it runs people down as well.
    charges: Option<Charges>,
    /// If it sends a shock along the ground as well.
    quakes: Option<Quakes>,
    /// And if it stamps when somebody gets beside or behind it.
    stamps: Option<Quakes>,
    /// If it sends current through all metal and wet floors as well.
    current: Option<Live>,
    /// If it lets shells fly over what somebody hides behind, as only a leader does.
    lobs: Option<Lobbed>,
}

impl Default for Attack {
    fn default() -> Self {
        Self {
            reach: 1.0,
            wind_up_ms: 0,
            recover_ms: 300,
            damage: None,
            limbs: BTreeMap::new(),
            penetration: None,
            hits: None,
            shots: one(),
            between_ms: 0,
            reload_ms: 0,
            sprays: None,
            charges: None,
            quakes: None,
            stamps: None,
            current: None,
            lobs: None,
        }
    }
}

/// An animal: it does nothing to anybody, and nobody learns anything from killing it.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fleeing {
    /// From somebody who runs as near as this, in metres. Whoever is slow and low gets nearer.
    near: f32,
    /// How many times as far as others it hears shots.
    hears_shots: f32,
    /// How far it runs, in metres.
    far: f32,
}

/// Hunting somebody over a large level. How fast its rounds are, how many it has in its gun and how
/// long it takes between them is up to the gun in its hand.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hunts {
    #[serde(rename = "as")]
    role: Hunting,
    /// How long it has to look at somebody who walks upright 100 m away until it is sure.
    notices_ms: u32,
    /// How many times as far off as others it hears shots.
    #[serde(default = "as_others")]
    hears_shots: f32,
    /// It goes somewhere else after so many shots.
    #[serde(default = "one")]
    leaves_after: u8,
    /// How fast a stalker gets away, in metres a second.
    flees: Option<f32>,
    /// Whoever guards a place or somebody, or is guarded, goes no further from there, in metres.
    keeps: Option<u8>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Hunting {
    Sniper,
    Hunter,
    Elite,
    Stalker,
    Guard,
    Leader,
}

fn as_others() -> f32 {
    1.0
}

/// No round is in the air for longer than this before it gets to somebody, in seconds, so that a
/// slow one is only fired from nearer by.
const FLIES: f32 = 0.6;

/// Running somebody down.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Charges {
    /// How near and how far away somebody is whom it does this to.
    from: f32,
    to: f32,
    /// In metres a second, and metres from one footstep to the next in the clip `charge`.
    speed: f32,
    stride: f32,
    /// How long it braces before that, and how long it runs at most.
    wind_up_ms: u32,
    lasts_ms: u32,
    /// How fast it can turn meanwhile.
    turns_per_second: f32,
    damage: u16,
    /// How long it is dazed if it runs into a wall, and how long until it does this again.
    dazed_ms: u32,
    every_ms: u32,
}

/// Slamming what it hides behind into the ground, or a foot.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Quakes {
    /// How near somebody is to whom it does this, and how far the shock runs, in metres.
    within: f32,
    reach: f32,
    /// How far to each side, in degrees, and how fast, in metres a second.
    degrees: f32,
    speed: f32,
    /// The warning, how long it stands there after that, and how long until the next.
    wind_up_ms: u32,
    lasts_ms: u32,
    every_ms: u32,
    damage: u16,
}

impl Quakes {
    fn rules(self) -> Quake {
        Quake {
            within: self.within,
            reach: self.reach,
            wide: self.degrees.to_radians().cos(),
            speed: self.speed,
            wind_up: steps(self.wind_up_ms),
            lasts: steps(self.lasts_ms),
            every: steps(self.every_ms),
            damage: self.damage,
        }
    }
}

/// Making floors live. How far away, how long the warning takes, how long it lasts, and how long until the next.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Live {
    reach: f32,
    wind_up_ms: u32,
    lasts_ms: u32,
    every_ms: u32,
    /// How often it hurts whoever stands on one, and how much each time.
    beats_ms: u32,
    damage: u16,
}

impl Live {
    fn rules(self) -> Current {
        Current {
            reach: self.reach,
            wind_up: steps(self.wind_up_ms),
            lasts: steps(self.lasts_ms),
            every: steps(self.every_ms),
            beats: steps(self.beats_ms),
            damage: self.damage,
        }
    }
}

/// Telling others where a player is whom it sees.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Calling {
    /// The side that comes, for one who belongs to none. Whoever does calls their own.
    of: Option<Side>,
    /// How far off they hear it, in metres.
    within: f32,
    /// How long it has to see somebody first, and how long until it does this again.
    takes_ms: u32,
    every_ms: u32,
}

/// Treating its own wounds.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mending {
    /// Once so many of a hundred parts of its chest are left, or fewer, and how often.
    below: u8,
    times: u8,
    /// How long it kneels, and how many of a hundred parts it gets back.
    takes_ms: u32,
    gets: u8,
    /// So much damage in that time spoils it.
    spoils: u16,
    /// How fast it runs to a place where nobody sees it, in metres a second, and how far at most.
    speed: f32,
    within: f32,
}

/// Shells that go up in a high arc and burst where they come down.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lobbed {
    /// How near and how far away somebody is whom it does this to.
    from: f32,
    to: f32,
    /// The warning before that, how long one flies, and how long until the next.
    wind_up_ms: u32,
    flies_ms: u32,
    every_ms: u32,
    /// How far around it hurts, and how much right in the middle.
    wide: f32,
    damage: u16,
    /// How far aside one comes down at most.
    aside: f32,
}

/// Fire that it sprays. The damage of the attack is that of each time it burns somebody, and the
/// reach how near it goes before it begins.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sprays {
    /// How far the fire gets.
    reach: f32,
    /// How long it goes on, and how often it burns whoever stands in it.
    lasts_ms: u32,
    every_ms: u32,
    /// How far to each side it gets, in degrees.
    degrees: f32,
    /// How fast it can turn meanwhile.
    turns_per_second: f32,
}

fn one() -> u8 {
    1
}

fn whole() -> f32 {
    1.0
}

fn steps(ms: u32) -> u16 {
    (ms * STEP_RATE).div_ceil(1000) as u16
}

impl Carried {
    /// Whether it can be taken, by the next number.
    pub(super) fn is_there(&self, rng: &mut Rng) -> bool {
        rng.below(100) < u32::from(self.loot)
    }

    pub(super) fn check(&self) -> Result<()> {
        let Self { item, loot, .. } = self;
        ensure!(*loot <= 100, "loot: {loot} percent of {item}");
        Ok(())
    }

    /// How much armour that holds so much when it is new can still take.
    pub fn left(&self, holds: u16) -> u16 {
        (u32::from(holds) * u32::from(self.left.min(100)) / 100) as u16
    }

    /// What is on something other than a gun, by the names of the places.
    pub fn parts(&self, item: &Item) -> BTreeMap<String, String> {
        let mut parts = item.comes_with.clone();
        parts.extend(self.fitted.clone());
        parts
    }

    /// The sleeves and the skirt that are on a vest: what each covers, and its full id.
    fn reaches(&self, item: &Item) -> Result<Vec<(Region, String)>> {
        let mut all = Vec::new();
        for id in self.parts(item).into_values() {
            let armour = Item::load(&Item::folder(&id)?)?.armour;
            if let Some(region) = armour.and_then(|armour| armour.limb) {
                all.push((region, id));
            }
        }
        Ok(all)
    }

    /// How many there are, at most `most`, for this chance.
    pub fn count(&self, most: u16, chance: u64) -> u16 {
        let [least, up_to] = self.count.unwrap_or([most; 2]);
        let more = u64::from(up_to.saturating_sub(least)) + 1;
        (least + Rng::new(chance).below(more as u32) as u16).min(most)
    }
}

impl Npc {
    /// From `npcs/<id>.json` in the core pack.
    pub fn load(id: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(format!("npcs/{id}.json"));
        Self::read(id, &path, Value::Object(extends::read("npc", id)?))
    }

    /// One that is in no pack, for tests: like another, but with these fields.
    #[cfg(test)]
    pub fn made_up(like: &str, fields: Value) -> Result<Self> {
        let path = paths::core_pack()?.join(format!("npcs/{like}.json"));
        let mut read = extends::read("npc", like)?;
        if let Value::Object(fields) = fields {
            read.extend(fields);
        }
        Self::read(like, &path, Value::Object(read))
    }

    fn read(id: &str, path: &Path, read: Value) -> Result<Self> {
        let npc = serde_json::from_value::<Self>(read);
        let mut npc = npc.with_context(|| format!("{} is broken", path.display()))?;
        if let Some(held) = &mut npc.equipped {
            held.part.get_or_insert_with(|| HELD.into());
        }
        let check = || -> Result<()> {
            ensure!(npc.id == id, "id is not the file's name");
            file::beside(path, &npc.model).context("model")?;
            let sounds = path.with_file_name(&npc.sounds);
            ensure!(
                !npc.sounds.contains("..") && sounds.is_dir(),
                "sounds: there is no such folder"
            );
            for thing in npc.things() {
                thing.check()?;
                ensure!(
                    thing.on.is_none(),
                    "on: {} is not in a container",
                    thing.item
                );
            }
            for ((name, _), health) in LIMBS.iter().zip(npc.health.0) {
                ensure!(health > 0, "health: {name} has none");
            }
            let Moves {
                half_width,
                height,
                roams,
                hunts,
                turns_per_second,
                strides: [walks, runs],
                weaves,
                keeps: _,
            } = npc.moves;
            let Senses {
                eyes, sees, hears, ..
            } = npc.senses;
            for (field, value, most) in [
                ("voxel", npc.voxel, 0.25),
                ("gun_size", npc.gun_size, 2.5),
                ("moves.half_width", half_width, 0.45),
                ("moves.height", height, 4.0),
                ("moves.roams", roams, 10.0),
                ("moves.hunts", hunts, 10.0),
                ("moves.turns_per_second", turns_per_second, 3600.0),
                ("moves.strides", walks.min(runs), 5.0),
                ("senses.eyes", eyes, height),
                ("senses.sees", sees, 400.0),
                ("senses.hears", hears, 100.0),
                ("attack.reach", npc.attack.reach, 400.0),
                (
                    "attack.hits",
                    f32::from(npc.attack.hits.unwrap_or(1)),
                    100.0,
                ),
            ] {
                let fits = value > 0.0 && value <= most;
                ensure!(fits, "{field} is {value}, and has to be up to {most}");
            }
            let Attack {
                wind_up_ms,
                recover_ms,
                shots,
                between_ms,
                ..
            } = npc.attack;
            ensure!((1..=30).contains(&shots), "attack.shots is {shots}");
            for ms in [wind_up_ms, recover_ms, between_ms, npc.senses.startled_ms] {
                ensure!(ms <= 60_000, "{ms} ms is too long");
            }
            if let Some(hunts) = npc.hunts {
                let Hunts {
                    notices_ms,
                    hears_shots,
                    leaves_after,
                    role,
                    flees,
                    keeps,
                } = hunts;
                let is_fast = |flees: f32| (0.5..=10.0).contains(&flees);
                ensure!(flees.is_none_or(is_fast), "hunts.flees");
                ensure!(
                    flees.is_none() || matches!(role, Hunting::Stalker),
                    "hunts.flees: for stalkers"
                );
                let leads = matches!(role, Hunting::Leader);
                let guards = matches!(role, Hunting::Guard);
                ensure!(
                    leads || npc.attack.hits.is_some() || guards && npc.launches.is_some(),
                    "hunts: it has to shoot"
                );
                ensure!(
                    leads == npc.attack.lobs.is_some(),
                    "attack.lobs: for leaders"
                );
                let stays = leads || matches!(role, Hunting::Guard);
                ensure!(
                    stays == keeps.is_some(),
                    "hunts.keeps: for guards and leaders"
                );
                ensure!(keeps.is_none_or(|keeps| keeps >= 5), "hunts.keeps");
                ensure!((1..=60_000).contains(&notices_ms), "hunts.notices_ms");
                ensure!((0.1..=20.0).contains(&hears_shots), "hunts.hears_shots");
                ensure!((1..=30).contains(&leaves_after), "hunts.leaves_after");
            }
            if let Some(flees) = npc.flees {
                ensure!(npc.hunts.is_none(), "flees: it hunts as well");
                ensure!((1.0..=100.0).contains(&flees.near), "flees.near");
                ensure!(
                    (0.1..=20.0).contains(&flees.hears_shots),
                    "flees.hears_shots"
                );
                ensure!((5.0..=300.0).contains(&flees.far), "flees.far");
            }
            ensure!(
                (0.0..=80.0).contains(&weaves),
                "moves.weaves is {weaves}, and has to be up to 80"
            );
            let coils = npc.air.as_ref().map(|air| &air.part);
            let named = npc.guards.keys().chain(npc.weak.keys());
            for part in named.chain(&npc.cover).chain(coils) {
                let is_limb = npc.limbs.0.iter().flatten().any(|limb| limb == part);
                ensure!(is_limb, "guards, weak, cover, air: {part} is in no limb");
            }
            let is_plate = |plate: &Plate| plate.stops <= 100;
            ensure!(npc.guards.values().all(is_plate), "guards: stops");
            ensure!(npc.weak.values().all(|times| *times > 0), "weak: 0 times");
            if let Some(sprays) = npc.attack.sprays {
                ensure!(npc.attack.hits.is_none(), "attack: it shoots or it sprays");
                for (field, value, most) in [
                    ("reach", sprays.reach, 40.0),
                    ("degrees", sprays.degrees, 80.0),
                    ("turns_per_second", sprays.turns_per_second, 3600.0),
                    ("lasts_ms", sprays.lasts_ms as f32, 60_000.0),
                    ("every_ms", sprays.every_ms as f32, 60_000.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "attack.sprays.{field} is {value}, up to {most}");
                }
            }
            ensure!(
                npc.attack.lobs.is_none() || npc.hunts.is_some(),
                "attack.lobs: for leaders"
            );
            if let Some(lobs) = npc.attack.lobs {
                for (field, value, most) in [
                    ("from", lobs.from, lobs.to),
                    ("to", lobs.to, 150.0),
                    ("wide", lobs.wide, 20.0),
                    ("aside", lobs.aside, 20.0),
                    ("wind_up_ms", lobs.wind_up_ms as f32, 60_000.0),
                    ("flies_ms", lobs.flies_ms as f32, 60_000.0),
                    ("every_ms", lobs.every_ms as f32, 60_000.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "attack.lobs.{field} is {value}, up to {most}");
                }
            }
            if let Some(charges) = npc.attack.charges {
                for (field, value, most) in [
                    ("from", charges.from, charges.to),
                    ("to", charges.to, 40.0),
                    ("speed", charges.speed, 10.0),
                    ("stride", charges.stride, 5.0),
                    ("turns_per_second", charges.turns_per_second, 3600.0),
                    ("wind_up_ms", charges.wind_up_ms as f32, 60_000.0),
                    ("lasts_ms", charges.lasts_ms as f32, 60_000.0),
                    ("dazed_ms", charges.dazed_ms as f32, 60_000.0),
                    ("every_ms", charges.every_ms as f32, 60_000.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "attack.charges.{field} is {value}, up to {most}");
                }
            }
            let quakes = npc.attack.quakes.map(|quakes| ("quakes", quakes, 80.0));
            let stamps = npc.attack.stamps.map(|stamps| ("stamps", stamps, 180.0));
            for (name, quakes, widest) in quakes.into_iter().chain(stamps) {
                ensure!(
                    npc.attack.charges.is_none() && npc.hunts.is_none(),
                    "attack.{name}: for one that neither charges nor hunts"
                );
                for (field, value, most) in [
                    ("within", quakes.within, quakes.reach),
                    ("reach", quakes.reach, 30.0),
                    ("degrees", quakes.degrees, widest),
                    ("speed", quakes.speed, 60.0),
                    ("wind_up_ms", quakes.wind_up_ms as f32, 10_000.0),
                    ("lasts_ms", quakes.lasts_ms as f32, 60_000.0),
                    ("every_ms", quakes.every_ms as f32, 60_000.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "attack.{name}.{field} is {value}, up to {most}");
                }
            }
            if let Some(live) = npc.attack.current {
                ensure!(
                    npc.air.is_some()
                        && npc.attack.charges.is_none()
                        && npc.attack.quakes.is_none()
                        && npc.hunts.is_none(),
                    "attack.current: for one with air, that neither charges, quakes nor hunts"
                );
                for (field, value, most) in [
                    ("reach", live.reach, 100.0),
                    ("wind_up_ms", live.wind_up_ms as f32, 10_000.0),
                    ("lasts_ms", live.lasts_ms as f32, 60_000.0),
                    ("every_ms", live.every_ms as f32, 60_000.0),
                    ("beats_ms", live.beats_ms as f32, 10_000.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "attack.current.{field} is {value}, up to {most}");
                }
            }
            if let Some(air) = &npc.air {
                ensure!(air.holds > 0, "air.holds");
                ensure!(npc.shown.contains(&air.torn), "air.torn is not in shown");
            }
            if let Some(calls) = npc.calls {
                let is_plain = npc.hunts.is_none() && npc.flees.is_none();
                let charges = npc.attack.charges.is_some();
                ensure!(
                    is_plain && !charges,
                    "calls: not for one that hunts, flees or charges"
                );
                ensure!(
                    calls.of.is_some() != npc.faction.is_some(),
                    "calls.of: for one without a faction, who has to have it"
                );
                for (field, value, most) in [
                    ("within", calls.within, 400.0),
                    ("takes_ms", calls.takes_ms as f32, 60_000.0),
                    ("every_ms", calls.every_ms as f32, 60_000.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "calls.{field} is {value}, up to {most}");
                }
            }
            if let Some(mends) = npc.mends {
                for (field, value, most) in [
                    ("below", f32::from(mends.below), 99.0),
                    ("times", f32::from(mends.times), 9.0),
                    ("takes_ms", mends.takes_ms as f32, 60_000.0),
                    ("gets", f32::from(mends.gets), 100.0),
                    ("spoils", f32::from(mends.spoils), 9999.0),
                    ("speed", mends.speed, 10.0),
                    ("within", mends.within, 100.0),
                ] {
                    let fits = value > 0.0 && value <= most;
                    ensure!(fits, "mends.{field} is {value}, up to {most}");
                }
            }
            if let Some(throws) = &npc.throws {
                throws.check().context("throws")?;
                ensure!(npc.grenades() > 0, "throws: it has none of them");
            }
            if let Some(launches) = &npc.launches {
                launches.check().context("launches")?;
                ensure!(npc.rounds_to_launch()? > 0, "launches: it has no rounds");
            }
            Ok(())
        };
        check().with_context(|| format!("{} is broken", path.display()))?;
        Ok(npc)
    }

    /// Everything it has with it: what it wears, what it holds, and the rest.
    pub fn things(&self) -> impl Iterator<Item = &Carried> {
        let seen = self.wears.iter().chain(&self.equipped);
        seen.chain(&self.inventory)
    }

    /// How many of the grenades that it throws it has with it.
    pub fn grenades(&self) -> u8 {
        let own = |thing: &&Carried| self.is_thrown(thing);
        self.inventory.iter().filter(own).count() as u8
    }

    /// Whether it throws any.
    pub fn throws(&self) -> bool {
        self.throws.is_some()
    }

    /// Whether one sees it kneel down to treat its wounds.
    pub fn mends(&self) -> bool {
        self.mends.is_some()
    }

    /// Whether this is what it throws.
    pub fn is_thrown(&self, thing: &Carried) -> bool {
        let throws = self.throws.as_ref();
        throws.is_some_and(|throws| throws.grenade == thing.item)
    }

    /// Whether these are rounds for its launcher.
    pub fn is_launched(&self, thing: &Carried) -> bool {
        let launches = self.launches.as_ref();
        launches.is_some_and(|launches| launches.round == thing.item)
    }

    /// How many of those it has, which is the most that its inventory says.
    fn rounds_to_launch(&self) -> Result<u16> {
        let own = self
            .inventory
            .iter()
            .filter(|thing| self.is_launched(thing));
        let counts = own.map(|thing| {
            let round = placeholders::round(placeholders::kind(&thing.item)?);
            let stack = round.and_then(|_| Ammo::load(&thing.item))?.stack;
            Ok(thing.count.map_or(stack, |[_, most]| most))
        });
        counts.sum()
    }

    /// The seed for what is on the body of the enemy with this number, in a raid with this chance.
    /// Another one who had the number before has something else.
    pub fn chance((who, before): (u8, u16), chance: u64) -> u64 {
        chance ^ u64::from(who) << 32 ^ u64::from(before) << 48
    }

    /// What is on the body of one of them. The same seed always gives the same.
    pub fn loot(&self, seed: u64) -> impl Iterator<Item = &Carried> {
        let mut rng = Rng::new(seed);
        self.things().filter(move |thing| thing.is_there(&mut rng))
    }

    /// The same with everything there on its body, however seldom that is.
    #[cfg(test)]
    pub fn with_everything(mut self) -> Self {
        let seen = self.wears.iter_mut().chain(&mut self.equipped);
        for thing in seen.chain(&mut self.inventory) {
            thing.loot = 100;
        }
        self
    }

    pub fn shoots(&self) -> bool {
        self.attack.hits.is_some()
    }

    pub fn sprays(&self) -> bool {
        self.attack.sprays.is_some()
    }

    pub fn charges(&self) -> bool {
        self.attack.charges.is_some()
    }

    pub fn stamps(&self) -> bool {
        self.attack.stamps.is_some()
    }

    pub fn quakes(&self) -> bool {
        self.attack.quakes.is_some() || self.attack.current.is_some()
    }

    /// Whether one sees it put in another magazine.
    pub fn reloads(&self) -> bool {
        self.attack.reload_ms > 0
    }

    /// The part that is its coils, and the one that is there once those are broken.
    pub fn coils(&self) -> Option<[&str; 2]> {
        let air = self.air.as_ref()?;
        Some([&air.part, &air.torn])
    }

    /// Whether it lets shells fly.
    pub fn lobs(&self) -> bool {
        self.attack.lobs.is_some()
    }

    /// Whether it is an animal, that only runs away.
    pub fn is_game(&self) -> bool {
        self.flees.is_some()
    }

    pub fn is_machine(&self) -> bool {
        self.machine
    }

    /// The gun in its hand, if that is one, with what is on it.
    pub fn gun(&self) -> Result<Option<Gun>> {
        let Some(Carried { item, fitted, .. }) = &self.equipped else {
            return Ok(None);
        };
        placeholders::gun(item, fitted)
    }

    /// The same, unless it is only swung.
    pub fn fires(&self) -> Result<Option<Gun>> {
        let gun = self.gun()?;
        let is_swung = gun.as_ref().map(Gun::is_swung).transpose()?;
        Ok(gun.filter(|_| is_swung == Some(false)))
    }

    /// The folder of the magazine that is in that gun: the first of those it has with it that go in.
    pub fn magazine(&self) -> Result<Option<String>> {
        let Some(gun) = self.gun()? else {
            return Ok(None);
        };
        let takes = super::Weapon::load(gun.folder)?.magazines;
        let mut own = self.things().filter_map(|thing| {
            let loads = placeholders::loads(placeholders::kind(&thing.item).ok()?);
            match loads {
                Some(Loads::Magazine(id, _)) => takes.iter().find(|takes| *takes == id),
                _ => None,
            }
        });
        let id = own.next().or(takes.first());
        id.map(|id| Ok(format!("magazines/{}", super::name(id)?)))
            .transpose()
    }

    /// Whether a part of the model is there: those of its limbs, with the feet on its shins and every
    /// picture of its tracks, and what it has.
    pub fn shows(&self, part: &str) -> bool {
        let shin = part
            .strip_prefix("foot_")
            .map(|side| format!("shin_{side}"));
        let track = part
            .strip_prefix("track_")
            .and_then(|one| one.rsplit_once('_'));
        let track = track.map(|(side, _)| format!("track_{side}_0"));
        let whole = shin.or(track);
        let part = whole.as_deref().unwrap_or(part);
        let mut limbs = self.limbs.0.iter().flatten().chain(&self.shown);
        // The sleeves and the skirt of its vest are two parts each.
        let is_on_vest = || {
            let covers = self.covers().unwrap_or_default();
            covers.iter().any(|(_, own)| own == part)
        };
        limbs.any(|limb| limb == part)
            || self.things().any(|t| t.part.as_deref() == Some(part))
            || is_on_vest()
    }

    /// The model's folder in the core pack.
    fn folder(&self) -> String {
        let folder = self.model.rsplit_once('/').map_or("", |(folder, _)| folder);
        format!("npcs/{folder}")
    }

    pub fn shape(&self) -> Result<Shape> {
        Shape::load(&self.folder())
    }

    /// The folder in the core pack that its sounds are in.
    pub fn sounds(&self) -> String {
        format!("npcs/{}", self.sounds)
    }

    /// The name that its model goes by. All that share one have the same.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// The items it wears.
    fn worn(&self) -> Result<Vec<Item>> {
        let load = |worn: &Carried| Item::load(&Item::folder(&worn.item)?);
        self.wears.iter().map(load).collect()
    }

    /// The part that stands for what is on its hands, with the folder of that in the pack.
    pub fn gloves(&self) -> Result<Option<(&str, String)>> {
        for (item, worn) in self.worn()?.iter().zip(&self.wears) {
            if let (Some(_), Some(part)) = (&item.hands, worn.part.as_deref()) {
                return Ok(Some((part, Item::folder(&worn.item)?)));
            }
        }
        Ok(None)
    }

    /// What it fires: `damage` is what the usual round of its gun does in its hands, and others do more
    /// or less in the same proportion.
    fn loaded(&self, gun: &Weapon, damage: u16) -> Result<Loaded> {
        let usual = gun.round(gun.magazine.round);
        let own = self.things().find_map(|thing| {
            let magazine = magazine(&thing.item).ok()??;
            gun.takes(magazine).then_some((thing, magazine.holds))
        });
        let own = own.filter(|_| matches!(gun.loading, Loading::Magazines { .. }));
        let holds = own.map_or(gun.magazine.holds, |(_, holds)| holds);
        let from = own.map(|(thing, _)| thing).or(self.equipped.as_ref());
        let rounds = from.map_or(&[][..], |thing| &thing.pattern);
        ensure!(
            rounds.len() <= PATTERN,
            "pattern: more than {PATTERN} rounds"
        );
        let mut pattern = [None; PATTERN];
        let does = |round: &Round| f32::from(round.damage) * f32::from(round.pellets);
        for (load, id) in pattern.iter_mut().zip(rounds) {
            let kind = placeholders::round(placeholders::kind(id)?)?;
            ensure!(gun.fires(kind), "pattern: its gun does not fire {id}");
            let round = gun.round(kind);
            let part = does(&round) / does(&usual).max(1.0);
            *load = Some(Load {
                round: kind,
                damage: (f32::from(damage) * part).round() as u16,
                penetration: self.attack.penetration.unwrap_or(round.penetration),
                speed: round.speed,
                glows: round.traces != [0; 2],
            });
        }
        Ok(Loaded { holds, pattern })
    }

    /// Whether it is this very thing that it has in its hand.
    pub fn holds(&self, thing: &Carried) -> bool {
        let own = self.equipped.as_ref();
        own.is_some_and(|own| std::ptr::eq(own, thing))
    }

    /// Whether it is this very thing that it wears.
    pub fn wears(&self, thing: &Carried) -> bool {
        self.wears.iter().any(|worn| std::ptr::eq(worn, thing))
    }

    /// What protects it.
    fn protection(&self) -> Result<Protection> {
        let mut all = Protection::default();
        for (item, worn) in self.worn()?.iter().zip(&self.wears) {
            if let Some(armour) = item.armour {
                all.add(armour, None, worn.left(armour.holds()));
            }
            for (place, id) in worn.parts(item) {
                let takes = item.places.get(&place);
                ensure!(
                    takes.is_some_and(|takes| takes.contains(&id)),
                    "{id} does not go on {place} of {}",
                    worn.item
                );
                if let Some(armour) = Item::load(&Item::folder(&id)?)?.armour {
                    all.add(armour, Some(&place), worn.left(armour.holds()));
                }
            }
        }
        Ok(all)
    }

    /// What can break: what it covers, and its part of the model.
    pub fn covers(&self) -> Result<Vec<(backup_sim::health::Region, String)>> {
        let mut covers = Vec::new();
        for (item, worn) in self.worn()?.iter().zip(&self.wears) {
            let region = item.armour.and_then(|armour| armour.limb);
            if let Some((region, part)) = region.zip(worn.part.clone()) {
                covers.push((region.rules(), part));
            }
            for (region, id) in worn.reaches(item)? {
                for part in pair(&id) {
                    covers.push((region.rules(), part));
                }
            }
        }
        Ok(covers)
    }

    /// What the rules have to know. The boxes that can be hit are those of the model.
    pub fn rules(&self, shape: &Shape) -> Result<Kind> {
        let feet = shape.point("feet").context("the model has no feet")?;
        let mut boxes = Vec::new();
        for (limb, parts) in self.limbs.iter() {
            for part in parts {
                let mut pieces = shape.pieces.iter();
                let piece = pieces
                    .find(|piece| piece.name == *part)
                    .with_context(|| format!("limbs: the model has no {part}"))?;
                let size = piece.model.size();
                let place = |i: usize, n: i32| (n as f32 - feet[i]) * self.voxel;
                let corner =
                    |n: [i32; 3]| Vec3::new(place(0, n[0]), place(1, n[1]), place(2, n[2]));
                let high = std::array::from_fn(|i| piece.at[i] + size[i]);
                boxes.push(HitBox {
                    guard: self.guards.get(part).map(|plate| Guard {
                        stops: plate.stops,
                        rating: plate.level.rating(),
                    }),
                    times: self.weak.get(part).copied().unwrap_or(1),
                    serves: match self.coils() {
                        _ if self.cover.as_ref() == Some(part) => Serves::Cover,
                        Some([coils, _]) if coils == part => Serves::Coils,
                        _ => Serves::Nothing,
                    },
                    bare: LOW_PARTS.iter().any(|low| part.starts_with(low)),
                    ..HitBox::new(limb, corner(piece.at), corner(high))
                });
            }
        }
        ensure!(boxes.len() <= HitBoxes::MOST, "limbs: too many parts");
        let turns = |a_second: f32| Turn::from_degrees(a_second / STEP_RATE as f32).0;
        let limbs = match self.attack.limbs.is_empty() {
            true => enemies::Attack::LIMBS,
            false => Region::ALL.map(|region| self.attack.limbs.get(&region).copied().unwrap_or(0)),
        };
        let Protection { armour, plates } = self.protection()?;
        let gun = self.fires()?;
        let under = gun.as_ref().map_or(Ok(None), Gun::under)?;
        let gun = gun.map(|gun| gun.rules()).transpose()?;
        let launches = self.launches.as_ref();
        let launches = launches
            .map(|own| own.rules([gun, under], self.rounds_to_launch()?))
            .transpose()
            .context("launches")?;
        // A launcher is for that alone. Whoever is near is struck with it.
        let bursts = |gun: &Weapon| gun.round(gun.magazine.round).bursts.is_some();
        let has_launcher = gun.as_ref().is_some_and(bursts);
        ensure!(
            !has_launcher || (launches.is_some() || self.lobs()) && self.attack.hits.is_none(),
            "a launcher in its hand: it needs launches or lobs, and an attack without hits"
        );
        let gun = gun.filter(|_| !has_launcher);
        let round = gun.map(|gun| gun.round(gun.magazine.round));
        let of_round = "attack: damage and penetration, or a gun in its hand";
        let none = self.flees.map(|_| 0);
        let damage = (self.attack.damage).or(round.map(|round| round.damage));
        let damage = damage.or(none);
        let penetration = (self.attack.penetration).or(round.map(|round| round.penetration));
        let penetration = penetration.or(none.map(|_| 0));
        let loaded = match (gun, damage) {
            (Some(gun), Some(damage)) => self.loaded(&gun, damage)?,
            _ => Loaded::default(),
        };
        let (mut reach, mut recover) = (self.attack.reach, steps(self.attack.recover_ms));
        let mut stalks = None;
        if let Some(hunts) = self.hunts {
            let keeps = hunts.keeps.unwrap_or(u8::MAX);
            let role = match hunts.role {
                Hunting::Sniper => Role::Sniper,
                Hunting::Hunter => Role::Hunter,
                Hunting::Elite => Role::Elite,
                Hunting::Stalker => Role::Stalker {
                    flees: hunts.flees.unwrap_or(self.moves.hunts),
                },
                Hunting::Guard => Role::Guard { keeps },
                Hunting::Leader => {
                    let lobs = self.attack.lobs.context("attack.lobs: for leaders")?;
                    let lobs = Lobs {
                        from: lobs.from,
                        to: lobs.to,
                        wind_up: steps(lobs.wind_up_ms),
                        flies: steps(lobs.flies_ms),
                        every: steps(lobs.every_ms),
                        wide: lobs.wide,
                        damage: lobs.damage,
                        aside: lobs.aside,
                    };
                    Role::Leader { keeps, lobs }
                }
            };
            // Whoever lets shells fly needs no gun beside that.
            ensure!(
                gun.is_some() || self.lobs() || launches.is_some(),
                "hunts: it needs a gun in its hand"
            );
            let speed = gun.map_or(0, |gun| gun.round(gun.magazine.round).speed);
            let holds = loaded.holds;
            let (between, reloads) = match gun.map(|gun| gun.loading) {
                None => (0, 0),
                Some(Loading::Magazines {
                    out,
                    back_in,
                    slide_forward,
                }) => (0, out + back_in + slide_forward),
                // One by one, and each shot takes a hand.
                Some(Loading::Shells { each, pump }) => (pump, each * u16::from(holds) + pump),
            };
            if let Some(gun) = gun {
                let loads = loaded.pattern.iter().flatten();
                let slowest = loads.map(|load| load.speed).fold(speed, u16::min);
                reach = reach.min(f32::from(slowest) * FLIES);
                recover = recover.max(gun.between_shots).max(between);
            }
            stalks = Some(Stalks {
                role,
                notices: steps(hunts.notices_ms),
                hears_shots: (hunts.hears_shots * 100.0).round() as u16,
                leaves_after: hunts.leaves_after,
                speed,
                holds,
                reloads,
            });
        }
        let noise = round.map_or(0, |round| round.noise);
        Ok(Kind {
            faction: self.faction.map(Faction::from),
            calls: self.calls.and_then(|calls| {
                Some(Calls {
                    side: calls.of.or(self.faction)?.into(),
                    within: calls.within,
                    takes: steps(calls.takes_ms),
                    every: steps(calls.every_ms),
                })
            }),
            stalks,
            mends: self.mends.map(|mends| Mends {
                below: mends.below,
                times: mends.times,
                takes: steps(mends.takes_ms),
                gets: mends.gets,
                spoils: mends.spoils,
                speed: mends.speed,
                within: mends.within,
            }),
            wits: Wits {
                evades: self.evades.unwrap_or(!self.machine && self.flees.is_none()),
                throws: (self.throws.as_ref())
                    .map(|throws| throws.rules(self.grenades()))
                    .transpose()?,
                launches,
                tactics: self.tactics.into(),
                kneels: shape.clip("duck").is_ok(),
            },
            flees: self.flees.map(|flees| Flees {
                near: flees.near,
                hears_shots: (flees.hears_shots * 100.0).round() as u16,
                far: flees.far,
            }),
            body: Body {
                half_width: self.moves.half_width,
                height: self.moves.height,
            },
            eyes: self.senses.eyes,
            boxes: HitBoxes::new(boxes),
            air: self.air.as_ref().map_or(0, |air| air.holds),
            health: Health::new(self.health.0, armour).with_plates(plates),
            roams: self.moves.roams,
            hunts: self.moves.hunts,
            keeps: self.moves.keeps,
            turns: turns(self.moves.turns_per_second),
            strides: self.moves.strides,
            weaves: Turn::from_degrees(self.moves.weaves).0,
            flinches: self.flinches,
            staggers: self.staggers,
            sees: self.senses.sees,
            sees_in_dark: self.worn()?.iter().any(|item| item.night.is_some()),
            hears: self.senses.hears,
            tracks: self.senses.tracks,
            startled: steps(self.senses.startled_ms),
            attack: enemies::Attack {
                reach,
                wind_up: steps(self.attack.wind_up_ms),
                recover,
                damage: damage.context(of_round)?,
                limbs,
                penetration: penetration.context(of_round)?,
                hits: self.attack.hits,
                shots: self.attack.shots,
                between: steps(self.attack.between_ms),
                noise,
                is_muffled: round.is_some_and(|round| round.muffled),
                holds: loaded.holds,
                reload: steps(self.attack.reload_ms),
                pattern: loaded.pattern,
                spray: self.attack.sprays.map(|sprays| Spray {
                    reach: sprays.reach,
                    lasts: steps(sprays.lasts_ms),
                    every: steps(sprays.every_ms),
                    wide: sprays.degrees.to_radians().cos(),
                    turns: turns(sprays.turns_per_second),
                }),
                charge: self.attack.charges.map(|charges| Charge {
                    from: charges.from,
                    to: charges.to,
                    speed: charges.speed,
                    stride: charges.stride,
                    wind_up: steps(charges.wind_up_ms),
                    lasts: steps(charges.lasts_ms),
                    turns: turns(charges.turns_per_second),
                    damage: charges.damage,
                    dazed: steps(charges.dazed_ms),
                    every: steps(charges.every_ms),
                }),
                quake: self.attack.quakes.map(Quakes::rules),
                stamp: self.attack.stamps.map(Quakes::rules),
                current: self.attack.current.map(Live::rules),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::health::{Limb, Region};

    use super::*;

    /// Sleeves and the skirt of a vest protect an enemy as they do a player: not its forearms and shins.
    #[test]
    fn whoever_wears_sleeves_has_bare_forearms() {
        for id in ["solenya_d", "rick_guard_k74"] {
            let npc = Npc::load(id).unwrap();
            let shape = npc.shape().unwrap();
            let armour = npc.protection().unwrap().armour;
            for region in [Region::Arms, Region::Legs] {
                assert!(armour[region as usize].holds > 0, "{id} {region:?}");
            }
            let covers = npc.covers().unwrap();
            assert!(covers.len() >= 5, "{id}: {covers:?}");
            for (_, part) in &covers {
                assert!(npc.shows(part), "{id}: {part}");
                assert!(
                    shape.pieces.iter().any(|piece| piece.name == *part),
                    "{id}: {part}"
                );
            }
            let rules = npc.rules(&shape).unwrap();
            let bare = rules.boxes.iter().filter(|part| part.bare).count();
            assert_eq!(bare, 6, "{id}");
        }
    }

    #[test]
    fn a_bandit_can_be_hit_where_it_is_seen() {
        let npc = Npc::load("bandit_a").unwrap();
        let shape = npc.shape().unwrap();
        let kind = npc.rules(&shape).unwrap();
        let at = |x: f32, y: f32| {
            let from = Vec3::new(x, y, -5.0);
            let hit = kind
                .boxes
                .first_hit(Vec3::ZERO, Turn(0), from, Vec3::new(0.0, 0.0, 1.0));
            hit.map(|(_, limb)| limb)
        };
        assert_eq!(at(0.0, 1.65), Some(Limb::Head));
        assert_eq!(at(0.0, 1.2), Some(Limb::Torso));
        assert_eq!(at(0.29, 1.2), Some(Limb::RightArm));
        assert_eq!(at(-0.29, 1.2), Some(Limb::LeftArm));
        assert_eq!(at(-0.12, 0.4), Some(Limb::LeftLeg));
        assert_eq!(at(0.12, 0.4), Some(Limb::RightLeg));
        assert_eq!(at(0.0, 2.0), None);
        assert_eq!(at(0.6, 1.2), None);
        // The front is where he looks: what is on his face sticks out ahead.
        let head = kind.boxes.iter().find(|b| b.limb == Limb::Head).unwrap();
        assert!(-head.low.z > head.high.z, "{head:?}");
        let covered = npc.covers().unwrap();
        let worn = [(Region::Head, "helmet"), (Region::Torso, "vest")];
        assert_eq!(covered, worn.map(|(region, part)| (region, part.into())));
        assert!(kind.health.armour(Limb::Torso).holds > 0);
    }

    #[test]
    fn every_limb_has_health_and_parts_of_its_own() {
        let raids = ["factory", "forest", "dam"].map(|id| {
            let raid = crate::content::pack::Raid::load(id).unwrap();
            crate::content::cast::Cast::of_raid(&raid, 0, 1).unwrap()
        });
        for npc in raids.iter().flat_map(|cast| &cast.npcs) {
            let kind = npc.rules(&npc.shape().unwrap()).unwrap();
            for limb in Limb::ALL {
                let own = kind.boxes.iter().filter(|part| part.limb == limb);
                let own: Vec<f32> = own.map(|part| part.low.x + part.high.x).collect();
                let middle = own.iter().sum::<f32>();
                assert!(!own.is_empty(), "{}: {limb:?}", npc.id);
                let is_right = match limb {
                    Limb::Head | Limb::Torso => continue,
                    Limb::LeftArm | Limb::LeftLeg => middle < 0.0,
                    Limb::RightArm | Limb::RightLeg => middle > 0.0,
                };
                assert!(is_right, "{}: {limb:?} is at {middle}", npc.id);
            }
        }
    }

    #[test]
    fn what_is_written_for_both_sides_at_once_is_refused_and_says_why() {
        let read = |text: &str| serde_json::from_str::<ByLimb<u16>>(text);
        let six = r#""head": 1, "torso": 2, "left_arm": 3, "right_arm": 4"#;
        let whole = format!(r#"{{{six}, "left_leg": 5, "right_leg": 6}}"#);
        assert_eq!(read(&whole).unwrap(), ByLimb([1, 2, 3, 4, 5, 6]));
        for (rest, says) in [
            (
                r#""legs": 5"#,
                "legs: each side has its own now, left_leg and right_leg",
            ),
            (r#""left_leg": 5"#, "right_leg is missing"),
            (
                r#""left_leg": 5, "right_leg": 6, "tail": 1"#,
                "tail is not a limb",
            ),
        ] {
            let error = read(&format!("{{{six}, {rest}}}")).unwrap_err();
            assert!(error.to_string().contains(says), "{error}");
        }
    }

    #[test]
    fn the_two_bandits_have_different_things() {
        let [a, b] = ["bandit_a", "bandit_b"].map(|id| Npc::load(id).unwrap());
        let guns = [&a, &b].map(|npc| npc.gun().unwrap());
        assert_eq!(guns, [None, Some(Gun::new("weapons/g9"))]);
        assert_eq!(b.equipped.as_ref().unwrap().part.as_deref(), Some(HELD));
        let shows =
            |npc: &Npc| ["helmet", "wrench", "backpack", "head"].map(|part| npc.shows(part));
        assert_eq!(shows(&a), [true, true, false, true]);
        assert_eq!(shows(&b), [false, false, true, true]);
        let shape = a.shape().unwrap();
        assert!(a.rules(&shape).unwrap().attack.hits.is_none());
        assert!(b.rules(&shape).unwrap().attack.hits.is_some());
        for npc in [&a, &b] {
            for thing in npc.things() {
                crate::content::placeholders::kind(&thing.item).unwrap();
                // The game has its own hands.
                let gloves = npc.gloves().unwrap().map(|(part, _)| part);
                let part = thing.part.as_deref();
                let part = part.filter(|part| *part != HELD && gloves != Some(*part));
                let is_there = |part| shape.pieces.iter().any(|piece| piece.name == part);
                assert!(part.is_none_or(is_there), "{part:?}");
            }
        }
    }

    /// A hunter has one tracer on two others. Whoever has no pattern fires what its gun usually does.
    #[test]
    fn what_an_enemy_fires_is_what_is_in_its_magazine() {
        let attack = |id: &str| {
            let npc = Npc::load(id).unwrap();
            npc.rules(&npc.shape().unwrap()).unwrap().attack
        };
        let hunter = attack("hunter");
        let loads: Vec<_> = hunter.pattern.iter().flatten().collect();
        assert_eq!(
            loads.iter().map(|one| one.glows).collect::<Vec<_>>(),
            [false, false, true]
        );
        assert_eq!(
            (loads[0].damage, loads[0].penetration),
            (hunter.damage, hunter.penetration)
        );
        assert_ne!(loads[2].round, loads[0].round);
        assert_eq!(hunter.holds, 30);
        for id in ["raider_a", "raider_b", "raider_c", "sniper", "bandit_b"] {
            let attack = attack(id);
            assert!(
                attack.holds > 0 && attack.pattern == [None; PATTERN],
                "{id}"
            );
        }
    }

    #[test]
    fn loot_goes_by_its_chance() {
        let npc = Npc::load("bandit_a").unwrap();
        let bodies = 2000;
        for thing in npc.things() {
            let found = (0..bodies).filter(|seed| npc.loot(*seed).any(|t| t.item == thing.item));
            let percent = found.count() as f32 * 100.0 / bodies as f32;
            let off = (percent - f32::from(thing.loot)).abs();
            assert!(off < 4.0, "{}: {percent}", thing.item);
        }
    }
}
