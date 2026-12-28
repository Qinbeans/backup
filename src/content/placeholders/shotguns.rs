//! What else goes on the Bernard and the ADD.

use backup_sim::stash::Size;

use super::{PLAIN, Thing};

pub(super) const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:bernard_long_tube",
        name: "Bernard long tube",
        short: "Tube",
        grams: 230,
        color: [66, 68, 74],
        model: Some("items/bernard_long_tube"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:tony_tube",
        name: "Tony tube",
        short: "Tube",
        grams: 170,
        color: [120, 124, 132],
        model: Some("items/tony_tube"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:carbon_copy_tube",
        name: "Carbon copy tube",
        short: "Tube",
        grams: 80,
        color: [44, 46, 50],
        model: Some("items/carbon_copy_tube"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_long_tube",
        name: "ADD long tube",
        short: "Tube",
        grams: 240,
        color: [60, 62, 68],
        model: Some("items/add_long_tube"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard_choke_barrel",
        name: "Bernard choke barrel",
        short: "Brl",
        grams: 960,
        color: [52, 54, 58],
        model: Some("items/bernard_choke_barrel"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_choke_adapter",
        name: "ADD choke adapter",
        short: "Adpt",
        grams: 110,
        color: [110, 114, 122],
        model: Some("items/add_choke_adapter"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_duck_bill",
        name: "ADD duck bill",
        short: "Bill",
        grams: 190,
        color: [40, 42, 46],
        model: Some("items/add_duck_bill"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:choke_artist",
        name: "Choke artist",
        short: "Chok",
        grams: 60,
        color: [140, 44, 36],
        model: Some("items/choke_artist"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:loose_cannon",
        name: "Loose cannon",
        short: "Chok",
        grams: 50,
        color: [176, 138, 56],
        model: Some("items/loose_cannon"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:silentco_salvage",
        name: "Silentco salvage",
        short: "Can",
        grams: 880,
        color: [52, 52, 56],
        model: Some("items/silentco_salvage"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:tony_slots",
        name: "Tony slots",
        short: "Pump",
        grams: 240,
        color: [48, 50, 54],
        model: Some("items/tony_slots"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:swiss_pump",
        name: "Swiss pump",
        short: "Pump",
        grams: 380,
        color: [48, 50, 54],
        model: Some("items/swiss_pump"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bee_square_rail",
        name: "Bee square rail",
        short: "Rail",
        grams: 90,
        color: [110, 114, 122],
        model: Some("items/bee_square_rail"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:tall_order_rail",
        name: "Tall order rail",
        short: "Rail",
        grams: 160,
        color: [44, 46, 50],
        model: Some("items/tall_order_rail"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:lumberjack_stock",
        name: "Lumberjack stock",
        short: "Stck",
        grams: 780,
        color: [107, 69, 38],
        model: Some("items/lumberjack_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:add_fixed_stock",
        name: "ADD fixed stock",
        short: "Stck",
        grams: 610,
        color: [44, 46, 50],
        model: Some("items/add_fixed_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:bare_bones_stock",
        name: "Bare bones stock",
        short: "Stck",
        grams: 420,
        color: [110, 114, 122],
        model: Some("items/bare_bones_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:slide_whistle_stock",
        name: "Slide whistle stock",
        short: "Stck",
        grams: 430,
        color: [110, 114, 122],
        model: Some("items/slide_whistle_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hula_hoop_stock",
        name: "Hula hoop stock",
        short: "Stck",
        grams: 560,
        color: [66, 68, 74],
        model: Some("items/hula_hoop_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
];
