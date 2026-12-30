//! What can be made at the workbench, from `recipes/<id>.json` in the core pack.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result, bail, ensure};
use backup_sim::character::Stats;
use backup_sim::stash::{Catalogue, Gives, Recipe};
use serde::Deserialize;
use serde_json::Value;

use super::pack::{self, file};
use super::placeholders::{self, MOST_ROWS, STASH_SIZE};
use crate::config::paths;

/// The longest that a name and what is said about it can be, and the most kinds of material, so
/// that they fit on the workbench.
const NAME: usize = 15;
const SAYS: usize = 80;
const KINDS: usize = 5;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    id: String,
    name: String,
    says: String,
    /// Where on the list. Those without come last.
    #[serde(default = "last")]
    place: u8,
    /// The full id of the recipe that has to be made before.
    after: Option<String>,
    level: u8,
    needs: Vec<Need>,
    gives: Given,
}

fn last() -> u8 {
    u8::MAX
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Need {
    /// Its full id.
    item: String,
    count: u16,
}

/// One of these. Another kind of thing to make is another name here, and in the rules'
/// [`Gives`].
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Given {
    /// So many rows of tiles in the stash, in all.
    StashRows(u8),
    /// The range in the Workshop.
    Range,
    /// The gunbench there.
    Gunbench,
    /// The radio, with which one deals with other players.
    Radio,
}

/// A recipe as the rules know it, and what is said about it.
#[derive(Clone, Debug)]
pub struct Entry {
    pub recipe: Recipe,
    pub name: &'static str,
    pub says: &'static str,
}

/// All of them, in the order of the list. They are read once.
pub fn open() -> Result<&'static [Entry]> {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    if let Some(all) = ALL.get() {
        return Ok(all);
    }
    let all = read(&paths::core_pack()?.join("recipes"))?;
    Ok(ALL.get_or_init(|| all))
}

/// The same for where nothing can be done about a broken file. The menu has opened them
/// before, and that is where it is told.
pub fn all() -> &'static [Entry] {
    open().unwrap_or_default()
}

/// The one with this full id.
pub fn named(id: &str) -> Option<&'static Entry> {
    all().iter().find(|entry| entry.recipe.id == id)
}

/// Whether somebody can have made just these: there are such recipes, and what comes before each
/// is there too.
pub fn can_be(made: &BTreeSet<String>) -> Result<bool> {
    let all = open()?;
    Ok(made.iter().all(|id| {
        let entry = all.iter().find(|entry| entry.recipe.id == *id);
        entry.is_some_and(|entry| {
            entry
                .recipe
                .after
                .iter()
                .all(|before| made.contains(before))
        })
    }))
}

/// How many rows of tiles somebody has at home who has made these.
pub fn rows(made: &BTreeSet<String>) -> u8 {
    let made = made.iter().filter_map(|id| named(id));
    let rows = made.filter_map(|entry| match entry.recipe.gives {
        Gives::Rows(rows) => Some(rows),
        Gives::Range | Gives::Gunbench | Gives::Radio => None,
    });
    rows.fold(STASH_SIZE.high, u8::max)
}

fn has(made: &BTreeSet<String>, gives: Gives) -> bool {
    let mut made = made.iter().filter_map(|id| named(id));
    made.any(|entry| entry.recipe.gives == gives)
}

/// Whether somebody who has made these can go to the range.
pub fn has_range(made: &BTreeSet<String>) -> bool {
    has(made, Gives::Range)
}

/// Whether they can work at the gunbench.
pub fn has_gunbench(made: &BTreeSet<String>) -> bool {
    has(made, Gives::Gunbench)
}

/// Whether they have a radio, and so can deal with other players.
pub fn has_radio(made: &BTreeSet<String>) -> bool {
    has(made, Gives::Radio)
}

fn read(folder: &Path) -> Result<Vec<Entry>> {
    let shown = folder.display();
    let entries = fs::read_dir(folder).with_context(|| format!("could not read {shown}"))?;
    let catalogue = placeholders::catalogue()?;
    let mut all = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        let file: File = file::json(&path)?;
        let named = path.file_stem().and_then(|stem| stem.to_str());
        let entry = check(&file, named, &catalogue);
        let entry = entry.with_context(|| format!("{} is broken", path.display()))?;
        all.push((file.place, path, entry));
    }
    for (_, path, entry) in &all {
        let others = all.iter().map(|(_, _, other)| &other.recipe);
        let follows = follows(&entry.recipe, others);
        follows.with_context(|| format!("{} is broken", path.display()))?;
    }
    all.sort_by(|(a, _, one), (b, _, other)| (a, &one.recipe.id).cmp(&(b, &other.recipe.id)));
    Ok(all.into_iter().map(|(.., entry)| entry).collect())
}

