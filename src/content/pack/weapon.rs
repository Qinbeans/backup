use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::player::{self, HEARD, Loading, Mixed, POSITIONS, ROUNDS, Recoil, TUBE};
use backup_sim::utils::angle::Turn;
use serde::Deserialize;
use serde_json::Value;

use super::{Again, Ammo, Changes, Dot, Item, Magazine, Shine, Swing, Terms, extends, file, swing};
use crate::config::paths;
use crate::content::models::bolted;

/// `weapons/<id>/weapon.json`
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    pub id: String,
    pub name: String,
    /// What is said about it to whoever looks closer.
    #[serde(default)]
    pub description: String,
    /// What a new one costs.
    pub price: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Beside this file.
    pub model: String,
    /// What it does if it is no gun, but only swung with both hands. Then all of the file that is about shots
    /// and loading is left out.
    pub swing: Option<Swing>,
    pub calibre: String,
    /// The full ids of those that fit.
    #[serde(default)]
    pub magazines: Vec<String>,
    /// Instead of magazines.
    pub tube: Option<Tube>,
    pub muzzle: Muzzle,
    /// Its positions in order. It begins in the first that fires.
    selector: Vec<Selector>,
    fire: Fire,
    recoil: Kick,
    spread: Spread,
    /// What something changes that is a part of it for good, such as a silencer that does not
    /// come off.
    #[serde(default)]
    built_in: Changes,
    reload: Vec<Stage>,
    check_ms: u32,
    pub handling: Handling,
    /// The full ids of the items that go on each named point of the model.
    #[serde(default)]
    pub places: BTreeMap<String, Vec<String>>,
    /// What some of those need first or cannot be with on this gun, besides what their own files
    /// say, by their ids.
    #[serde(default)]
    pub parts: BTreeMap<String, Terms>,
    /// What is on them to begin with.
    #[serde(default)]
    pub comes_with: BTreeMap<String, String>,
    /// The places that nothing can be fired from without something there.
    #[serde(default)]
    pub needs: Vec<String>,
    /// What is different while there is nothing at a place.
    #[serde(default)]
    without: BTreeMap<String, Changes>,
}

/// What is on a gun, by the names of the places.
pub type Fitted = BTreeMap<String, Item>;

/// The place for a second sight, and those of the first one.
pub const CANTED: &str = "canted";
/// The place behind a sight, for what enlarges that.
pub const MAGNIFIER: &str = "magnifier";

/// What does the same as another one of its kind, so that two are no better than one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Alike {
    Shines(Shine),
    Grip,
}

impl Alike {
    fn of(place: &str, item: &Item) -> Option<Self> {
        let is_grip = place == "under" || place == "under_2";
        let shines = item.shines.map(|shines| Self::Shines(shines.kind));
        shines.or(is_grip.then_some(Self::Grip))
    }
}

const FIRST_SIGHT: [&str; 2] = ["sight", "scope"];

/// What a magnifier on a gun does to it in the rules, if there is one.
fn magnifier(fitted: &Fitted) -> Option<player::Magnifier> {
    let own = fitted.get(MAGNIFIER)?.magnifier?;
    let percent = |by: f32| (by * 100.0).round() as u16;
    Some(player::Magnifier {
        aim: percent(own.raise_ms),
        spread: percent(own.aimed),
    })
}

/// What is seen in the first sight of a gun, if there is anything.
pub fn first_dot(fitted: &Fitted) -> Option<&Dot> {
    let mut others = fitted.iter().filter(|(place, _)| *place != CANTED);
    others.find_map(|(_, item)| item.dot.as_ref())
}

/// Under the barrel, for shells that go in one by one.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tube {
    pub holds: u8,
    /// The full ids of those that fit.
    pub shells: Vec<String>,
}

/// How fast it throws what it usually fires.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Muzzle {
    /// The full id of its usual round.
    pub round: String,
    /// Metres a second, from its own barrel.
    pub speed: u16,
}

impl Muzzle {
    pub(super) fn check(&self) -> Result<()> {
        let speed = self.speed;
        ensure!(
            (1..=2000).contains(&speed),
            "muzzle.speed is {speed}, and has to be from 1 to 2000"
        );
        Ok(())
    }

    /// That of its usual round.
    pub fn calibre(&self) -> Result<String> {
        Ok(Ammo::load(&self.round)?.calibre)
    }
}

/// Metres a second. What leaves a gun slower is much quieter, by this.
const SOUND: u16 = 340;
const QUIET: f32 = 0.4;
/// What leaves less than this of the noise makes it hard to say where that comes from.
const MUFFLED: f32 = 0.7;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fire {
    rounds_per_minute: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Selector {
    Safe,
    /// One shot for each pull of the trigger.
    Semi,
    /// The same, with the pump worked by hand after each. Only for guns with a tube.
    Pump,
    /// The same with a bolt. Only for guns with magazines, and for no other way to fire beside it.
    Bolt,
    Auto,
    #[serde(rename = "2-round")]
    TwoRound,
    #[serde(rename = "3-round")]
    ThreeRound,
    #[serde(rename = "4-round")]
    FourRound,
}

impl From<Selector> for player::Mode {
    fn from(position: Selector) -> Self {
        match position {
            Selector::Safe => Self::Safe,
            Selector::Semi => Self::Semi,
            Selector::Pump => Self::Pump,
            Selector::Bolt => Self::Bolt,
            Selector::Auto => Self::Auto,
            Selector::TwoRound => Self::Burst(2),
            Selector::ThreeRound => Self::Burst(3),
            Selector::FourRound => Self::Burst(4),
        }
    }
}

/// In degrees.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kick {
    up: f32,
    side: f32,
    recover_ms: u32,
    /// How far the gun itself jumps up at the hip, and how far it is pushed back, in metres.
    jump: f32,
    push: f32,
}

/// How far off a shot can be, in degrees.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spread {
    hip: f32,
    aimed: f32,
    /// How far each pellet can be off from the middle of the shot.
    #[serde(default)]
    pellets: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    stage: StageName,
    ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StageName {
    MagazineOut,
    MagazineIn,
    SlideForward,
    Shell,
    Pump,
    /// A bolt that is worked by hand, there and after each shot.
    Bolt,
}

/// How a gun is held. Lengths are in metres and seen from the eye: to the right, up, and
/// back.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handling {
    /// Where its grip is while it is not aimed.
    pub held: [f32; 3],
    /// From the eye to the gun's `aim` point while it is. Nearer makes the rear sight larger.
    pub eye: f32,
    /// From the one to the other.
    pub raise_ms: u32,
    /// Taking it out, until it can be used, and putting it away. Together with the other
    /// gun's they should stay shorter than a reload.
    pub draw_ms: u32,
    pub stow_ms: u32,
}

