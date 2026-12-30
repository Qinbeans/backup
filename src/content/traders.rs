//! The voices on the line, from `traders/<id>.json` in the core pack. Nobody has quite seen
//! them.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use backup_sim::stash::{Catalogue, asked};
use serde::Deserialize;
use serde_json::Value;

use super::pack::file;
use super::placeholders;
use crate::config::paths;

/// What money is called on screen.
pub const MONEY: &str = "CR";

/// The longest that a call sign, what is dealt in, and a line of what is said can be, so that
/// they fit on the glass.
const CALL_SIGN: usize = 12;
const DEALS_IN: usize = 15;
const SAYS: usize = 30;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    id: String,
    call_sign: String,
    deals_in: String,
    says: [String; 2],
    /// Where on the list. Those without come last.
    #[serde(default = "last")]
    place: u8,
    /// The full ids of what is for sale.
    sells: Vec<String>,
    buys: Buys,
    /// Percent of what a thing is worth, that is asked for it and that is paid for it.
    asks: u16,
    pays: u16,
}

fn last() -> u8 {
    u8::MAX
}

/// What the cheapest gun costs that anybody sells, with what it comes with.
pub fn cheapest_gun(catalogue: &Catalogue) -> Result<Option<u32>> {
    let mut least = None;
    for trader in all() {
        for kind in trader
            .sells
            .iter()
            .filter(|kind| placeholders::is_gun(kind))
        {
            let with = placeholders::comes_with(kind)?;
            let price = asked(catalogue.value_new(kind, with.into_values()), trader.asks);
            least = Some(least.map_or(price, |least: u32| least.min(price)));
        }
    }
    Ok(least)
}

/// The tags of what is taken, or `"*"` for everything.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Buys {
    All(String),
    Tagged(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct Trader {
    pub id: &'static str,
    pub call_sign: &'static str,
    pub deals_in: &'static str,
    pub says: [&'static str; 2],
    /// Kinds, as they are in the stash.
    pub sells: Vec<&'static str>,
    /// The kinds that are bought from the player.
    pub takes: BTreeSet<&'static str>,
    pub asks: u16,
    pub pays: u16,
}

/// All of them, in the order of the list. They are read once.
pub fn open() -> Result<&'static [Trader]> {
    static ALL: OnceLock<Vec<Trader>> = OnceLock::new();
    if let Some(all) = ALL.get() {
        return Ok(all);
    }
    let all = read(&paths::core_pack()?.join("traders"))?;
    Ok(ALL.get_or_init(|| all))
}

/// The same for where nothing can be done about a broken file. The menu has opened them
/// before, and that is where it is told.
pub fn all() -> &'static [Trader] {
    open().unwrap_or_default()
}

fn read(folder: &Path) -> Result<Vec<Trader>> {
    let shown = folder.display();
    let entries = fs::read_dir(folder).with_context(|| format!("could not read {shown}"))?;
    let tagged = placeholders::tagged()?;
    let mut all = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        let file: File = file::json(&path)?;
        let named = path.file_stem().and_then(|stem| stem.to_str());
        let trader = check(&file, named, &tagged);
        let trader = trader.with_context(|| format!("{} is broken", path.display()))?;
        all.push((file.place, trader));
    }
    all.sort_by_key(|(place, trader)| (*place, trader.id));
    Ok(all.into_iter().map(|(_, trader)| trader).collect())
}