/// What can be told from the file alone.
fn check(file: &File, named: Option<&str>, catalogue: &Catalogue) -> Result<Entry> {
    ensure!(named == Some(&file.id), "id is not the file's name");
    for (field, words, most) in [("name", &file.name, NAME), ("says", &file.says, SAYS)] {
        let letters = words.chars().count();
        ensure!(letters > 0, "{field} is empty");
        ensure!(letters <= most, "{field}: {words:?} is longer than {most}");
    }
    let levels = Stats::FIRST..=Stats::MOST;
    ensure!(
        levels.contains(&file.level),
        "level is {}, and has to be from {} to {}",
        file.level,
        Stats::FIRST,
        Stats::MOST
    );
    ensure!(
        (1..=KINDS).contains(&file.needs.len()),
        "needs: there have to be from 1 to {KINDS} kinds"
    );
    let mut needs: Vec<(String, u16)> = Vec::new();
    for Need { item, count } in &file.needs {
        let kind = placeholders::kind(item).context("needs")?;
        let known = catalogue.kind(&catalogue.new_item(kind));
        ensure!(
            known.is_some_and(|kind| kind.is_material()),
            "needs: {item} cannot be used up"
        );
        ensure!(
            needs.iter().all(|(other, _)| other != kind),
            "needs: {item} is there twice"
        );
        ensure!(
            (1..=99).contains(count),
            "needs: count of {item} is {count}, and has to be from 1 to 99"
        );
        needs.push((kind.into(), *count));
    }
    if let Some(after) = &file.after {
        pack::name(after).context("after")?;
    }
    let gives = match file.gives {
        Given::StashRows(rows) => {
            let least = STASH_SIZE.high + 1;
            ensure!(
                (least..=MOST_ROWS).contains(&rows),
                "gives: stash_rows is {rows}, and has to be from {least} to {MOST_ROWS}"
            );
            Gives::Rows(rows)
        }
        Given::Range => Gives::Range,
        Given::Gunbench => Gives::Gunbench,
        Given::Radio => Gives::Radio,
    };
    // Kept for as long as the game runs.
    let keep = |words: &String| &*words.clone().leak();
    Ok(Entry {
        recipe: Recipe {
            id: format!("core:{}", file.id),
            needs,
            level: file.level,
            after: file.after.clone(),
            gives,
        },
        name: keep(&file.name),
        says: keep(&file.says),
    })
}