/// How a shot moves the gun itself at the hip: up, in degrees, and back, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jump {
    pub up: f32,
    pub back: f32,
}

/// The nearest number of the rules' steps, but at least one.
pub(super) fn steps(ms: u32) -> u16 {
    let steps = (ms * STEP_RATE + 500) / 1000;
    steps.clamp(1, u32::from(u16::MAX)) as u16
}

/// In the steps that the rules count angles in.
fn angle(degrees: f32) -> u16 {
    Turn::from_degrees(degrees).0
}

impl Weapon {
    /// From its folder in the core pack, such as `weapons/g9`.
    pub fn load(folder: &str) -> Result<Self> {
        let name = folder.strip_prefix("weapons/");
        let name = name.with_context(|| format!("{folder} is no weapon"))?;
        let read = Value::Object(swing::filled(extends::read("weapon", name)?)?);
        let path = paths::core_pack()?.join(folder).join("weapon.json");
        let read = || -> Result<Self> {
            let mut weapon: Self = serde_json::from_value(read)?;
            weapon.check(folder)?;
            weapon.widen(folder)?;
            file::beside(&path, &weapon.model).context("model")?;
            Ok(weapon)
        };
        read().with_context(|| format!("{} is broken", path.display()))
    }

    /// A rail holds more than one thing. What is beside the barrel goes on either side of it, and on top and
    /// below too. Whether there are rails for that, the models tell.
    fn widen(&mut self, folder: &str) -> Result<()> {
        let mut lights: Vec<String> = Vec::new();
        for side in ["left", "right"] {
            for id in self.places.get(side).into_iter().flatten() {
                if !lights.contains(id) {
                    lights.push(id.clone());
                }
            }
        }
        if lights.is_empty() {
            return Ok(());
        }
        let mut more = vec!["left", "left_2", "right", "right_2"];
        more.extend(self.places.contains_key("sight").then_some("top_2"));
        for place in more {
            self.places.insert(place.into(), lights.clone());
        }
        if let Some(grips) = self.places.get("under") {
            let both = lights.iter().chain(grips).cloned().collect();
            self.places.insert("under_2".into(), both);
        }
        let guards = self.places.get("handguard").into_iter().flatten();
        for (mount, takes) in bolted::sections(folder, guards)? {
            self.places.insert(mount.into(), takes);
        }
        Ok(())
    }

    pub fn jump(&self) -> Jump {
        Jump {
            up: self.recoil.jump,
            back: self.recoil.push,
        }
    }

    /// Whether it throws shells and not cases of brass, however it is loaded.
    pub fn throws_shells(&self) -> bool {
        self.tags.iter().any(|tag| tag == "shotgun")
    }

    /// What these things change, and what is missing.
    pub fn changes(&self, fitted: &Fitted) -> Changes {
        let missing = self.without.iter();
        let missing = missing.filter(|(place, _)| !fitted.contains_key(*place));
        // A second one of the same kind is only more to carry.
        let (several, others): (Vec<_>, Vec<_>) = fitted
            .iter()
            .map(|(place, item)| (Alike::of(place, item), item.changes))
            .partition(|(alike, _)| alike.is_some());
        let groups = [
            Alike::Shines(Shine::Torch),
            Alike::Shines(Shine::Laser),
            Alike::Grip,
        ];
        let groups = groups.map(|group| {
            let same = several.iter().filter(|(alike, _)| *alike == Some(group));
            Changes::of_alike(same.map(|(_, changes)| *changes))
        });
        let all = others.into_iter().map(|(_, changes)| changes);
        let all = all.chain(groups).chain([self.built_in]);
        Changes::together(all.chain(missing.map(|(_, changes)| *changes)))
    }

    /// How it is aimed with a second sight, if it has one. What the first one changes is left out.
    fn canted(&self, fitted: &Fitted) -> Option<player::Canted> {
        let own = fitted.get(CANTED)?.canted?;
        let mut others = fitted.clone();
        others.retain(|place, _| !FIRST_SIGHT.contains(&place.as_str()));
        let changes = self.changes(&others);
        let raise = self.handling.raise_ms as f32 * changes.raise_ms * own.raise_ms;
        Some(player::Canted {
            aim_steps: steps(raise as u32),
            spread: angle(self.spread.aimed * changes.aimed * own.aimed),
        })
    }

    /// What it usually fires with these things on it: what one of them brings, or its own.
    pub fn muzzle<'a>(&'a self, fitted: &'a Fitted) -> &'a Muzzle {
        let mut brought = fitted.values().filter_map(|item| item.muzzle.as_ref());
        brought.next().unwrap_or(&self.muzzle)
    }

    /// Its speed with these things fitted: what its usual round leaves at.
    pub fn speed(&self, fitted: &Fitted) -> u16 {
        let by = self.changes(fitted).speed;
        (f32::from(self.muzzle(fitted).speed) * by).round() as u16
    }

    /// What one of this kind of round does when fired from it, with these things fitted.
    pub fn round(&self, ammo: &Ammo, fitted: &Fitted) -> Result<player::Round> {
        let usual = Ammo::load(&self.muzzle(fitted).round)?;
        ensure!(
            ammo.calibre == usual.calibre,
            "{} and core:{} have different calibres",
            self.id,
            ammo.id
        );
        let changes = self.changes(fitted);
        // Both the gun and what is on it make any round faster or slower by the same part.
        let by = f32::from(self.speed(fitted)) / f32::from(usual.speed);
        let speed = (f32::from(ammo.speed) * by).round() as u16;
        let quiet = if speed < SOUND { QUIET } else { 1.0 };
        let noise = f32::from(HEARD) * ammo.loud * changes.loud * quiet;
        Ok(player::Round {
            kind: super::number("ammo", &format!("core:{}", ammo.id))?,
            pellets: ammo.pellets,
            // The same area, whatever its shape.
            pattern: [changes.flat.sqrt(), 1.0 / changes.flat.sqrt()]
                .map(|by| angle(self.spread.pellets * ammo.pattern * changes.pattern * by)),
            damage: ammo.damage,
            penetration: (f32::from(ammo.penetration) * by).round().min(255.0) as u8,
            kick: (ammo.recoil * 100.0).round() as u16,
            speed,
            slows: ammo.flight(speed).slows,
            noise: noise.round().clamp(1.0, 255.0) as u8,
            muffled: changes.loud < MUFFLED,
            bursts: ammo.bursting(speed),
            traces: ammo
                .tracer
                .map_or([0; 2], |tracer| [tracer.lights, tracer.burns_out]),
        })
    }

