//! What others see of somebody in a raid: their looks, what they have on, and their two guns. It can be written down and sent, and whatever comes from elsewhere and is not known here is left out.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::kit::Gun;
use super::looks::{Kind, Looks};
use super::outfit::Outfit;
use super::placeholders;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "Written", from = "Written")]
pub struct Appearance {
    /// Without a gun, as that depends on which one is out.
    pub worn: Outfit,
    pub guns: [Option<Gun>; 2],
}

impl Appearance {
    pub fn new(worn: Outfit, guns: [Option<Gun>; 2]) -> Self {
        Self {
            worn: Outfit { gun: None, ..worn },
            guns,
        }
    }

    /// With the gun of this place in the hands, if there is one.
    pub fn outfit(&self, place: usize) -> Outfit {
        Outfit {
            gun: self.guns.get(place).cloned().flatten(),
            ..self.worn.clone()
        }
    }
}

/// The same by the names that things have in the core pack.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Written {
    looks: [String; Kind::ALL.len()],
    helmet: Option<String>,
    goggles: Option<String>,
    mask: Option<String>,
    gear: Vec<String>,
    gloves: Option<String>,
    guns: [Option<WrittenGun>; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WrittenGun {
    folder: String,
    #[serde(default)]
    fitted: Vec<(String, String)>,
    #[serde(default)]
    slots: BTreeMap<String, u8>,
    #[serde(default)]
    flipped: bool,
}

impl From<Appearance> for Written {
    fn from(one: Appearance) -> Self {
        let Outfit {
            looks,
            helmet,
            goggles,
            mask,
            gear,
            gloves,
            gun: _,
        } = one.worn;
        let written = |gun: Gun| WrittenGun {
            folder: gun.folder.into(),
            fitted: gun
                .fitted
                .into_iter()
                .map(|(at, on)| (at, on.into()))
                .collect(),
            slots: gun.slots,
            flipped: gun.flipped,
        };
        Self {
            looks: looks.ids().map(String::from),
            helmet: helmet.map(String::from),
            goggles: goggles.map(String::from),
            mask: mask.map(String::from),
            gear: gear.into_iter().map(String::from).collect(),
            gloves: gloves.map(String::from),
            guns: one.guns.map(|gun| gun.map(written)),
        }
    }
}

impl From<Written> for Appearance {
    fn from(one: Written) -> Self {
        let known = |folder: Option<String>| placeholders::folder(&folder?);
        let looks = one.looks.each_ref().map(String::as_str);
        let worn = Outfit {
            looks: Looks::named(looks),
            helmet: known(one.helmet),
            goggles: known(one.goggles),
            mask: known(one.mask),
            // A vest and a backpack.
            gear: one
                .gear
                .into_iter()
                .take(2)
                .filter_map(|gear| known(Some(gear)))
                .collect(),
            gloves: known(one.gloves),
            gun: None,
        };
        let gun = |gun: WrittenGun| {
            let fitted = gun.fitted.iter().map(|(at, on)| (at.as_str(), on.as_str()));
            let with = placeholders::gun_with(&gun.folder, fitted, gun.flipped)?;
            let slots = gun.slots.into_iter();
            let slots = slots.filter(|(place, _)| with.fitted.contains_key(place));
            Some(Gun {
                slots: slots.collect(),
                ..with
            })
        };
        Self::new(worn, one.guns.map(|one| one.and_then(gun)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn somebody() -> Appearance {
        let worn = Outfit {
            looks: Looks::default().with(Kind::Hair, 1),
            helmet: Some("items/combat_helmet"),
            goggles: Some("items/hoot_15"),
            mask: Some("items/jaw_guard"),
            gear: vec!["items/vest"],
            gloves: None,
            gun: Some(Gun::new("weapons/g9")),
        };
        let guns = [Some(Gun::new("weapons/smg9")), Some(Gun::new("weapons/g9"))];
        Appearance::new(worn, guns)
    }

    #[test]
    fn it_is_the_same_after_it_was_sent() {
        let one = somebody();
        assert_eq!(one.worn.gun, None);
        let sent = serde_json::to_string(&one).unwrap();
        assert_eq!(serde_json::from_str::<Appearance>(&sent).unwrap(), one);
        assert_eq!(one.outfit(1).gun, Some(Gun::new("weapons/g9")));
        assert_eq!(one.outfit(2).gun, None);
    }

    /// It may come from a newer game, or from somebody who means harm.
    #[test]
    fn what_nobody_knows_is_left_out() {
        let sent = r#"{"looks": ["?", "?", "?", "?"], "helmet": "../../etc", "gear": ["items/vest", "items/gold"],
            "guns": [{"folder": "items/vest"},
                {"folder": "weapons/g9", "fitted": [["barrel", "items/gold"], ["nowhere", "items/vest"]]}]}"#;
        let one: Appearance = serde_json::from_str(sent).unwrap();
        assert_eq!(one.worn.helmet, None);
        assert_eq!(one.worn.gear, ["items/vest"]);
        assert_eq!(one.guns, [None, Some(Gun::bare("weapons/g9"))]);
        assert_eq!(one.worn.looks, Looks::default());
        let nothing: Appearance = serde_json::from_str("{}").unwrap();
        assert_eq!(nothing, Appearance::default());
    }
}
