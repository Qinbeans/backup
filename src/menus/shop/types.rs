//! The types of things on a trader's list, to see only one of them at a time. They follow from
//! what the packs say: the tags of a thing, and for a part the place on a gun that it goes to.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use anyhow::Result;
use backup_sim::stash::Catalogue;

use crate::content::placeholders;

/// In the order that they are listed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Type {
    Guns,
    Ammo,
    Magazines,
    Sights,
    Muzzles,
    Barrels,
    Handguards,
    Stocks,
    Grips,
    Rails,
    Triggers,
    Bolts,
    Handles,
    /// For any other place on a gun, such as one that only a pack knows.
    Parts,
    Armour,
    Medicine,
    Gear,
    Other,
}

/// What the row begins with, and shows everything.
pub const ALL: &str = "ALL";

impl Type {
    pub fn name(self) -> &'static str {
        match self {
            Self::Guns => "GUNS",
            Self::Ammo => "AMMO",
            Self::Magazines => "MAGS",
            Self::Sights => "SIGHTS",
            Self::Muzzles => "MUZZLES",
            Self::Barrels => "BARRELS",
            Self::Handguards => "GUARDS",
            Self::Stocks => "STOCKS",
            Self::Grips => "GRIPS",
            Self::Rails => "RAILS",
            Self::Triggers => "TRIGGERS",
            Self::Bolts => "BOLTS",
            Self::Handles => "HANDLES",
            Self::Parts => "PARTS",
            Self::Armour => "ARMOUR",
            Self::Medicine => "MEDS",
            Self::Gear => "GEAR",
            Self::Other => "OTHER",
        }
    }

    fn tagged(tag: &str) -> Option<Self> {
        Some(match tag {
            "gun" => Self::Guns,
            "ammo" => Self::Ammo,
            "magazine" => Self::Magazines,
            "armour" => Self::Armour,
            "medicine" => Self::Medicine,
            "backpack" | "clothes" => Self::Gear,
            "attachment" => Self::Parts,
            _ => return None,
        })
    }

    /// Of what goes to this place on a gun.
    fn at(place: &str) -> Self {
        match place {
            "sight" | "scope" | "canted" | "magnifier" => Self::Sights,
            "muzzle" | "silencer" | "choke" => Self::Muzzles,
            "tube" => Self::Magazines,
            "barrel" => Self::Barrels,
            "handguard" | "pump" | "shield" => Self::Handguards,
            "stock" | "adapter" | "cheek" => Self::Stocks,
            "grip" => Self::Grips,
            "left" | "right" | "under" | "left_2" | "right_2" | "under_2" | "top_2"
            | "left_mount" | "right_mount" | "under_mount" | "side" | "rail" | "cover" => {
                Self::Rails
            }
            "trigger" => Self::Triggers,
            "bolt" => Self::Bolts,
            "charging_handle" => Self::Handles,
            "front" | "back" | "arms" | "legs" => Self::Armour,
            _ => Self::Parts,
        }
    }
}

/// The type of every kind that there is.
fn sort(tagged: &[(&'static str, Vec<String>)], catalogue: &Catalogue) -> BTreeMap<String, Type> {
    let mut places = BTreeMap::new();
    for (gun, _) in tagged {
        let gun = catalogue.new_item(gun);
        for mount in catalogue.kind(&gun).iter().flat_map(|kind| &kind.mounts) {
            for part in &mount.takes {
                places.entry(part.as_str()).or_insert(mount.name.as_str());
            }
        }
    }
    let sorted = tagged.iter().map(|(kind, tags)| {
        let type_ = tags.iter().find_map(|tag| Type::tagged(tag));
        let type_ = match (type_, places.get(kind)) {
            (Some(Type::Parts), Some(place)) => Type::at(place),
            (type_, _) => type_.unwrap_or(Type::Other),
        };
        ((*kind).to_owned(), type_)
    });
    sorted.collect()
}

/// The type of a kind. They are read once.
pub fn of(kind: &str, catalogue: &Catalogue) -> Type {
    static ALL: OnceLock<BTreeMap<String, Type>> = OnceLock::new();
    let read = || -> Result<_> { Ok(sort(&placeholders::tagged()?, catalogue)) };
    // The traders were read from the same files, and nothing is offered without them.
    let all = ALL.get_or_init(|| read().unwrap_or_default());
    all.get(kind).copied().unwrap_or(Type::Other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_are_of_the_type_that_the_packs_say() {
        let catalogue = placeholders::catalogue().unwrap();
        for (kind, type_) in [
            ("saba", Type::Guns),
            ("9mm", Type::Ammo),
            ("red_dot", Type::Sights),
            ("hush_can", Type::Muzzles),
            ("mk4_handguard", Type::Handguards),
            ("canis_cheek", Type::Stocks),
            ("shurfire_torch", Type::Rails),
            ("shell_holder", Type::Rails),
            ("bee_square_rail", Type::Rails),
            ("tony_tube", Type::Magazines),
            ("silentco_salvage", Type::Muzzles),
            ("add_duck_bill", Type::Muzzles),
            ("swiss_pump", Type::Handguards),
            ("lumberjack_stock", Type::Stocks),
            ("scalawag_leap", Type::Sights),
            ("maelstrom_rasor", Type::Sights),
            ("klaw_handle", Type::Handles),
            ("g9_slide", Type::Parts),
            ("helmet", Type::Armour),
            ("backpack", Type::Gear),
            ("medkit", Type::Medicine),
            ("scrap", Type::Other),
        ] {
            let kind = format!("placeholder:{kind}");
            assert_eq!(of(&kind, &catalogue), type_, "{kind}");
        }
    }

    #[test]
    fn a_place_or_a_tag_that_is_new_needs_nothing_here() {
        let mut catalogue = Vec::new();
        let base = placeholders::catalogue().unwrap();
        let mut gun = base.kind(&base.new_item("placeholder:g9")).unwrap().clone();
        gun.mounts.truncate(1);
        gun.mounts[0].name = "bayonet".into();
        gun.mounts[0].takes = vec!["spike".into()];
        catalogue.push(("gun".to_owned(), gun));
        let tagged = [
            ("gun", vec!["gun".into()]),
            ("spike", vec!["shiny".into(), "attachment".into()]),
            ("tin", vec!["food".into()]),
        ];
        let sorted = sort(&tagged, &Catalogue::new(catalogue));
        assert_eq!(sorted["spike"], Type::Parts);
        assert_eq!(sorted["tin"], Type::Other);
    }
}