/// `tagged` is every kind there is, with its tags.
fn check(
    file: &File,
    named: Option<&str>,
    tagged: &[(&'static str, Vec<String>)],
) -> Result<Trader> {
    ensure!(named == Some(&file.id), "id is not the file's name");
    for (field, words, most) in [
        ("call_sign", &file.call_sign, CALL_SIGN),
        ("deals_in", &file.deals_in, DEALS_IN),
        ("says", &file.says[0], SAYS),
        ("says", &file.says[1], SAYS),
    ] {
        ensure!(
            words.len() <= most,
            "{field}: {words:?} is longer than {most} letters"
        );
    }
    ensure!(!file.call_sign.is_empty(), "call_sign is empty");
    // So that nothing is ever gained by buying and selling back.
    ensure!(
        (100..=1000).contains(&file.asks),
        "asks has to be from 100 to 1000"
    );
    ensure!(file.pays < 100, "pays has to be below 100");
    let mut sells = Vec::new();
    for id in &file.sells {
        let kind = placeholders::kind(id).context("sells")?;
        ensure!(!sells.contains(&kind), "sells: {id} is there twice");
        sells.push(kind);
    }
    let takes: BTreeSet<&str> = match &file.buys {
        Buys::All(all) => {
            ensure!(all == "*", "buys has to be a list of tags, or \"*\"");
            tagged.iter().map(|&(kind, _)| kind).collect()
        }
        Buys::Tagged(tags) => {
            let has = |tag| tagged.iter().any(|(_, tags)| tags.contains(tag));
            if let Some(unknown) = tags.iter().find(|tag| !has(tag)) {
                anyhow::bail!("buys: nothing is tagged {unknown:?}");
            }
            let wanted = tagged
                .iter()
                .filter(|(_, own)| own.iter().any(|tag| tags.contains(tag)));
            wanted.map(|&(kind, _)| kind).collect()
        }
    };
    // Kept for as long as the game runs.
    let keep = |words: &String| &*words.clone().leak();
    Ok(Trader {
        id: keep(&file.id),
        call_sign: keep(&file.call_sign),
        deals_in: keep(&file.deals_in),
        says: [keep(&file.says[0]), keep(&file.says[1])],
        sells,
        takes,
        asks: file.asks,
        pays: file.pays,
    })
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{asked, paid};

    use super::*;

    fn named(id: &str) -> &'static Trader {
        all().iter().find(|trader| trader.id == id).unwrap()
    }

    #[test]
    fn every_trader_in_the_pack_loads_with_all_that_is_sold() {
        let ids: Vec<_> = open().unwrap().iter().map(|trader| trader.id).collect();
        assert_eq!(ids, ["night_nurse", "foreman", "magpie", "actuary"]);
        let catalogue = placeholders::catalogue().unwrap();
        for trader in all() {
            for &kind in &trader.sells {
                assert!(catalogue.value(&catalogue.new_item(kind)) > 0, "{kind}");
            }
        }
        // Ammunition is what a beginner needs first.
        let foreman = named("foreman");
        for (kind, _) in placeholders::loading() {
            let variant = kind.contains("magazine_");
            // This one can only be found.
            let is_found = kind == "placeholder:9x39_hardened";
            // These two are sold with what their guns fire.
            let is_filled = [
                "jukebox_magazine_8_6_blk_subsonic",
                "jukebox_magazine_8_6_blk_copper",
                "xrc_magazine_8_6_blk_subsonic",
                "xrc_magazine_8_6_blk_copper",
                "xrc_magazine_7_62",
            ]
            .contains(&kind.trim_start_matches("placeholder:"));
            let is_sold = is_filled || !variant && !is_found;
            assert_eq!(foreman.sells.contains(&kind), is_sold, "{kind}");
            assert!(foreman.takes.contains(kind), "{kind}");
        }
        assert!(named("actuary").sells.is_empty() && named("actuary").takes.is_empty());
        let everything = placeholders::tagged().unwrap();
        assert_eq!(named("magpie").takes.len(), everything.len());
        assert_eq!(
            named("night_nurse").takes.iter().collect::<Vec<_>>(),
            [&"placeholder:bandage", &"placeholder:medkit"]
        );
    }

    /// Whoever sells it and whoever takes it, and however it is split up.
    #[test]
    fn nothing_is_gained_by_buying_and_selling_back() {
        let catalogue = placeholders::catalogue().unwrap();
        let kinds = placeholders::tagged().unwrap();
        for (kind, _) in &kinds {
            let value = catalogue.value(&catalogue.new_item(kind));
            assert!(value > 0, "{kind}");
            for seller in all() {
                for buyer in all() {
                    let (cost, gets) = (asked(value, seller.asks), paid(value, buyer.pays));
                    assert!(gets < cost, "{kind}: {} to {}", seller.id, buyer.id);
                }
            }
        }
    }

    #[test]
    fn mistakes_are_named() {
        let folder = std::env::temp_dir().join(format!("backup-traders-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let good = r#"{"id": "one", "call_sign": "ONE", "deals_in": "things",
            "says": ["A.", "B."], "sells": ["core:g9"], "buys": ["gun"],
            "asks": 100, "pays": 40}"#;
        let path = folder.join("one.json");
        fs::write(&path, good).unwrap();
        // A pack can have any number of them.
        assert_eq!(read(&folder).unwrap().len(), 1);
        for (from, to, named) in [
            ("\"one\"", "\"two\"", "id"),
            ("core:g9", "core:g10", "core:g10"),
            ("[\"gun\"]", "[\"gnu\"]", "gnu"),
            ("[\"gun\"]", "\"all\"", "buys"),
            ("\"pays\": 40", "\"pays\": 100", "pays"),
            ("\"asks\": 100", "\"asks\": 90", "asks"),
            ("\"asks\"", "\"ask\"", "ask"),
            ("ONE", "A VERY LONG NAME", "call_sign"),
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
