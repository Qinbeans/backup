//! What people have drawn and written. It is only there to be read.

use super::{PLAIN, Thing};

const fn paper(
    id: &'static str,
    [name, short]: [&'static str; 2],
    grams: u32,
    color: [u8; 3],
    model: &'static str,
) -> Thing {
    Thing {
        id,
        name,
        short,
        grams,
        color,
        model: Some(model),
        ..PLAIN
    }
}

pub(super) const THINGS: &[Thing] = &[
    paper(
        "placeholder:factory_floor_plan",
        ["Factory floor plan", "Plan"],
        20,
        [150, 140, 108],
        "items/factory_floor_plan",
    ),
    paper(
        "placeholder:forest_walking_map",
        ["Forest walking map", "Map"],
        40,
        [104, 128, 84],
        "items/forest_walking_map",
    ),
    paper(
        "placeholder:dam_blueprint",
        ["Dam blueprint", "Blue"],
        30,
        [48, 78, 124],
        "items/dam_blueprint",
    ),
    paper(
        "placeholder:moor_range_card",
        ["Moor range card", "Card"],
        15,
        [146, 126, 92],
        "items/moor_range_card",
    ),
    paper(
        "placeholder:carpathia_weather_page",
        ["Carpathia weather page", "Page"],
        10,
        [140, 146, 150],
        "items/carpathia_weather_page",
    ),
    paper(
        "placeholder:quarry_haul_plan",
        ["Quarry haul plan", "Haul"],
        20,
        [176, 146, 104],
        "items/quarry_haul_plan",
    ),
];
