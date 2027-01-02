//! What is written small on a stack of rounds, and on what is filled with them.

use super::{Loads, thing};

/// How the folders of rounds begin, and what is written for that. The first that fits counts.
const CALIBRES: [(&str, &str); 16] = [
    ("5_45x39", "5.45"),
    ("5_56", "5.56"),
    ("300_blk", "300"),
    ("6_8_spicy", "6.8"),
    ("7_62x39", "762x39"),
    ("7_62", "7.62"),
    ("9x39", "9x39"),
    ("8_6_blk", "8.6"),
    ("9mm", "9mm"),
    ("35mm", "35mm"),
    ("40mm", "40mm"),
    ("00_buck", "00"),
    ("no_4_buck", "#4"),
    ("slug", "Slug"),
    ("flechette", "Flech"),
    ("", "?"),
];

/// The calibre of a loose round and which kind of that it is. An ordinary one needs no word for that.
pub fn label(kind: &str) -> Option<[&'static str; 2]> {
    let thing = thing(kind)?;
    let Some(Loads::Rounds(round)) = thing.loads else {
        return None;
    };
    let folder = round.trim_start_matches("core:");
    let (begins, calibre) = CALIBRES.iter().find(|(one, _)| folder.starts_with(one))?;
    let is_ordinary = folder == *begins;
    Some([calibre, if is_ordinary { "" } else { thing.short }])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::content::placeholders::things;

    #[test]
    fn every_kind_of_round_has_a_label_of_its_own() {
        let mut seen = BTreeSet::new();
        let kinds = || things().map(|thing| thing.id);
        for [calibre, kind] in kinds().filter_map(label) {
            assert!(
                (1..=6).contains(&calibre.len()) && calibre != "?",
                "{calibre} {kind}"
            );
            // Beside it goes how many there are.
            assert!(kind.len() <= 3, "{calibre} {kind}");
            assert!(seen.insert([calibre, kind]), "two are {calibre} {kind}");
        }
        assert_eq!(
            seen.len(),
            std::fs::read_dir("packs/core/ammo").unwrap().count()
        );
        assert_eq!(label("placeholder:5_56"), Some(["5.56", ""]));
        assert_eq!(
            label("placeholder:7_62x39_armour_piercing"),
            Some(["762x39", "AP"])
        );
        assert_eq!(label("placeholder:g9"), None);
    }
}
