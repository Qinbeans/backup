//! The quiet guns in 9x39, their magazines, and every part that is made for them. The weights are from
//! docs/research/2026-12-28-quiet-guns.md.

use super::rifles::{part, rifle};
use super::{Loads, PLAIN, Size, Thing};

const BLUED: [u8; 3] = [56, 60, 68];
const BLACK: [u8; 3] = [46, 48, 52];
const WOOD: [u8; 3] = [124, 76, 44];
const OLIVE: [u8; 3] = [92, 98, 70];
const RED: [u8; 3] = [132, 40, 40];

/// What feeds the Shaft and the Threadcutter: each takes both, and the longer one of
/// `magazines`.
const SHAFT_MAGAZINES: &[&str] = &[
    "placeholder:shaft_magazine",
    "placeholder:shaft_magazine_armour_piercing",
    "placeholder:shaft_magazine_heavy",
    "placeholder:shaft_magazine_sniper",
    "placeholder:shaft_magazine_hardened",
    "placeholder:threadcutter_magazine",
    "placeholder:threadcutter_magazine_armour_piercing",
    "placeholder:threadcutter_magazine_heavy",
    "placeholder:threadcutter_magazine_sniper",
    "placeholder:threadcutter_magazine_hardened",
];
const THREADCUTTER_MAGAZINES: &[&str] = &[
    "placeholder:threadcutter_magazine",
    "placeholder:threadcutter_magazine_armour_piercing",
    "placeholder:threadcutter_magazine_heavy",
    "placeholder:threadcutter_magazine_sniper",
    "placeholder:threadcutter_magazine_hardened",
    "placeholder:shaft_magazine",
    "placeholder:shaft_magazine_armour_piercing",
    "placeholder:shaft_magazine_heavy",
    "placeholder:shaft_magazine_sniper",
    "placeholder:shaft_magazine_hardened",
];
const THUNDERSTORM_MAGAZINES: &[&str] = &[
    "placeholder:thunderstorm_magazine",
    "placeholder:thunderstorm_magazine_armour_piercing",
    "placeholder:thunderstorm_magazine_heavy",
    "placeholder:thunderstorm_magazine_sniper",
    "placeholder:thunderstorm_magazine_hardened",
];

const fn magazine(
    id: &'static str,
    [name, short]: [&'static str; 2],
    grams: u32,
    color: [u8; 3],
    [model, of]: [&'static str; 2],
    round: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        color,
        model: Some(model),
        grams,
        size: Size::new(1, 2),
        loads: Some(Loads::Magazine(of, round)),
        ..PLAIN
    }
}

pub(super) const THINGS: &[Thing] = &[
    Thing {
        fed_by: SHAFT_MAGAZINES,
        ..rifle("placeholder:shaft", "Shaft", 2010, BLUED, "weapons/shaft")
    },
    Thing {
        fed_by: THREADCUTTER_MAGAZINES,
        ..rifle(
            "placeholder:threadcutter",
            "Threadcutter",
            1930,
            WOOD,
            "weapons/threadcutter",
        )
    },
    Thing {
        size: Size::new(4, 2),
        fed_by: THUNDERSTORM_MAGAZINES,
        ..rifle(
            "placeholder:thunderstorm",
            "Thunderstorm",
            2740,
            BLACK,
            "weapons/thunderstorm",
        )
    },
    magazine(
        "placeholder:shaft_magazine",
        ["Shaft magazine, ball", "Mag"],
        650,
        BLACK,
        ["magazines/shaft_magazine", "core:shaft_magazine"],
        "core:9x39",
    ),
    magazine(
        "placeholder:shaft_magazine_armour_piercing",
        ["Shaft magazine, armour piercing", "AP"],
        650,
        RED,
        ["magazines/shaft_magazine", "core:shaft_magazine"],
        "core:9x39_armour_piercing",
    ),
    Thing {
        size: Size::new(1, 1),
        ..magazine(
            "placeholder:threadcutter_magazine",
            ["Threadcutter magazine, ball", "Mag"],
            350,
            BLACK,
            [
                "magazines/threadcutter_magazine",
                "core:threadcutter_magazine",
            ],
            "core:9x39",
        )
    },
    Thing {
        size: Size::new(1, 1),
        ..magazine(
            "placeholder:threadcutter_magazine_armour_piercing",
            ["Threadcutter magazine, armour piercing", "AP"],
            350,
            RED,
            [
                "magazines/threadcutter_magazine",
                "core:threadcutter_magazine",
            ],
            "core:9x39_armour_piercing",
        )
    },
    magazine(
        "placeholder:thunderstorm_magazine",
        ["Thunderstorm magazine, ball", "Mag"],
        690,
        BLACK,
        [
            "magazines/thunderstorm_magazine",
            "core:thunderstorm_magazine",
        ],
        "core:9x39",
    ),
    magazine(
        "placeholder:thunderstorm_magazine_armour_piercing",
        ["Thunderstorm magazine, armour piercing", "AP"],
        690,
        RED,
        [
            "magazines/thunderstorm_magazine",
            "core:thunderstorm_magazine",
        ],
        "core:9x39_armour_piercing",
    ),
    part(
        "placeholder:quiet_handguard",
        ["Quiet handguard", "Grd"],
        90,
        BLACK,
        2,
        "items/quiet_handguard",
    ),
    part(
        "placeholder:quiet_rail_guard",
        ["Quiet rail guard", "Rail"],
        210,
        BLUED,
        2,
        "items/quiet_rail_guard",
    ),
    part(
        "placeholder:quiet_rail_cover",
        ["Quiet rail cover", "Rail"],
        160,
        BLUED,
        2,
        "items/quiet_rail_cover",
    ),
    part(
        "placeholder:psst_scope",
        ["Psst scope", "4x"],
        580,
        OLIVE,
        3,
        "items/psst_scope",
    ),
    part(
        "placeholder:shaft_stock",
        ["Shaft stock", "Stk"],
        400,
        BLUED,
        2,
        "items/shaft_stock",
    ),
    part(
        "placeholder:birch_stock",
        ["Birch stock", "Stk"],
        580,
        WOOD,
        3,
        "items/birch_stock",
    ),
    part(
        "placeholder:alloy_stock",
        ["Alloy stock", "Stk"],
        620,
        BLUED,
        3,
        "items/alloy_stock",
    ),
    part(
        "placeholder:sleeve_grip",
        ["Sleeve grip", "Grip"],
        190,
        BLACK,
        1,
        "items/sleeve_grip",
    ),
    part(
        "placeholder:thunderstorm_can",
        ["Thunderstorm can", "Can"],
        480,
        BLACK,
        2,
        "items/thunderstorm_can",
    ),
];
