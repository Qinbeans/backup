//! What the player can look like, from `looks/<kind>.json` in the core pack: the face, the hair,
//! the shirt and the pants. None of it changes a number, so there is no field for one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::pack::file;
use crate::config::paths;
use crate::render::voxel::Shade;

/// The longest that a name can be, so that there is room for it beside the figure.
const NAME: usize = 16;

/// The colours of a model that become others.
pub type Colours = BTreeMap<Shade, Shade>;

/// One part of what somebody looks like, of which there is always one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Face,
    Hair,
    Shirt,
    Pants,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Face, Self::Hair, Self::Shirt, Self::Pants];

    pub fn name(self) -> &'static str {
        match self {
            Self::Face => "FACE",
            Self::Hair => "HAIR",
            Self::Shirt => "SHIRT",
            Self::Pants => "PANTS",
        }
    }

    /// The name of its file.
    pub fn file(self) -> &'static str {
        match self {
            Self::Face => "face",
            Self::Hair => "hair",
            Self::Shirt => "shirt",
            Self::Pants => "pants",
        }
    }

    /// The pieces of the player's model that have its colours. Those of hair are only there with
    /// a look that has them.
    pub fn colours(self, piece: &str) -> bool {
        let limb = |names: [&str; 2]| {
            let (name, _) = piece.rsplit_once('_').unwrap_or((piece, ""));
            names.contains(&name)
        };
        match self {
            // The neck is on the torso.
            Self::Face => matches!(piece, "head" | "torso"),
            // The brows are on the head.
            Self::Hair => piece == "head" || Self::is_hair(piece),
            Self::Shirt => piece == "torso" || limb(["arm", "forearm"]),
            // The belt is on the hips, so that any shirt goes with them.
            Self::Pants => piece == "hips" || limb(["leg", "shin"]),
        }
    }

    pub fn is_hair(piece: &str) -> bool {
        piece.ends_with("_hair")
    }

    /// The colours of the model that tell its looks apart best.
    pub fn samples(self) -> [Shade; 2] {
        match self {
            Self::Face => [[0x9a, 0x76, 0x58], [0xa0, 0x7a, 0x5c]],
            Self::Hair => [[0x4a, 0x36, 0x26], [0x56, 0x40, 0x2e]],
            Self::Shirt | Self::Pants => [[0x3e, 0x46, 0x42], [0x36, 0x3e, 0x3a]],
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    looks: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    name: String,
    /// The pieces of the player's model that are there with it.
    #[serde(default)]
    shows: BTreeSet<String>,
    /// As in `9a7658`, from those of the model.
    #[serde(default)]
    colours: BTreeMap<String, String>,
}

/// One that can be chosen.
#[derive(Debug, PartialEq)]
pub struct Look {
    pub id: String,
    pub name: String,
    pub shows: BTreeSet<String>,
    pub colours: Colours,
}

impl Look {
    /// What a colour of the model is with it.
    pub fn of(&self, shade: Shade) -> Shade {
        self.colours.get(&shade).copied().unwrap_or(shade)
    }
}

type All = [Vec<Look>; Kind::ALL.len()];

/// All of them, by kind. They are read once.
pub fn open() -> Result<&'static All> {
    static ALL: OnceLock<All> = OnceLock::new();
    if let Some(all) = ALL.get() {
        return Ok(all);
    }
    let folder = paths::core_pack()?.join("looks");
    let mut all = All::default();
    for (kind, looks) in Kind::ALL.into_iter().zip(&mut all) {
        let path = folder.join(format!("{}.json", kind.file()));
        let read = check(kind, file::json(&path)?);
        *looks = read.with_context(|| format!("{} is broken", path.display()))?;
    }
    Ok(ALL.get_or_init(|| all))
}

/// The same for where nothing can be done about a broken file. The menu has opened them before,
/// and that is where it is told.
pub fn all(kind: Kind) -> &'static [Look] {
    open().map_or(&[], |all| &all[kind as usize])
}

