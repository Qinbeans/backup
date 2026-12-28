//! The HYNA and the Canis, their parts, and the rifle magazine with rounds of .300 in it.

use super::rifles::{magazine, part, rifle};
use super::{Size, Thing};

const BROWN: [u8; 3] = [100, 86, 66];
const GREY: [u8; 3] = [84, 90, 98];
const BLACK: [u8; 3] = [54, 56, 60];
const COPPER: [u8; 3] = [140, 82, 54];
const SAND: [u8; 3] = [124, 106, 74];

pub const THINGS: &[Thing] = &[
    rifle("placeholder:hyna", "HYNA", 1645, BROWN, "weapons/hyna"),
    Thing {
        size: Size::new(4, 2),
        ..rifle("placeholder:canis", "Canis", 2015, GREY, "weapons/canis")
    },
    magazine(
        "placeholder:stanag_magazine_300_blk",
        ["STANAG magazine, 300 BLK ball", "300"],
        578,
        [120, 84, 58],
        "core:300_blk",
    ),
    magazine(
        "placeholder:stanag_magazine_300_blk_copper",
        ["STANAG magazine, 300 BLK copper", "Cop"],
        548,
        [150, 78, 58],
        "core:300_blk_copper",
    ),
    magazine(
        "placeholder:stanag_magazine_300_blk_subsonic",
        ["STANAG magazine, 300 BLK subsonic", "Sub"],
        750,
        [96, 70, 140],
        "core:300_blk_subsonic",
    ),
    part(
        "placeholder:hyna_barrel",
        ["HYNA barrel", "Brl"],
        780,
        BROWN,
        3,
        "items/hyna_barrel",
    ),
    part(
        "placeholder:canis_barrel",
        ["Canis barrel", "Brl"],
        840,
        GREY,
        3,
        "items/canis_barrel",
    ),
    part(
        "placeholder:dna_stub",
        ["DNA stub", "Stub"],
        640,
        GREY,
        2,
        "items/dna_stub",
    ),
    part(
        "placeholder:dna_long_barrel",
        ["DNA long barrel", "Brl"],
        930,
        BLACK,
        3,
        "items/dna_long_barrel",
    ),
    part(
        "placeholder:dna_300_barrel",
        ["DNA 300 barrel", "300"],
        860,
        COPPER,
        3,
        "items/dna_300_barrel",
    ),
    part(
        "placeholder:dna_300_stub",
        ["DNA 300 stub", "300"],
        560,
        COPPER,
        2,
        "items/dna_300_stub",
    ),
    part(
        "placeholder:silentco_hider",
        ["Silentco hider", "Prng"],
        100,
        BLACK,
        1,
        "items/silentco_hider",
    ),
    part(
        "placeholder:jaymack_brake",
        ["Jaymack brake", "Brk"],
        125,
        GREY,
        1,
        "items/jaymack_brake",
    ),
    part(
        "placeholder:sandbag_can",
        ["Sandbag can", "Can"],
        510,
        SAND,
        2,
        "items/sandbag_can",
    ),
    part(
        "placeholder:dna_irons",
        ["DNA irons", "Iron"],
        120,
        BLACK,
        1,
        "items/dna_irons",
    ),
    part(
        "placeholder:hyna_stock",
        ["HYNA stock", "Stck"],
        420,
        BLACK,
        2,
        "items/hyna_stock",
    ),
    part(
        "placeholder:midwife_stock",
        ["Midwife stock", "Stck"],
        380,
        GREY,
        2,
        "items/midwife_stock",
    ),
    part(
        "placeholder:kung_foo_grip",
        ["Kung foo grip", "Grip"],
        85,
        BLACK,
        1,
        "items/kung_foo_grip",
    ),
    part(
        "placeholder:hyna_trigger",
        ["HYNA trigger", "Trg"],
        70,
        BLACK,
        1,
        "items/hyna_trigger",
    ),
    part(
        "placeholder:canis_trigger",
        ["Canis trigger", "Trg"],
        130,
        BLACK,
        1,
        "items/canis_trigger",
    ),
    part(
        "placeholder:tight_link",
        ["Tight link", "Trg"],
        120,
        COPPER,
        1,
        "items/tight_link",
    ),
    part(
        "placeholder:hyna_bolt",
        ["HYNA bolt", "Bolt"],
        520,
        BLACK,
        1,
        "items/hyna_bolt",
    ),
    part(
        "placeholder:canis_bolt",
        ["Canis bolt", "Bolt"],
        520,
        GREY,
        1,
        "items/canis_bolt",
    ),
    part(
        "placeholder:second_cut_bolt",
        ["Second cut bolt", "Bolt"],
        440,
        GREY,
        1,
        "items/second_cut_bolt",
    ),
    part(
        "placeholder:hyna_handle",
        ["HYNA handle", "Hndl"],
        30,
        BLACK,
        1,
        "items/hyna_handle",
    ),
    part(
        "placeholder:canis_handle",
        ["Canis handle", "Hndl"],
        50,
        GREY,
        1,
        "items/canis_handle",
    ),
    part(
        "placeholder:klaw_handle",
        ["Klaw handle", "Hndl"],
        35,
        COPPER,
        1,
        "items/klaw_handle",
    ),
    part(
        "placeholder:folding_handle",
        ["Folding handle", "Hndl"],
        45,
        BLACK,
        1,
        "items/folding_handle",
    ),
    part(
        "placeholder:canis_cheek",
        ["Canis cheek rest", "Rest"],
        90,
        BLACK,
        1,
        "items/canis_cheek",
    ),
    part(
        "placeholder:mutton_chop",
        ["Mutton chop", "Chop"],
        140,
        COPPER,
        1,
        "items/mutton_chop",
    ),
];

