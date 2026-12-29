use anyhow::{Context, Result, ensure};
use backup_sim::utils::rng::Rng;
use serde::Deserialize;
use serde_json::Value;

use super::{Carried, file};
use crate::config::paths;

/// As many letters as there is room for beside what a search says.
const SAYS: usize = 22;

/// The numbers from which containers and bodies get their seeds are never the same.
const FIRST: u64 = 1 << 8;

/// `containers/<id>.json`: what can be in something that stands around in a level.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Container {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    /// Written over what is in it.
    pub says: String,
    /// The chance that there is anything in it, in percent.
    full: u8,
    /// What there can be then, each with a chance of its own.
    pub things: Vec<Carried>,
}

impl Container {
    /// From `containers/<id>.json` in the core pack.
    pub fn load(id: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(format!("containers/{id}.json"));
        let one: Self = file::json(&path)?;
        one.check(id)
            .with_context(|| format!("{} is broken", path.display()))?;
        Ok(one)
    }

    /// As it is on the map with this name, or anywhere else: without what is only on others.
    pub fn on(mut self, map: Option<&str>) -> Self {
        let is_here = |on: &str| super::name(on).is_ok_and(|on| Some(on) == map);
        (self.things).retain(|thing| thing.on.as_deref().is_none_or(is_here));
        self
    }

    fn check(&self, id: &str) -> Result<()> {
        ensure!(self.id == id, "id is not the file's name");
        ensure!(
            (1..=SAYS).contains(&self.says.len()),
            "says: it has to have from 1 to {SAYS} letters"
        );
        ensure!(self.full <= 100, "full: {} percent", self.full);
        for thing in &self.things {
            thing.check()?;
            let on = thing.on.as_deref().map(super::name).transpose();
            on.with_context(|| format!("on: {}", thing.item))?;
        }
        Ok(())
    }

    /// The seed for the one of this number in a level, in a raid with this chance.
    pub fn chance(number: usize, chance: u64) -> u64 {
        chance ^ (FIRST + number as u64) << 32
    }

    /// What is in one of them. The same seed always gives the same.
    pub fn loot(&self, seed: u64) -> impl Iterator<Item = &Carried> {
        let mut rng = Rng::new(seed);
        let is_full = rng.below(100) < u32::from(self.full);
        let things = self.things.iter().filter(move |_| is_full);
        things.filter(move |thing| thing.is_there(&mut rng))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::placeholders;

    const ALL: [&str; 3] = ["car", "van", "lorry"];

    #[test]
    fn they_load_and_all_in_them_exists() {
        for id in ALL {
            for thing in Container::load(id).unwrap().things {
                placeholders::kind(&thing.item).unwrap();
                assert!(thing.part.is_none(), "{id}: {} has no model", thing.item);
            }
        }
    }

    #[test]
    fn mistakes_are_named() {
        let good = r#"{"id": "one", "says": "In it", "full": 40,
            "things": [{"item": "core:scrap", "loot": 30}]}"#;
        let read =
            |text: &str| -> Result<()> { serde_json::from_str::<Container>(text)?.check("one") };
        read(good).unwrap();
        for (from, to, named) in [
            ("\"one\"", "\"two\"", "id"),
            ("\"In it\"", "\"\"", "says"),
            ("40", "140", "full"),
            ("30", "130", "scrap"),
            ("\"loot\"", "\"luck\"", "luck"),
        ] {
            let error = format!("{:#}", read(&good.replace(from, to)).unwrap_err());
            assert!(error.contains(named), "{to}: {error}");
        }
    }

    #[test]
    fn what_is_in_them_goes_by_its_chance_and_the_seed() {
        const MANY: u64 = 4000;
        let percent = |found: usize| found as f32 * 100.0 / MANY as f32;
        for id in ALL {
            let one = Container::load(id).unwrap();
            let names = |seed: u64| {
                let loot = one.loot(seed).map(|thing| &thing.item);
                loot.collect::<Vec<_>>()
            };
            assert!((0..50).all(|seed| names(seed) == names(seed)));
            let none = (0..MANY).filter(|seed| one.loot(*seed).next().is_none());
            let empty = percent(none.count());
            let nothing: f32 = (one.things.iter())
                .map(|thing| 1.0 - f32::from(thing.loot) / 100.0)
                .product();
            let full = f32::from(one.full) / 100.0;
            let expected = 100.0 * (1.0 - full * (1.0 - nothing));
            assert!((empty - expected).abs() < 3.0, "{id}: {empty} {expected}");
            for thing in &one.things {
                let has = |seed: &u64| one.loot(*seed).any(|other| std::ptr::eq(other, thing));
                let found = percent((0..MANY).filter(has).count());
                let expected = f32::from(thing.loot) * full;
                assert!(
                    (found - expected).abs() < 3.0,
                    "{id}, {}: {found} and not {expected}",
                    thing.item
                );
            }
        }
    }
}