fn check(kind: Kind, file: File) -> Result<Vec<Look>> {
    ensure!(!file.looks.is_empty(), "there is none");
    let mut ids = BTreeSet::new();
    let looks = file.looks.into_iter().map(|entry| {
        let Entry {
            id,
            name,
            shows,
            colours,
        } = entry;
        ensure!(ids.insert(id.clone()), "there are two with the id {id}");
        ensure!(
            !name.is_empty() && name.len() <= NAME,
            "the name of {id} has to have 1 to {NAME} letters"
        );
        // Anything else would be a way to put on what has to be found.
        ensure!(
            shows
                .iter()
                .all(|piece| kind == Kind::Hair && Kind::is_hair(piece)),
            "{id} shows something else than hair"
        );
        let colours = colours.iter().map(|(from, to)| Ok((hex(from)?, hex(to)?)));
        Ok(Look {
            id,
            name,
            shows,
            colours: colours.collect::<Result<_>>()?,
        })
    });
    looks.collect()
}

fn hex(colour: &str) -> Result<Shade> {
    let number = u32::from_str_radix(colour, 16);
    let number = number.ok().filter(|_| colour.len() == 6);
    let number = number.with_context(|| format!("{colour} is no colour such as 9a7658"))?;
    let [_, red, green, blue] = number.to_be_bytes();
    Ok([red, green, blue])
}

/// What somebody looks like: the place of one of each kind in its file. At first that is the
/// first of each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looks([usize; Kind::ALL.len()]);

impl Looks {
    /// Those with these ids. What there is no longer, or not yet, is the first of its kind.
    pub fn named(ids: [&str; Kind::ALL.len()]) -> Self {
        let find = |kind: Kind| {
            let id = ids[kind as usize];
            all(kind).iter().position(|look| look.id == id)
        };
        Self(Kind::ALL.map(|kind| find(kind).unwrap_or(0)))
    }

    /// Their ids, to be saved.
    pub fn ids(&self) -> [&'static str; Kind::ALL.len()] {
        Kind::ALL.map(|kind| self.get(kind).map_or("", |look| look.id.as_str()))
    }

    pub fn number(&self, kind: Kind) -> usize {
        self.0[kind as usize]
    }