/// What it comes after has to be there, and to give fewer rows. So none can wait for itself.
fn follows<'a>(recipe: &Recipe, mut others: impl Iterator<Item = &'a Recipe>) -> Result<()> {
    let Some(after) = &recipe.after else {
        return Ok(());
    };
    let before = others.find(|other| other.id == *after);
    let before = before.with_context(|| format!("after: there is no recipe {after}"))?;
    let less = match before.gives {
        Gives::Rows(rows) => rows,
        Gives::Range | Gives::Gunbench | Gives::Radio => {
            bail!("after: {after} gives no rows, so nothing can come after it")
        }
    };
    let Gives::Rows(rows) = recipe.gives else {
        return Ok(());
    };
    ensure!(
        less < rows,
        "gives: stash_rows is {rows}, and {after} gives {less} already"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Size, Stash};

    use super::*;

    #[test]
    fn each_in_the_pack_is_dearer_than_the_one_before() {
        let all = open().unwrap();
        let names: Vec<_> = all.iter().map(|entry| entry.name).collect();
        let shelves = ["Extra shelf", "Second locker", "Wall racks", "Locked cage"];
        assert_eq!(names[..4], shelves);
        assert_eq!(names[4..], ["Range", "Gunbench", "Radio"]);
        let catalogue = placeholders::catalogue().unwrap();
        let worth = |entry: &Entry| -> u32 {
            let needs = entry.recipe.needs.iter();
            let each =
                needs.map(|(kind, n)| u32::from(*n) * catalogue.value(&catalogue.new_item(kind)));
            each.sum()
        };
        assert_eq!(all[0].recipe.after, None);
        assert!(all[0].recipe.level > Stats::FIRST, "nobody begins with it");
        // The range stands apart: it waits for none of them, and is no dearer than the first.
        let range = &all[4];
        assert_eq!(range.recipe.after, None);
        assert!(worth(range) <= worth(&all[0]));
        // The gunbench does too, between the first shelf and the second.
        let bench = &all[5];
        assert_eq!(bench.recipe.after, None);
        assert!(bench.recipe.level > range.recipe.level);
        assert!((worth(&all[0])..worth(&all[1])).contains(&worth(bench)));
        // The radio is a little dearer than that, and keeps the market closed at first.
        let radio = &all[6];
        assert_eq!(radio.recipe.after, None);
        assert_eq!(radio.recipe.level, 6);
        assert!((worth(bench)..worth(bench) * 2).contains(&worth(radio)));
        for pair in all[..4].windows(2) {
            let [before, next] = pair else { unreachable!() };
            assert_eq!(next.recipe.after.as_ref(), Some(&before.recipe.id));
            assert!(next.recipe.level > before.recipe.level, "{}", next.name);
            assert!(worth(next) > worth(before) * 3 / 2, "{}", next.name);
        }
    }

    /// Or nobody could ever have it all.
    #[test]
    fn what_each_needs_takes_less_than_half_of_the_room_there_is() {
        let catalogue = placeholders::catalogue().unwrap();
        let mut made = BTreeSet::new();
        for entry in open().unwrap() {
            let rows = rows(&made);
            let mut stash = Stash::new(Size::new(STASH_SIZE.wide, rows / 2));
            for (kind, count) in &entry.recipe.needs {
                for _ in 0..*count {
                    let item = catalogue.new_item(kind);
                    let added = stash.add_anywhere(&item, Grid::Stash, &catalogue);
                    added.unwrap_or_else(|why| panic!("{}: {why:?}", entry.name));
                }
            }
            made.insert(entry.recipe.id.clone());
        }
        assert_eq!(rows(&made), 31);
        assert_eq!(rows(&BTreeSet::from(["core:gone".into()])), 13);
    }

    #[test]
    fn what_a_recipe_opens_is_closed_until_it_is_made() {
        for (id, is_open) in [
            ("core:range", has_range as fn(&BTreeSet<String>) -> bool),
            ("core:gunbench", has_gunbench),
            ("core:radio", has_radio),
        ] {
            let others = open().unwrap().iter().map(|entry| entry.recipe.id.clone());
            let mut made: BTreeSet<String> = others.filter(|other| other != id).collect();
            assert!(!is_open(&made), "{id}");
            made.insert(id.into());
            assert!(is_open(&made), "{id}");
            let alone = BTreeSet::from([id.to_owned()]);
            assert!(can_be(&alone).unwrap() && is_open(&alone));
            assert_eq!(rows(&alone), 13);
        }
    }

    #[test]
    fn mistakes_are_named() {
        let folder = std::env::temp_dir().join(format!("backup-recipes-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let shelf = r#"{"id": "shelf", "name": "Shelf", "says": "A board.", "level": 3,
            "needs": [{"item": "core:scrap", "count": 1}], "gives": {"stash_rows": 15}}"#;
        fs::write(folder.join("shelf.json"), shelf).unwrap();
        let good = r#"{"id": "one", "name": "One", "says": "Two.", "level": 4,
            "after": "core:shelf", "needs": [{"item": "core:wrench", "count": 2}],
            "gives": {"stash_rows": 17}}"#;
        let path = folder.join("one.json");
        fs::write(&path, good).unwrap();
        let ids = |all: &[Entry]| -> Vec<String> {
            all.iter().map(|entry| entry.recipe.id.clone()).collect()
        };
        assert_eq!(ids(&read(&folder).unwrap()), ["core:one", "core:shelf"]);
        for (from, to, named) in [
            ("\"one\"", "\"two\"", "id"),
            ("\"One\"", "\"\"", "name"),
            ("Two.", &"long ".repeat(20), "says"),
            ("\"level\": 4", "\"level\": 11", "level"),
            ("\"level\"", "\"levle\"", "levle"),
            ("core:wrench", "core:wench", "core:wench"),
            ("core:wrench", "core:g9", "core:g9 cannot be used up"),
            ("\"count\": 2", "\"count\": 0", "count"),
            ("\"count\": 2", "\"amount\": 2", "amount"),
            ("core:shelf", "core:shelves", "after"),
            ("core:shelf", "shelf", "after"),
            ("core:shelf", "core:one", "gives"),
            ("17", "15", "gives"),
            ("17", "13", "stash_rows"),
            ("17", "200", "stash_rows"),
            ("stash_rows", "stash_size", "stash_size"),
        ] {
            fs::write(&path, good.replace(from, to)).unwrap();
            let error = format!("{:#}", read(&folder).unwrap_err());
            assert!(
                error.contains(named) && error.contains("one.json"),
                "{to}: {error}"
            );
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
