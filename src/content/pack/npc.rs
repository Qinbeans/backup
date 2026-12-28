use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{self, HitBox, HitBoxes, Kind};
use backup_sim::health::Health;
use backup_sim::level::collision::Body;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;
use serde_json::Value;

use super::item::Limb;
use super::{Item, Protection, file};
use crate::config::paths;
use crate::content::kit::Gun;
use crate::content::models::Shape;
use crate::content::placeholders;

/// The part that stands for what is in its hand, where that is a model of its own.
pub const HELD: &str = "held";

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
    /// The folder of its sounds, beside this file.
    sounds: String,
    /// The edge of a voxel, in metres.
    pub voxel: f32,
    /// How much of red, green and blue light it throws back.
    #[serde(default = "plain")]
    pub tint: [f32; 3],
    health: BTreeMap<Limb, u16>,
    /// The parts of the model that belong to each limb.
    limbs: BTreeMap<Limb, Vec<String>>,
    #[serde(default)]
    wears: Vec<Carried>,
    equipped: Option<Carried>,
    #[serde(default)]
    inventory: Vec<Carried>,
    moves: Moves,
    senses: Senses,
    attack: Attack,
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
    /// If it is rounds or a magazine: the least and the most there are of them. All that there
    /// can be, if it does not say.
    count: Option<[u16; 2]>,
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

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Moves {
    half_width: f32,
    height: f32,
    roams: f32,
    hunts: f32,
    turns_per_second: f32,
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
    damage: u16,
    /// What its blows or shots get through armour with.
    penetration: u8,
    /// If it shoots: how many of a hundred shots hit somebody close by who stands still.
    hits: Option<u8>,
    /// And how many it fires one after another, with this much time from one to the next.
    #[serde(default = "one")]
    shots: u8,
    #[serde(default)]
    between_ms: u32,
}

fn one() -> u8 {
    1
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
        let mut npc: Self = file::json(&path)?;
        if let Some(held) = &mut npc.equipped {
            held.part.get_or_insert_with(|| HELD.into());
        }
        let check = || -> Result<()> {
            ensure!(npc.id == id, "id is not the file's name");
            file::beside(&path, &npc.model).context("model")?;
            let sounds = path.with_file_name(&npc.sounds);
            ensure!(
                !npc.sounds.contains("..") && sounds.is_dir(),
                "sounds: there is no such folder"
            );
            for thing in npc.things() {
                thing.check()?;
            }
            for limb in [Limb::Head, Limb::Torso, Limb::Arms, Limb::Legs] {
                let health = npc.health.get(&limb).copied().unwrap_or(0);
                ensure!(health > 0, "health: {limb:?} has none");
            }
            let Moves {
                half_width,
                height,
                roams,
                hunts,
                turns_per_second,
            } = npc.moves;
            let Senses {
                eyes, sees, hears, ..
            } = npc.senses;
            for (field, value, most) in [
                ("voxel", npc.voxel, 0.25),
                ("moves.half_width", half_width, 0.45),
                ("moves.height", height, 4.0),
                ("moves.roams", roams, 10.0),
                ("moves.hunts", hunts, 10.0),
                ("moves.turns_per_second", turns_per_second, 3600.0),
                ("senses.eyes", eyes, height),
                ("senses.sees", sees, 100.0),
                ("senses.hears", hears, 100.0),
                ("attack.reach", npc.attack.reach, 40.0),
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

    /// What is on the body of one of them. The same seed always gives the same.
    pub fn loot(&self, seed: u64) -> impl Iterator<Item = &Carried> {
        let mut rng = Rng::new(seed);
        self.things().filter(move |thing| thing.is_there(&mut rng))
    }

    /// The gun in its hand, if that is one, with what is on it.
    pub fn gun(&self) -> Result<Option<Gun>> {
        let Some(Carried { item, fitted, .. }) = &self.equipped else {
            return Ok(None);
        };
        placeholders::gun(item, fitted)
    }

    /// Whether a part of the model is there: those of its limbs, and what it has.
    pub fn shows(&self, part: &str) -> bool {
        let mut limbs = self.limbs.values().flatten();
        limbs.any(|limb| limb == part) || self.things().any(|t| t.part.as_deref() == Some(part))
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

    /// What can break: which limb it covers, and its part of the model.
    pub fn covers(&self) -> Result<Vec<(backup_sim::health::Limb, &str)>> {
        let worn = self.worn()?;
        let covers = worn.iter().zip(&self.wears).filter_map(|(item, worn)| {
            let limb = item.armour?.limb?.rules();
            Some((limb, worn.part.as_deref()?))
        });
        Ok(covers.collect())
    }

    /// What the rules have to know. The boxes that can be hit are those of the model.
    pub fn rules(&self, shape: &Shape) -> Result<Kind> {
        let feet = shape.point("feet").context("the model has no feet")?;
        let mut boxes = Vec::new();
        for (limb, parts) in &self.limbs {
            for part in parts {
                let mut pieces = shape.pieces.iter();
                let piece = pieces
                    .find(|piece| piece.name == *part)
                    .with_context(|| format!("limbs: the model has no {part}"))?;
                let size = piece.model.size();
                let place = |i: usize, n: i32| (n as f32 - feet[i]) * self.voxel;
                let corner =
                    |n: [i32; 3]| Vec3::new(place(0, n[0]), place(1, n[1]), place(2, n[2]));
                boxes.push(HitBox {
                    limb: limb.rules(),
                    low: corner(piece.at),
                    high: corner(std::array::from_fn(|i| piece.at[i] + size[i])),
                });
            }
        }
        ensure!(boxes.len() <= HitBoxes::MOST, "limbs: too many parts");
        let health = [Limb::Head, Limb::Torso, Limb::Arms, Limb::Legs];
        let turns = self.moves.turns_per_second / STEP_RATE as f32;
        let Protection { armour, plates } = self.protection()?;
        Ok(Kind {
            body: Body {
                half_width: self.moves.half_width,
                height: self.moves.height,
            },
            eyes: self.senses.eyes,
            boxes: HitBoxes::new(boxes),
            health: Health::new(health.map(|limb| self.health[&limb]), armour).with_plates(plates),
            roams: self.moves.roams,
            hunts: self.moves.hunts,
            turns: Turn::from_degrees(turns).0,
            sees: self.senses.sees,
            hears: self.senses.hears,
            tracks: self.senses.tracks,
            startled: steps(self.senses.startled_ms),
            attack: enemies::Attack {
                reach: self.attack.reach,
                wind_up: steps(self.attack.wind_up_ms),
                recover: steps(self.attack.recover_ms),
                damage: self.attack.damage,
                penetration: self.attack.penetration,
                hits: self.attack.hits,
                shots: self.attack.shots,
                between: steps(self.attack.between_ms),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::health::Limb;

    use super::*;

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
        assert_eq!(at(0.29, 1.2), Some(Limb::Arms));
        assert_eq!(at(-0.12, 0.4), Some(Limb::Legs));
        assert_eq!(at(0.0, 2.0), None);
        assert_eq!(at(0.6, 1.2), None);
        // The front is where he looks: what is on his face sticks out ahead.
        let head = kind.boxes.iter().find(|b| b.limb == Limb::Head).unwrap();
        assert!(-head.low.z > head.high.z, "{head:?}");
        let covered = npc.covers().unwrap();
        assert_eq!(covered, [(Limb::Head, "helmet"), (Limb::Torso, "vest")]);
        assert!(kind.health.armour(Limb::Torso).holds > 0);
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