    /// None only if the files are broken.
    pub fn get(&self, kind: Kind) -> Option<&'static Look> {
        all(kind).get(self.number(kind))
    }

    /// The same with another one of a kind, if there is one of that number.
    pub fn with(mut self, kind: Kind, number: usize) -> Self {
        if number < all(kind).len() {
            self.0[kind as usize] = number;
        }
        self
    }

    /// The colours of a piece of the player's model with them.
    pub fn colours_of(&self, piece: &str) -> Colours {
        let kinds = Kind::ALL.into_iter().filter(|kind| kind.colours(piece));
        let looks = kinds.filter_map(|kind| self.get(kind));
        looks.flat_map(|look| look.colours.clone()).collect()
    }

    /// The colours of one kind, for what is not a piece of that model: a sleeve, or a bare hand.
    pub fn colours(&self, kind: Kind) -> Colours {
        let look = self.get(kind);
        look.map(|look| look.colours.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::models::Shape;

    fn read(text: &str) -> Result<Vec<Look>> {
        check(Kind::Shirt, serde_json::from_str(text)?)
    }

    #[test]
    fn there_is_enough_to_choose_from() {
        let all = open().unwrap();
        let count = |kind: Kind| all[kind as usize].len();
        assert!(count(Kind::Shirt) >= 5 && count(Kind::Pants) >= 5);
        assert!(count(Kind::Face) > 1 && count(Kind::Hair) > 1);
        for looks in all {
            assert_eq!(looks[0].colours, Colours::new(), "the first is the model's");
            for (at, look) in looks.iter().enumerate() {
                let is_same =
                    |other: &Look| (&other.colours, &other.shows) == (&look.colours, &look.shows);
                assert!(
                    !looks[..at].iter().any(is_same),
                    "{} is there twice",
                    look.id
                );
            }
        }
    }

    /// Every colour that a look changes is there, and every piece that it shows.
    #[test]
    fn looks_are_about_the_players_model() {
        let shape = Shape::load("player").unwrap();
        let shades = |kind: Kind| -> BTreeSet<Shade> {
            let pieces = shape.pieces.iter();
            let pieces = pieces.filter(|piece| kind.colours(&piece.name));
            pieces.flat_map(|piece| piece.model.shades()).collect()
        };
        for kind in Kind::ALL {
            let mut there = shades(kind);
            assert!(!there.is_empty(), "{kind:?}");
            assert!(kind.samples().iter().all(|one| there.contains(one)));
            // Arms are other models in a raid.
            let arms: &[&str] = match kind {
                Kind::Face => &["arms/bare_hands/grip", "arms/bare_hands/loose"],
                Kind::Shirt => &["arms/sleeve", "arms/upper_sleeve"],
                Kind::Hair | Kind::Pants => &[],
            };
            for folder in arms {
                there.extend(Shape::load(folder).unwrap().whole().shades());
            }
            for look in all(kind) {
                for from in look.colours.keys() {
                    assert!(there.contains(from), "{}: {from:02x?}", look.id);
                }
                for piece in &look.shows {
                    assert!(shape.pieces.iter().any(|one| one.name == *piece));
                }
            }
        }
        // Whatever is on the body has the colours of a shirt or of pants, but never of both.
        for piece in &shape.pieces {
            let both = [Kind::Shirt, Kind::Pants].map(|kind| kind.colours(&piece.name));
            assert_ne!(both, [true; 2], "{}", piece.name);
        }
    }

    /// The sleeves that are seen in a raid, and the bare hands, change with the same looks.
    #[test]
    fn ones_own_arms_have_the_same_colours() {
        for (folder, kind) in [
            ("arms/sleeve", Kind::Shirt),
            ("arms/upper_sleeve", Kind::Shirt),
            ("arms/bare_hands/grip", Kind::Face),
        ] {
            let model = Shape::load(folder).unwrap().whole();
            for look in &all(kind)[1..] {
                let shades = model.shades();
                let left = shades.iter().filter(|one| !look.colours.contains_key(*one));
                assert_eq!(left.count(), 0, "{folder} in {}", look.id);
            }
        }
    }

    #[test]
    fn what_is_not_known_is_the_first() {
        let ids = Looks::default().ids();
        assert_eq!(Looks::named(ids), Looks::default());
        let other = Looks::default().with(Kind::Shirt, 2).with(Kind::Hair, 1);
        assert_eq!(Looks::named(other.ids()), other);
        let [face, hair, _, pants] = other.ids();
        let gone = Looks::named([face, hair, "a_shirt_of_gold", pants]);
        assert_eq!(gone, other.with(Kind::Shirt, 0));
        assert_eq!(other.with(Kind::Pants, 999), other);
    }

    #[test]
    fn what_does_not_belong_there_is_refused() {
        let good = r#"{"looks": [{"id": "a", "name": "A", "colours": {"3e4642": "000000"}}]}"#;
        assert_eq!(read(good).unwrap()[0].of([0x3e, 0x46, 0x42]), [0; 3]);
        for (from, to) in [
            (r#""name": "A""#, r#""name": "A", "armour": 40"#),
            (r#""name": "A""#, r#""name": "A", "shows": ["heavy_suit"]"#),
            (r#""name": "A""#, r#""name": "A name that is far too long""#),
            ("000000", "black"),
            (r#""looks""#, r#""speed": 2, "looks""#),
        ] {
            let bad = good.replacen(from, to, 1);
            assert_ne!(bad, good);
            assert!(read(&bad).is_err(), "{bad}");
        }
        assert!(read(r#"{"looks": []}"#).is_err());
        let twice = r#"{"looks": [{"id": "a", "name": "A"}, {"id": "a", "name": "B"}]}"#;
        assert!(read(twice).is_err());
    }
}