#[cfg(test)]
mod tests {
    use backup_sim::player::Weapon;
    use backup_sim::stash::{Grid, Id, Refusal, Stash};

    use super::super::{catalogue, fit_usual};
    use crate::content::kit::Gun;
    use crate::content::pack;
    use crate::content::placeholders::STASH_SIZE;

    fn rules(gun: &'static str, parts: &[(&str, &'static str)]) -> Weapon {
        let gun = parts
            .iter()
            .fold(Gun::new(gun), |gun, (place, part)| gun.with(place, part));
        gun.rules().unwrap()
    }

    fn number(round: &str) -> u8 {
        pack::number("ammo", round).unwrap()
    }

    #[test]
    fn the_barrel_decides_what_they_fire() {
        for gun in ["weapons/hyna", "weapons/canis"] {
            let own = rules(gun, &[]);
            let other = rules(gun, &[("barrel", "items/dna_300_barrel")]);
            assert!(own.is_whole && other.is_whole);
            for (round, is_300) in [
                ("core:5_56", false),
                ("core:5_56_open_tip", false),
                ("core:300_blk", true),
                ("core:300_blk_subsonic", true),
            ] {
                assert_eq!(own.fires(number(round)), !is_300, "{round} in {gun}");
                assert_eq!(other.fires(number(round)), is_300, "{round} in {gun}");
            }
            assert_eq!(own.magazine.kind, other.magazine.kind, "the same magazine");
            assert_ne!(own.magazine.round, other.magazine.round);
            let first = |weapon: &Weapon| weapon.rounds[0].unwrap();
            assert!(first(&other).damage > first(&own).damage);
            assert!(first(&other).speed < first(&own).speed);
            // Safe, and one shot at a time: no other one is sold.
            assert_eq!(own.selector, rules("weapons/saba", &[]).selector);
        }
        let stub = rules("weapons/hyna", &[("barrel", "items/dna_300_stub")]);
        assert!(stub.fires(number("core:300_blk")) && !stub.fires(number("core:5_56")));
    }

    /// A gun as it comes, and what else one has, lying beside it.
    fn bench(gun: &str, others: &[&str]) -> (Stash, Id, Vec<Id>) {
        let catalogue = catalogue().unwrap();
        let mut stash = Stash::new(STASH_SIZE);
        let mut add = |kind: &str| {
            let item = catalogue.new_item(&format!("placeholder:{kind}"));
            stash.add_anywhere(&item, Grid::Stash, &catalogue).unwrap()
        };
        let id = add(gun);
        let others = others.iter().map(|kind| add(kind)).collect();
        fit_usual(&mut stash, id, &catalogue).unwrap();
        (stash, id, others)
    }

    #[test]
    fn only_what_is_for_the_calibre_goes_on() {
        let catalogue = catalogue().unwrap();
        let others = [
            "stanag_magazine",
            "stanag_magazine_300_blk",
            "dna_300_barrel",
            "gate_birdcage",
            "sandbag_can",
            "jaymack_brake_300",
        ];
        for gun in ["hyna", "canis"] {
            let (mut stash, id, others) = bench(gun, &others);
            let [ball, blk, barrel, cage, can, brake] = others[..] else {
                unreachable!()
            };
            assert_eq!(stash.fit(blk, id, &catalogue), Err(Refusal::OtherCalibre));
            stash.fit(ball, id, &catalogue).unwrap();
            // There are rounds in it that would not go through that barrel.
            assert_eq!(
                stash.fit(barrel, id, &catalogue),
                Err(Refusal::LoadedWithOther)
            );
            stash.set_rounds(ball, "placeholder:stanag_magazine", 0);
            // Nor through what is on the muzzle of the one it has.
            let fitted = stash.fit(barrel, id, &catalogue);
            assert_eq!(fitted, Err(Refusal::HoldsOther));
            let on_muzzle = |stash: &Stash| {
                let mut on = stash.fitted(id);
                let is_it = |p: &&backup_sim::stash::Packed| p.item.kind.contains("aymack_brake");
                let hides = |p: &&backup_sim::stash::Packed| p.item.kind.contains("silentco");
                on.find(|(_, _, p)| is_it(p) || hides(p))
                    .map(|(_, id, _)| id)
            };
            let own = on_muzzle(&stash).unwrap();
            stash.lay_down(own, Grid::Stash, &catalogue).unwrap();
            stash.fit(barrel, id, &catalogue).unwrap();
            assert_eq!(stash.fit(cage, id, &catalogue), Err(Refusal::OtherCalibre));
            // A can locks onto a brake.
            assert_eq!(stash.fit(can, id, &catalogue), Err(Refusal::NothingToBeOn));
            stash.fit(brake, id, &catalogue).unwrap();
            stash.fit(can, id, &catalogue).unwrap();
            stash.fit(blk, id, &catalogue).unwrap();
            assert_eq!(stash.calibre(id, &catalogue), Some("core:300_blk"));
        }
    }

    #[test]
    fn what_the_real_ones_do_not_take_does_not_go_on() {
        let catalogue = catalogue().unwrap();
        let refused = |gun, part| {
            let (mut stash, id, others) = bench(gun, &[part]);
            stash.set_magazine(id, None, &catalogue);
            // What it has on the muzzle is only for the calibre it comes in.
            let is_hider =
                |on: &&backup_sim::stash::Packed| on.item.kind.ends_with("silentco_hider");
            let muzzle = stash.fitted(id).find(|(_, _, on)| is_hider(on));
            if let Some(muzzle) = muzzle.map(|(_, id, _)| id) {
                stash.throw_away(muzzle, &catalogue).unwrap();
            }
            stash.fit(others[0], id, &catalogue).is_err()
        };
        for part in [
            "giselle_barrel",
            "gate_bolt",
            "rapture_handle",
            "mk4_handguard",
            "mk4_stock",
        ] {
            assert!(refused("hyna", part) && refused("canis", part), "{part}");
        }
        for part in ["klaw_handle", "dna_stub", "hyna_bolt"] {
            assert!(refused("mk4", part) && !refused("hyna", part) && !refused("canis", part));
        }
        // The barrel is too short for the one, and the finger too far away.
        for part in ["dna_300_stub", "giselle_trigger", "midwife_stock"] {
            assert!(refused("canis", part) && !refused("hyna", part), "{part}");
        }
        // What came with one goes on others.
        for gun in ["mk4", "mk16", "novacain", "giselle", "hyna"] {
            assert!(
                !refused(gun, "kung_foo_grip") && !refused(gun, "jaymack_brake"),
                "{gun}"
            );
        }
    }
}