    /// The full ids of the rounds that it can fire with these things on it, the usual one first.
    pub fn fires(&self, fitted: &Fitted) -> Result<Vec<String>> {
        if self.swing.is_some() {
            return Ok(Vec::new());
        }
        let muzzle = self.muzzle(fitted);
        let mut all = match &self.tube {
            Some(tube) => tube.shells.clone(),
            None => Ammo::of_calibre(&muzzle.calibre()?)?,
        };
        all.sort_by_key(|id| *id != muzzle.round);
        Ok(all)
    }

    /// The ids of what it is loaded with.
    pub fn takes(&self) -> &[String] {
        match &self.tube {
            Some(tube) => &tube.shells,
            None => &self.magazines,
        }
    }

    fn check(&self, folder: &str) -> Result<()> {
        let within = |field: &str, value: f32, range: RangeInclusive<f32>| {
            let (low, high) = (range.start(), range.end());
            ensure!(
                range.contains(&value),
                "{field} is {value}, and has to be from {low} to {high}"
            );
            Ok(())
        };
        ensure!(
            folder.rsplit('/').next() == Some(&self.id),
            "id is not the folder's name"
        );
        if let Some(swing) = &self.swing {
            ensure!(self.places.is_empty(), "swing: nothing goes on it");
            return swing.check();
        }
        let all = &self.selector[..];
        ensure!(
            all.len() <= POSITIONS,
            "selector has more than {POSITIONS} positions"
        );
        ensure!(
            all.iter().any(|position| *position != Selector::Safe),
            "selector has no position that fires"
        );
        let twice = |i: usize| all[..i].contains(&all[i]);
        ensure!(!(0..all.len()).any(twice), "selector has a position twice");
        ensure!(
            self.tube.is_some() || !all.contains(&Selector::Pump),
            "selector: only a gun with a tube has a pump"
        );
        let has_bolt = all.contains(&Selector::Bolt);
        let others = [Selector::Safe, Selector::Bolt];
        ensure!(
            !has_bolt || self.tube.is_none() && all.iter().all(|one| others.contains(one)),
            "selector: beside a bolt that is worked by hand there is only safe, and no tube"
        );
        let rate = self.fire.rounds_per_minute as f32;
        within("fire.rounds_per_minute", rate, 1.0..=3600.0)?;
        within("recoil.up", self.recoil.up, 0.0..=30.0)?;
        within("recoil.side", self.recoil.side, 0.0..=30.0)?;
        within("recoil.jump", self.recoil.jump, 0.0..=45.0)?;
        within("recoil.push", self.recoil.push, 0.0..=0.2)?;
        within("spread.pellets", self.spread.pellets, 0.0..=30.0)?;
        within("spread.hip", self.spread.hip, 0.0..=30.0)?;
        within("spread.aimed", self.spread.aimed, 0.0..=30.0)?;
        let stages: Vec<_> = self.reload.iter().map(|stage| stage.stage).collect();
        use StageName::{Bolt, MagazineIn, MagazineOut, Pump, Shell, SlideForward};
        match &self.tube {
            Some(tube) => {
                ensure!(self.magazines.is_empty(), "it has a tube and magazines");
                ensure!(stages == [Shell, Pump], "reload has to be shell and pump");
                let is_worked = self.reload[1].ms > 0;
                ensure!(
                    is_worked == all.contains(&Selector::Pump) && (tube.holds > 0 || !is_worked),
                    "a drum or a single barrel has no pump, and a pump takes some ms"
                );
            }
            None if has_bolt => ensure!(
                stages == [MagazineOut, MagazineIn, Bolt],
                "reload has to be magazine_out, magazine_in and bolt"
            ),
            None => ensure!(
                stages == [MagazineOut, MagazineIn, SlideForward],
                "reload has to be magazine_out, magazine_in and slide_forward"
            ),
        }
        ensure!(!self.takes().is_empty(), "nothing can be loaded into it");
        self.muzzle.check()?;
        ensure!(
            self.muzzle.calibre()? == self.calibre,
            "muzzle.round is not of its calibre"
        );
        if let Some(tube) = &self.tube {
            ensure!(usize::from(tube.holds) <= TUBE, "tube.holds is over {TUBE}");
            ensure!(
                tube.shells.contains(&self.muzzle.round),
                "muzzle.round does not go into the tube"
            );
        }
        ensure!(
            !self.places.contains_key("magazine"),
            "places: magazine is there by itself"
        );
        for id in self.parts.keys() {
            let mut all = self.places.values().flatten();
            ensure!(all.any(|part| part == id), "parts: {id} goes nowhere on it");
        }
        for (place, item) in &self.comes_with {
            let takes = self.places.get(place);
            ensure!(
                takes.is_some_and(|takes| takes.contains(item)),
                "comes_with: {item} does not go on {place}"
            );
        }
        for place in &self.needs {
            ensure!(
                self.comes_with.contains_key(place),
                "needs: it does not come with anything at {place}"
            );
        }
        self.built_in.check().context("built_in")?;
        for (place, changes) in &self.without {
            ensure!(
                self.places.contains_key(place),
                "without: there is no place {place}"
            );
            let changes = changes.check();
            changes.with_context(|| format!("without.{place}"))?;
        }
        let stages = self.reload.iter().map(|stage| ("reload.ms", stage.ms));
        // One without a pump says 0 there.
        let stages = stages.filter(|(_, ms)| *ms > 0 || self.tube.is_none());
        for (field, ms) in stages.chain([
            ("recoil.recover_ms", self.recoil.recover_ms),
            ("check_ms", self.check_ms),
            ("handling.raise_ms", self.handling.raise_ms),
            ("handling.draw_ms", self.handling.draw_ms),
            ("handling.stow_ms", self.handling.stow_ms),
        ]) {
            within(field, ms as f32, 1.0..=60_000.0)?;
        }
        for length in self.handling.held {
            within("handling.held", length, -2.0..=2.0)?;
        }
        within("handling.eye", self.handling.eye, 0.01..=2.0)
    }

    /// Steps from one shot to the next, at this part of its rate.
    fn between_shots(&self, rate: f32) -> u16 {
        steps(((60_000 / self.fire.rounds_per_minute) as f32 / rate) as u32)
    }

