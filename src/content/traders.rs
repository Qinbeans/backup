//! The voices on the line, from `traders/<id>.json` in the core pack. Nobody has quite seen
//! them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use backup_sim::character::{Stat, Stats};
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
    /// The charisma that it takes to deal with them at all.
    #[serde(default = "first")]
    charisma: u8,
    /// The full ids of what is for sale, by the charisma that each takes.
    sells: BTreeMap<u8, Vec<String>>,
    buys: Buys,
    /// Percent of what a thing is worth, that is asked for it and that is paid for it.
    asks: u16,
    pays: u16,
}

fn last() -> u8 {
    u8::MAX
}

fn first() -> u8 {
    Stat::Charisma.first()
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
    /// The charisma that it takes to deal with them at all.
    pub charisma: u8,
    /// Kinds, as they are in the stash. What takes the least charisma comes first.
    pub sells: Vec<&'static str>,
    /// The charisma that each of those takes.
    levels: BTreeMap<&'static str, u8>,
    /// The kinds that are bought from the player.
    pub takes: BTreeSet<&'static str>,
    pub asks: u16,
    pub pays: u16,
}

impl Trader {
    /// The charisma that it takes to buy one of these from them.
    pub fn charisma_for(&self, kind: &str) -> u8 {
        self.levels.get(kind).copied().unwrap_or(self.charisma)
    }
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
    let possible = Stat::Charisma.first()..=Stats::MOST;
    ensure!(
        possible.contains(&file.charisma),
        "charisma has to be from {} to {}",
        Stat::Charisma.first(),
        Stats::MOST
    );
    let possible = file.charisma..=Stats::MOST;
    let (mut sells, mut levels) = (Vec::new(), BTreeMap::new());
    for (level, ids) in &file.sells {
        ensure!(
            possible.contains(level),
            "sells: charisma {level} is not from {} to {}",
            file.charisma,
            Stats::MOST
        );
        for id in ids {
            let kind = placeholders::kind(id).context("sells")?;
            let before = levels.insert(kind, *level);
            ensure!(before.is_none(), "sells: {id} is there twice");
            sells.push(kind);
        }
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
        charisma: file.charisma,
        sells,
        levels,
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
        assert_eq!(
            ids,
            ["night_nurse", "foreman", "babushka", "magpie", "actuary"]
        );
        let catalogue = placeholders::catalogue().unwrap();
        for trader in all() {
            for &kind in &trader.sells {
                assert!(catalogue.value(&catalogue.new_item(kind)) > 0, "{kind}");
            }
        }
        // What is Russian is hers, and he has all else.
        let everything = placeholders::tagged().unwrap();
        let (foreman, babushka) = (named("foreman"), named("babushka"));
        let is_russian = |kind: &str| babushka.takes.contains(kind);
        assert!(foreman.sells.iter().all(|kind| !is_russian(kind)));
        assert!(babushka.sells.iter().all(|kind| is_russian(kind)));
        // Ammunition is what a beginner needs first.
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
            let seller = if is_russian(kind) { babushka } else { foreman };
            assert_eq!(seller.sells.contains(&kind), is_sold, "{kind}");
            assert!(foreman.takes.contains(kind), "{kind}");
        }
        assert!(named("actuary").sells.is_empty() && named("actuary").takes.is_empty());
        assert_eq!(named("magpie").takes.len(), everything.len());
        assert_eq!(
            named("night_nurse").takes.iter().collect::<Vec<_>>(),
            [&"placeholder:bandage", &"placeholder:medkit"]
        );
    }

    /// A gun is not sold to anybody who cannot get what it is made of and what it fires.
    #[test]
    fn what_a_gun_comes_with_takes_no_more_than_the_gun() {
        let takes = |kind: &str| {
            let mut sellers = all().iter().filter(|one| one.sells.contains(&kind));
            sellers.next().map(|one| one.charisma_for(kind))
        };
        for gun in placeholders::weapons() {
            let Some(most) = takes(gun) else { continue };
            for part in placeholders::comes_with(gun).unwrap().into_values() {
                assert!(takes(part).is_none_or(|part| part <= most), "{gun}: {part}");
            }
            let feeds = placeholders::usual_magazine(gun).or(placeholders::usual_shell(gun));
            let feeds = feeds.unwrap();
            assert!(takes(feeds).unwrap() <= most, "{gun}: {feeds}");
        }
        for (kind, at) in [
            ("g9", 3),
            ("mk4", 5),
            ("giselle", 7),
            ("mk7", 9),
            ("k47", 5),
            ("shaft", 7),
            ("level_iiia_insert", 3),
            ("level_iv_plate", 9),
            ("red_dot", 5),
            ("tripecon_reaper", 9),
            ("mk67", 5),
            ("g5", 5),
            ("mkgl", 9),
            ("40mm_he", 9),
        ] {
            assert_eq!(takes(&format!("placeholder:{kind}")), Some(at), "{kind}");
        }
        for (kind, _) in placeholders::loading() {
            if kind.ends_with("_armour_piercing") && !kind.contains("magazine") {
                assert_eq!(takes(kind), Some(9), "{kind}");
            }
        }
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
            "says": ["A.", "B."], "charisma": 4, "sells": {"4": ["core:g9"]}, "buys": ["gun"],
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
            ("\"charisma\": 4", "\"charisma\": 5", "sells"),
            ("\"charisma\": 4", "\"charisma\": 11", "charisma"),
            ("{\"4\"", "{\"11\"", "sells"),
            ("]}", "], \"5\": [\"core:g9\"]}", "twice"),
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