    /// What a trigger that is pushed forward again does on it.
    fn again(&self, again: Again) -> player::Again {
        let percent = |by: f32| (by * 100.0).round() as u16;
        player::Again {
            between_shots: self.between_shots(again.rate),
            recoil: percent(again.recoil),
            spread: [again.hip, again.aimed].map(percent),
        }
    }

    /// What the rules have to know, with these things fitted.
    pub fn rules(&self, fitted: &Fitted) -> Result<player::Weapon> {
        if let Some(swing) = &self.swing {
            return Ok(swing.rules());
        }
        let changes = self.changes(fitted);
        let changed = |ms: u32, by: f32| steps((ms as f32 * by) as u32);
        let first = self.takes().first().context("nothing can be loaded")?;
        let stage = |i: usize| self.reload[i].ms;
        let ids = self.fires(fitted)?;
        ensure!(ids.len() <= ROUNDS, "it takes more than {ROUNDS} kinds");
        let mut rounds = [None; ROUNDS];
        for (place, id) in rounds.iter_mut().zip(&ids) {
            *place = Some(self.round(&Ammo::load(id)?, fitted)?);
        }
        let muzzle = self.muzzle(fitted);
        let usual = super::number("ammo", &muzzle.round)?;
        let (magazine, loading) = match &self.tube {
            Some(tube) => {
                let more = fitted.values().map(|item| item.more_shells);
                let holds = more.fold(tube.holds, u8::saturating_add);
                ensure!(
                    usize::from(holds) <= TUBE,
                    "{} holds {holds} shells, and no tube more than {TUBE}",
                    self.id
                );
                let magazine = player::Magazine {
                    kind: usual,
                    holds,
                    // One lies before the barrel already, if nothing has to be worked for that.
                    rounds: holds + u8::from(self.reload[1].ms == 0),
                    round: usual,
                    mixed: Mixed::NONE,
                    change: 100,
                    raise: 100,
                    id: None,
                };
                let loading = Loading::Shells {
                    each: changed(stage(0), changes.shell_ms),
                    // One without a pump says 0, and stays so.
                    pump: match stage(1) {
                        0 => 0,
                        ms => steps(ms),
                    },
                };
                (magazine, loading)
            }
            None => {
                let magazine = Magazine::load(first)?;
                let loading = Loading::Magazines {
                    out: steps(stage(0)),
                    back_in: changed(stage(1), changes.magazine_ms),
                    slide_forward: changed(stage(2), changes.slide_ms),
                };
                ensure!(
                    magazine.calibres.contains(&muzzle.calibre()?),
                    "{} and {first} have different calibres",
                    self.id
                );
                (magazine.rules(&muzzle.round)?, loading)
            }
        };
        let shines = fitted.values().filter_map(|item| item.shines);
        let seen = shines.fold(1.0, |most: f32, shines| most.max(shines.seen));
        let position = |i: usize| self.selector.get(i).map(|&position| position.into());
        Ok(player::Weapon {
            aim_steps: changed(self.handling.raise_ms, changes.raise_ms),
            draw: changed(self.handling.draw_ms, changes.draw_ms),
            stow: steps(self.handling.stow_ms),
            magazine,
            loading,
            selector: std::array::from_fn(position),
            between_shots: self.between_shots(1.0),
            recoil: Recoil {
                up: angle(self.recoil.up * changes.recoil),
                side: angle(self.recoil.side * changes.recoil),
                recover: steps(self.recoil.recover_ms),
            },
            spread: [
                angle(self.spread.hip * changes.hip),
                angle(self.spread.aimed * changes.aimed),
            ],
            rounds,
            check: steps(self.check_ms),
            settings: first_dot(fitted).map_or(1, |dot| dot.settings() as u8),
            ranges: first_dot(fitted).map_or(1, Dot::ranges),
            finds: (first_dot(fitted).and_then(|dot| dot.finds_range_to_m)).unwrap_or(0),
            canted: self.canted(fitted),
            magnifier: magnifier(fitted),
            // Of two that shine, the one that is seen from further off.
            seen: (seen * 100.0).round() as u16,
            grip: 0,
            barrel: 0,
            grams: 0,
            is_whole: self.needs.iter().all(|place| fitted.contains_key(place)),
            fold: fitted.values().find_map(|item| Some(item.folds?.rules())),
            again: fitted
                .values()
                .find_map(|item| Some(self.again(item.again?))),
            swing: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::raid::Flight;

    use super::*;

    /// What it comes with, and these things where they go.
    fn with(weapon: &Weapon, more: &[&str]) -> Fitted {
        let load = |id: &str| Item::load(&id.replace("core:", "items/")).unwrap();
        let own = weapon.comes_with.iter();
        let mut fitted: Fitted = own.map(|(place, id)| (place.clone(), load(id))).collect();
        for id in more.iter().map(|name| format!("core:{name}")) {
            let mut places = weapon.places.iter();
            let (place, _) = places.find(|(_, takes)| takes.contains(&id)).unwrap();
            fitted.insert(place.clone(), load(&id));
        }
        fitted
    }

    /// Whatever one of them comes with goes on the others, and none is the best at everything.
    #[test]
    fn rifles_share_their_parts_and_differ_by_them() {
        let load = |name| Weapon::load(&format!("weapons/{name}")).unwrap();
        let all = ["novacain", "giselle", "mk4", "mk16"].map(load);
        // A stock for a rifle tube goes on no carbine tube, and a burst group in no plain receiver.
        // And only one of them is as strong as a launcher under it needs.
        let own = ["trigger", "stock", "under", "under_2"];
        for weapon in &all {
            for other in &all {
                let shared = |weapon: &Weapon| {
                    let mut places = weapon.places.clone();
                    places.retain(|place, _| !own.contains(&place.as_str()));
                    places
                };
                assert_eq!(shared(weapon), shared(other));
                assert!(weapon.places.keys().eq(other.places.keys()));
                let swapped = with(weapon, &[])
                    .into_iter()
                    .zip(with(other, &[]).into_values())
                    .map(
                        |((place, kept), other)| match own.contains(&place.as_str()) {
                            true => (place, kept),
                            false => (place, other),
                        },
                    );
                let rules = weapon.rules(&swapped.collect()).unwrap();
                assert!(rules.is_whole, "{} with all of {}", weapon.id, other.id);
            }
        }
        let [novacain, giselle, mk4, mk16] = all.map(|gun| gun.rules(&with(&gun, &[])).unwrap());
        assert!(mk4.selector.contains(&Some(player::Mode::Auto)));
        assert!(mk16.selector.contains(&Some(player::Mode::Burst(3))));
        for other in [&novacain, &giselle, &mk4] {
            assert!(mk16.recoil.up < other.recoil.up && mk16.aim_steps > other.aim_steps);
        }
        for other in [&novacain, &mk4, &mk16] {
            assert!(giselle.spread[1] < other.spread[1]);
        }
        let back_in = |weapon: &player::Weapon| match weapon.loading {
            Loading::Magazines { back_in, .. } => back_in,
            Loading::Shells { .. } => unreachable!(),
        };
        assert!(back_in(&novacain) < back_in(&mk4), "its well is wide");
    }

    /// A better charging handle closes the bolt sooner.
    #[test]
    fn a_handle_makes_an_empty_reload_quicker() {
        let forward = |fitted: &[&str]| match rules("mk4", fitted).loading {
            Loading::Magazines { slide_forward, .. } => slide_forward,
            Loading::Shells { .. } => unreachable!(),
        };
        assert!(forward(&["rapture_handle"]) < forward(&[]));
    }

    fn rules(name: &str, fitted: &[&str]) -> player::Weapon {
        let weapon = Weapon::load(&format!("weapons/{name}")).unwrap();
        weapon.rules(&with(&weapon, fitted)).unwrap()
    }

    #[test]
    fn the_guns_as_the_rules_see_them() {
        use player::Mode::{Auto, Pump, Safe, Semi};
        let g9 = rules("g9", &[]);
        let pellets = g9.round(g9.magazine.round).pellets;
        assert_eq!((g9.aim_steps, g9.between_shots, pellets), (12, 9, 1));
        assert_eq!(g9.magazine.holds, 15);
        assert_eq!(g9.selector, [Some(Semi), None, None, None]);

        let smg9 = rules("smg9", &["smg9_irons"]);
        assert_eq!((smg9.magazine.holds, smg9.between_shots), (30, 4));
        assert_eq!(smg9.selector, [Some(Safe), Some(Semi), Some(Auto), None]);
        assert_eq!(smg9.mode(0), Semi, "it begins where it fires");
        for name in ["bernard", "add"] {
            assert_eq!(rules(name, &[]).mode(0), Pump);
            assert_eq!(rules(name, &[]).mode(1), Semi);
        }
        assert!(smg9.recoil.up < g9.recoil.up, "each shot kicks less");
        let climbs = |gun: &player::Weapon| f32::from(gun.recoil.up) / f32::from(gun.between_shots);
        assert!(climbs(&smg9) > climbs(&g9), "but it rises faster");
    }

    /// docs/research/2026-12-28-double-tap-triggers.md says why these.
    #[test]
    fn every_dtt_goes_on_its_own_guns_and_is_slower_than_they_are() {
        let takes = [
            ("g9", "dtt_g9"),
            ("giselle", "dtt_ar15"),
            ("hyna", "dtt_hyna"),
            ("k47", "dtt_k47"),
            ("mk16", "dtt_ar15"),
            ("mk4", "dtt_ar15"),
            ("mk7", "dtt_mk7"),
            ("novacain", "dtt_ar15"),
            ("smg9", "dtt_smg9"),
        ];
        let none = [
            "add",
            "bernard",
            "canis",
            "huntx",
            "k74",
            "k74u",
            "k9",
            "saba",
            "shaft",
            "threadcutter",
            "thunderstorm",
            "jukebox",
            "xrc",
        ]
        .map(|name| (name, ""));
        for (name, own) in none.iter().chain(&takes) {
            let weapon = Weapon::load(&format!("weapons/{name}")).unwrap();
            let all = weapon.places.iter();
            let all = all.flat_map(|(place, all)| all.iter().map(move |id| (place.as_str(), id)));
            let there: Vec<_> = all.filter(|(_, id)| id.contains("dtt")).collect();
            let own = format!("core:{own}");
            let expected = [("trigger", &own)];
            assert_eq!(there, expected[..usize::from(own != "core:")], "{name}");
        }
        for (name, own) in takes {
            let (plain, with) = (rules(name, &[]), rules(name, &[own]));
            let again = with.again.unwrap();
            let slower = f32::from(again.between_shots) / f32::from(with.between_shots);
            assert!((1.15..1.6).contains(&slower), "{name}: {slower}");
            assert!(again.recoil > 100 && again.spread.iter().all(|by| *by > 100));
            // One shot at a time, it is a trigger like the one that comes with most guns.
            assert_eq!(plain.again, None);
            assert_eq!(with.recoil, plain.recoil);
            assert_eq!(with.between_shots, plain.between_shots);
            assert!(with.selector.contains(&Some(player::Mode::Semi)));
        }
        let short = rules("hyna", &["dna_300_barrel", "dtt_hyna"]);
        assert_eq!(
            short.again,
            rules("hyna", &["dtt_hyna"]).again,
            "in any calibre"
        );
        assert_ne!(short.magazine.round, rules("hyna", &[]).magazine.round);
    }

    /// Weights and speeds are from docs/research/2026-12-28-long-rifles.md.
    #[test]
    fn a_long_rifle_does_more_and_is_slower_to_use() {
        use player::Mode::{Auto, Bolt, Safe, Semi};
        let [mk4, hyna, mk7, huntx] = ["mk4", "hyna", "mk7", "huntx"].map(|gun| rules(gun, &[]));
        for light in [mk4, hyna] {
            for long in [mk7, huntx] {
                assert!(long.aim_steps > light.aim_steps && long.draw > light.draw);
                assert!(long.recoil.up > light.recoil.up);
                assert!(long.magazine.holds < light.magazine.holds);
                let [does, did] = [long, light].map(|gun| gun.round(gun.magazine.round));
                assert!(does.damage > did.damage);
            }
        }
        assert!(huntx.aim_steps > mk7.aim_steps);
        assert_eq!(mk7.selector, [Some(Safe), Some(Semi), Some(Auto), None]);
        assert_eq!(huntx.selector, [Some(Safe), Some(Bolt), None, None]);
        assert!(huntx.has_bolt() && !mk7.has_bolt());
        let bolt = |gun: player::Weapon| match gun.loading {
            Loading::Magazines { slide_forward, .. } => slide_forward,
            Loading::Shells { .. } => panic!("it takes magazines"),
        };
        assert!(bolt(rules("huntx", &["greased_bolt"])) < bolt(huntx));
    }

    #[test]
    fn another_barrel_makes_a_long_rifle_take_the_other_calibre() {
        let number =
            |id: &str| crate::content::pack::number("ammo", &format!("core:{id}")).unwrap();
        let spicy = ["6_8_spicy", "6_8_spicy_hybrid"].map(number);
        let nato = ["", "_match", "_armour_piercing", "_subsonic", "_tracer"];
        let nato = nato.map(|kind| number(&format!("7_62{kind}")));
        for (gun, own, others, barrels) in [
            (
                "mk7",
                &spicy[..],
                &nato[..],
                ["mk7_7_62_barrel", "mk7_7_62_long_barrel"],
            ),
            (
                "huntx",
                &nato[..],
                &spicy[..],
                ["huntx_6_8_pipe", "huntx_6_8_long_pipe"],
            ),
        ] {
            let fires = |gun: &player::Weapon, all: &[u8]| {
                all.iter().filter(|kind| gun.fires(**kind)).count()
            };
            let plain = rules(gun, &[]);
            assert_eq!((fires(&plain, own), fires(&plain, others)), (own.len(), 0));
            for barrel in barrels {
                let changed = rules(gun, &[barrel]);
                assert_eq!(
                    (fires(&changed, own), fires(&changed, others)),
                    (0, others.len())
                );
                assert_ne!(changed.magazine.round, plain.magazine.round);
            }
        }
    }

    /// Sizes and weights are from docs/research/2026-12-28-jukebox-and-xrc.md.
    #[test]
    fn the_jukebox_is_quick_and_the_xrc_steady() {
        use player::Mode::{Safe, Semi};
        let [jukebox, xrc, mk7] = ["jukebox", "xrc", "mk7"].map(|gun| rules(gun, &[]));
        for gun in [jukebox, xrc] {
            assert_eq!(gun.selector, [Some(Safe), Some(Semi), None, None]);
            assert!(gun.round(gun.magazine.round).speed < 340);
        }
        let [light, usual, steel] = [jukebox, mk7, xrc].map(|gun| gun.magazine);
        assert_eq!([light.holds, usual.holds, steel.holds], [18, 20, 22]);
        assert!(light.kind == usual.kind && steel.kind == usual.kind);
        assert!(jukebox.aim_steps < xrc.aim_steps && jukebox.draw < xrc.draw);
        assert!(xrc.recoil.up < jukebox.recoil.up && xrc.spread[1] < jukebox.spread[1]);
    }

    #[test]
    fn an_xrc_fires_7_62_nato_with_another_barrel_and_a_jukebox_never() {
        let number =
            |id: &str| crate::content::pack::number("ammo", &format!("core:{id}")).unwrap();
        let [sub, copper, nato, spicy] =
            ["8_6_blk_subsonic", "8_6_blk_copper", "7_62", "6_8_spicy"].map(number);
        let fires = |gun: &str, with: &[&str]| {
            let gun = rules(gun, with);
            [sub, copper, nato, spicy].map(|kind| gun.fires(kind))
        };
        let eight_six = [true, true, false, false];
        assert_eq!(fires("jukebox", &[]), eight_six);
        assert_eq!(fires("jukebox", &["jukebox_long_barrel"]), eight_six);
        assert_eq!(fires("xrc", &[]), eight_six);
        assert_eq!(fires("xrc", &["xrc_stub"]), eight_six);
        for barrel in ["xrc_7_62_barrel", "xrc_7_62_long_barrel"] {
            assert_eq!(fires("xrc", &[barrel]), [false, false, true, false]);
        }
    }

    #[test]
    fn there_are_two_parts_for_every_place_of_a_long_rifle() {
        for gun in ["mk7", "huntx"] {
            let weapon = Weapon::load(&format!("weapons/{gun}")).unwrap();
            for (place, takes) in &weapon.places {
                // There is one torch and one laser for all guns.
                let enough = if matches!(place.as_str(), "left" | "right") {
                    1
                } else {
                    2
                };
                assert!(takes.len() >= enough, "{place} of {gun}");
            }
        }
    }

    /// Most parts are made for one gun. docs/research/2026-12-28-long-rifles.md says which others go on.
    #[test]
    fn a_long_rifle_takes_no_parts_of_other_guns_that_the_real_one_does_not() {
        let shared = |gun: &str, others: &[&str]| {
            let all = Weapon::load(&format!("weapons/{gun}")).unwrap().places;
            let others = others
                .iter()
                .map(|other| Weapon::load(&format!("weapons/{other}")).unwrap());
            let taken: Vec<_> = others
                .flat_map(|other| other.places.into_values().flatten())
                .collect();
            let own = [
                "barrel",
                "handguard",
                "stock",
                "trigger",
                "bolt",
                "charging_handle",
            ];
            let places = own.iter().filter_map(|place| all.get(*place));
            let ids = places.flatten().filter(|id| taken.contains(id));
            ids.map(|id| id.replace("core:", "")).collect::<Vec<_>>()
        };
        let guns = ["g9", "smg9", "mk4", "hyna", "canis", "saba"];
        // It clamps to an upright rail, which is what the Mk7 has at its back.
        assert_eq!(
            shared("mk7", &[&guns[..], &["huntx"]].concat()),
            ["midwife_stock"]
        );
        assert!(shared("huntx", &[&guns[..], &["mk7"]].concat()).is_empty());
        let mk7 = rules("mk7", &["dtt_mk7"]);
        assert!(mk7.again.is_some(), "a trigger of its own does the same");
    }

    /// In centimetres, with the sights set for 50 m. See docs/research/2026-12-28-long-rifles.md.
    #[test]
    fn rounds_drop_as_real_ones_do() {
        for (gun, ammo, drops) in [
            ("mk7", "6_8_spicy", [4, 68, 227]),
            ("mk7", "6_8_spicy_hybrid", [3, 52, 176]),
            ("huntx", "7_62", [4, 66, 227]),
            ("huntx", "7_62_match", [5, 75, 255]),
            ("huntx", "7_62_armour_piercing", [3, 57, 198]),
            ("huntx", "7_62_subsonic", [24, 370, 1080]),
        ] {
            let round = round(gun, ammo, &[]);
            let flight = Flight {
                speed: round.speed,
                slows: round.slows,
            };
            for (metres, drop) in [100.0, 300.0, 500.0].into_iter().zip(drops) {
                let found = -100.0 * flight.above_line(backup_sim::raid::ZERO, metres);
                let near = 1.0 + 0.05 * drop as f32;
                assert!(
                    (found - drop as f32).abs() < near,
                    "{ammo} at {metres}: {found}"
                );
            }
        }
    }

    /// Level IV stops 50, and only the armour piercing kind from the long rifle gets through.
    #[test]
    fn what_stops_a_long_rifle() {
        let through = |gun: &str, ammo: &str| round(gun, ammo, &[]).penetration;
        assert!(through("huntx", "7_62_armour_piercing") > 50);
        for ammo in ["6_8_spicy", "6_8_spicy_hybrid"] {
            assert!((30..50).contains(&through("mk7", ammo)), "{ammo}");
        }
        assert!(through("huntx", "7_62") < 30, "a level III plate does");
        let [ball, hybrid] = ["6_8_spicy", "6_8_spicy_hybrid"].map(|ammo| round("mk7", ammo, &[]));
        assert!(hybrid.speed > ball.speed && hybrid.kick > ball.kick);
        assert!(hybrid.penetration > ball.penetration);
    }

    /// Nothing that fits them takes it off, and nothing has to be on them for it.
    #[test]
    fn the_silencer_is_a_part_of_the_shaft_and_the_threadcutter() {
        let heard = |gun: &str, fitted: &[&str]| round(gun, "9x39", fitted).noise;
        let loud = heard("thunderstorm", &["sleeve_grip"]);
        let hushed = heard("thunderstorm", &["thunderstorm_can"]);
        for gun in ["shaft", "threadcutter"] {
            assert!(heard(gun, &[]) <= hushed && 2 * hushed < loud, "{gun}");
            assert!(round(gun, "9x39", &[]).muffled);
            let weapon = Weapon::load(&format!("weapons/{gun}")).unwrap();
            assert!(!weapon.places.contains_key("silencer"));
            assert_eq!(weapon.changes(&Fitted::new()).flash, 0.0);
            assert!(round(gun, "9x39", &[]).speed < SOUND);
        }
    }

    /// docs/research/2026-12-28-quiet-guns.md says which.
    #[test]
    fn the_shaft_and_the_threadcutter_share_all_their_magazines() {
        use player::Mode::{Auto, Safe, Semi};
        let magazines = |gun: &str| {
            let mut all = Weapon::load(&format!("weapons/{gun}")).unwrap().magazines;
            all.sort();
            all
        };
        assert_eq!(magazines("shaft"), magazines("threadcutter"));
        assert_eq!(magazines("shaft").len(), 3);
        let shared = |id: &String| magazines("shaft").contains(id);
        assert!(!magazines("thunderstorm").iter().any(shared));
        let [shaft, cutter] = ["shaft", "threadcutter"].map(|gun| rules(gun, &[]));
        assert_eq!((shaft.magazine.holds, cutter.magazine.holds), (20, 10));
        assert_eq!(shaft.selector, [Some(Safe), Some(Auto), Some(Semi), None]);
        assert_eq!(cutter.mode(0), Semi);
        assert!(cutter.spread[1] < shaft.spread[1] && cutter.aim_steps > shaft.aim_steps);
    }

    #[test]
    fn shotguns_differ_in_character_and_not_in_power() {
        let (bernard, add) = (rules("bernard", &[]), rules("add", &[]));
        assert_eq!((bernard.magazine.holds, add.magazine.holds), (5, 6));
        for (a, b) in bernard
            .rounds
            .iter()
            .flatten()
            .zip(add.rounds.iter().flatten())
        {
            assert_eq!((a.kind, a.pellets, a.damage), (b.kind, b.pellets, b.damage));
            assert_eq!(a.pattern, b.pattern);
            assert!(a.penetration.abs_diff(b.penetration) <= 1, "{a:?} {b:?}");
        }
        assert!(bernard.round(bernard.magazine.round).pellets > 1);
        assert!(add.aim_steps > bernard.aim_steps && add.recoil.up < bernard.recoil.up);
        let each = |gun: player::Weapon| match gun.loading {
            Loading::Shells { each, .. } => each,
            Loading::Magazines { .. } => panic!("it takes shells"),
        };
        let quicker = rules("bernard", &["shell_holder"]);
        assert!(each(quicker) < each(bernard));
    }

    #[test]
    fn a_longer_tube_holds_more_and_no_tube_more_than_there_is_room_for() {
        let holds = |gun: &str, fitted: &[&str]| rules(gun, fitted).magazine.holds;
        assert_eq!(holds("bernard", &["bernard_long_tube"]), 7);
        assert_eq!(holds("bernard", &["tony_tube"]), 8);
        assert_eq!(holds("add", &["carbon_copy_tube"]), 7);
        assert_eq!(holds("add", &["add_long_tube"]), 8);
        for gun in ["bernard", "add"] {
            let weapon = Weapon::load(&format!("weapons/{gun}")).unwrap();
            for tube in &weapon.places["tube"] {
                let rules = rules(gun, &[&tube.replace("core:", "")]);
                assert_eq!(rules.magazine.rounds, rules.magazine.holds);
                let own = self::rules(gun, &[]);
                assert!(rules.magazine.holds > own.magazine.holds, "{tube}");
                assert!(rules.aim_steps >= own.aim_steps, "{tube} is no lighter");
            }
        }
        // More than the rules know is an error, and not fewer shells.
        let weapon = Weapon::load("weapons/bernard").unwrap();
        let mut fitted = with(&weapon, &["tony_tube"]);
        fitted.get_mut("tube").unwrap().more_shells = 4;
        let error = weapon.rules(&fitted).unwrap_err().to_string();
        assert!(error.contains("holds 9"), "{error}");
    }

    #[test]
    fn chokes_shape_the_shot_and_a_can_hushes_some_of_it() {
        let round = |fitted: &[&str]| round("bernard", "00_buck", fitted);
        let plain = round(&["bernard_choke_barrel"]);
        let tight = round(&["bernard_choke_barrel", "choke_artist"]);
        let wide = round(&["bernard_choke_barrel", "loose_cannon"]);
        assert_eq!(plain.pattern[0], plain.pattern[1]);
        assert!(tight.pattern[0] < plain.pattern[0] && plain.pattern[0] < wide.pattern[0]);
        // As many as before, and each does as much.
        for other in [tight, wide] {
            assert_eq!((other.pellets, other.damage), (plain.pellets, plain.damage));
        }
        let hushed = round(&["bernard_choke_barrel", "silentco_salvage"]);
        assert!(hushed.noise < plain.noise * 2 / 3, "{}", hushed.noise);
        let quiet = self::round("smg9", "9mm", &["hush_can"]);
        assert!(hushed.noise > quiet.noise, "it is still a shotgun");
        // Far wider than high, and slugs stay as they are.
        let own = self::round("add", "00_buck", &[]);
        let flat = self::round("add", "00_buck", &["add_duck_bill"]);
        assert!(flat.pattern[0] > 2 * own.pattern[0] && flat.pattern[1] < own.pattern[1]);
        let slug = self::round("add", "slug", &["add_duck_bill"]);
        assert_eq!(slug.pattern, self::round("add", "slug", &[]).pattern);
    }

    /// Of each kind of round, with these things on the gun.
    fn round(gun: &str, ammo: &str, fitted: &[&str]) -> player::Round {
        let weapon = rules(gun, fitted);
        weapon.round(crate::content::pack::number("ammo", &format!("core:{ammo}")).unwrap())
    }

    #[test]
    fn a_long_barrel_is_faster_and_what_is_slower_than_sound_is_quiet() {
        let ball = round("smg9", "9mm", &[]);
        let long = round("smg9", "9mm", &["long_pipe"]);
        let stub = round("smg9", "9mm", &["stub_pipe"]);
        assert!(long.speed > ball.speed && ball.speed > stub.speed);
        assert!(long.penetration > ball.penetration);
        assert_eq!(round("g9", "9mm", &[]).speed, 360, "the gun's own");

        let subsonic = round("g9", "9mm_subsonic", &[]);
        assert!(subsonic.speed < SOUND && subsonic.noise < ball.noise / 2);
        let hushed = round("smg9", "9mm", &["hush_can"]);
        let both = round("smg9", "9mm_subsonic", &["hush_can"]);
        assert!(both.noise < hushed.noise && hushed.noise < ball.noise);
        assert!(round("smg9", "9mm_subsonic", &["long_pipe"]).speed < SOUND);
    }

    /// Armour decides which round one wants.
    #[test]
    fn what_pierces_more_does_less_to_bare_skin() {
        use crate::content::pack::Protection;
        use backup_sim::health::{Health, Limb, Side};
        let [ball, hollow, piercing] =
            ["9mm", "9mm_hollow_point", "9mm_armour_piercing"].map(|ammo| round("g9", ammo, &[]));
        let worn = |item: &str| {
            let item = Item::load(&format!("items/{item}")).unwrap();
            let (armour, mut on) = (item.armour.unwrap(), Protection::default());
            on.add(armour, Some("front"), armour.holds());
            Health::new(Health::PERSON, on.armour).with_plates(on.plates)
        };
        // How many hits on the body it takes.
        let hits = |mut health: Health, round: player::Round| {
            let mut hit = || health.hurt(Limb::Torso, Side::Front, round.damage, round.penetration);
            (1..20).find(|_| hit().killed).unwrap()
        };
        let bare = Health::default();
        assert!(hits(bare, hollow) < hits(bare, ball));
        assert!(piercing.damage < ball.damage && hits(bare, ball) <= hits(bare, piercing));
        let insert = worn("level_iiia_insert");
        assert!(hits(insert, piercing) < hits(insert, ball));
        assert!(hits(insert, piercing) < hits(insert, hollow));
        // Hard plates stop everything that a pistol fires, and rifles want the right round.
        let plate = worn("level_iii_plate");
        assert!(hits(plate, piercing) > 6);
        let [ball, green, piercing] =
            ["5_56", "5_56_green_tip", "5_56_armour_piercing"].map(|ammo| round("mk4", ammo, &[]));
        assert!(hits(plate, green) < hits(plate, ball));
        let hard = worn("level_iii_plus_plate");
        assert!(hits(hard, piercing) < hits(hard, green));
    }

    #[test]
    fn the_saba_hits_like_the_other_shotguns_and_costs_more_to_keep_going() {
        let (bernard, saba) = (rules("bernard", &[]), rules("saba", &[]));
        // Every shell, and not only the usual one.
        let hits = |gun: &player::Weapon| {
            let rounds = gun.rounds.iter().flatten();
            let mut all: Vec<_> = rounds
                .map(|r| (r.kind, r.pellets, r.damage, r.pattern, r.penetration))
                .collect();
            all.sort_unstable();
            all
        };
        assert_eq!(hits(&saba), hits(&bernard));
        assert_eq!(saba.mode(0), player::Mode::Semi);
        assert_eq!(saba.magazine.holds, 8);
        assert!(saba.between_shots < bernard.between_shots);
        assert!(saba.recoil.up > bernard.recoil.up);
        let reload = |gun: &player::Weapon| match gun.loading {
            Loading::Magazines {
                out,
                back_in,
                slide_forward,
            } => out + back_in + slide_forward,
            Loading::Shells { .. } => panic!("it takes magazines"),
        };
        assert!(reload(&saba) > reload(&rules("smg9", &["smg9_irons"])));
    }

    #[test]
    fn mistakes_are_named() {
        let path = paths::core_pack().unwrap();
        let good = std::fs::read_to_string(path.join("weapons/g9/weapon.json")).unwrap();
        let error = |from: &str, to: &str| {
            assert!(good.contains(from), "{from}");
            let read = serde_json::from_str::<Weapon>(&good.replace(from, to));
            match read {
                Ok(weapon) => weapon.check("weapons/g9").unwrap_err().to_string(),
                Err(error) => error.to_string(),
            }
        };
        for (from, to, named) in [
            ("\"up\": 1.4", "\"up\": -1.4", "recoil.up"),
            ("\"up\": 1.4", "\"upp\": 1.4", "upp"),
            ("400", "0", "rounds_per_minute"),
            ("\"ms\": 700", "\"ms\": 0", "reload.ms"),
            ("magazine_in", "magazine_inn", "magazine_inn"),
            ("[\"semi\"]", "[]", "selector"),
            ("[\"semi\"]", "[\"safe\"]", "no position that fires"),
            ("[\"semi\"]", "[\"semi\", \"semi\"]", "twice"),
            ("[\"semi\"]", "[\"pump\"]", "tube"),
            ("[\"semi\"]", "[\"bolt\", \"semi\"]", "beside a bolt"),
            ("[\"semi\"]", "[\"safe\", \"bolt\"]", "and bolt"),
            ("[\"semi\"]", "[\"5-round\"]", "5-round"),
            (
                "[\"core:g9_magazine\", \"core:g9_17_round_magazine\", \"core:g9_33_round_magazine\", \"core:g9_drum_magazine\"]",
                "[]",
                "loaded",
            ),
            ("\"id\": \"g9\"", "\"id\": \"gun\"", "id"),
        ] {
            let error = error(from, to);
            assert!(error.contains(named), "{to}: {error}");
        }
    }
}
