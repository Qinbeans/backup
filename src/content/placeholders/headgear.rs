//! Helmets that take goggles, and masks, which are worn before the face.

use backup_sim::stash::Size;

use super::{PLAIN, Thing, Worn};

pub(super) const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:bump_helmet",
        name: "Bump helmet",
        short: "Bump",
        grams: 620,
        color: [48, 50, 52],
        model: Some("items/bump_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:solenya_helmet",
        name: "Solenya helmet",
        short: "Soln",
        grams: 1_050,
        color: [86, 92, 62],
        model: Some("items/solenya_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:rifle_helmet",
        name: "Rifle helmet",
        short: "Rifl",
        grams: 1_950,
        color: [132, 116, 86],
        model: Some("items/rifle_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:assault_helmet",
        name: "Assault helmet",
        short: "Aslt",
        grams: 2_900,
        color: [82, 86, 84],
        model: Some("items/assault_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
    Thing {
        id: "placeholder:mesh_mask",
        name: "Mesh mask",
        short: "Mesh",
        grams: 160,
        color: [70, 74, 78],
        model: Some("items/mesh_mask"),
        size: Size::new(2, 2),
        worn: Some(Worn::Mask),
        ..PLAIN
    },
    Thing {
        id: "placeholder:jaw_guard",
        name: "Jaw guard",
        short: "Jaw",
        grams: 420,
        color: [138, 115, 80],
        model: Some("items/jaw_guard"),
        size: Size::new(2, 2),
        worn: Some(Worn::Mask),
        ..PLAIN
    },
    Thing {
        id: "placeholder:skull_mask",
        name: "Skull mask",
        short: "Skul",
        grams: 760,
        color: [40, 42, 46],
        model: Some("items/skull_mask"),
        size: Size::new(2, 2),
        worn: Some(Worn::Mask),
        ..PLAIN
    },
    Thing {
        id: "placeholder:steel_mask",
        name: "Steel mask",
        short: "Steel",
        grams: 1_400,
        color: [98, 104, 108],
        model: Some("items/steel_mask"),
        size: Size::new(2, 2),
        worn: Some(Worn::Mask),
        ..PLAIN
    },
    Thing {
        id: "placeholder:familiar_face",
        name: "Familiar face",
        short: "Face",
        grams: 240,
        color: [199, 154, 126],
        model: Some("items/familiar_face"),
        size: Size::new(2, 2),
        worn: Some(Worn::Mask),
        ..PLAIN
    },
    Thing {
        id: "placeholder:drawn_face",
        name: "Drawn face",
        short: "Drwn",
        grams: 240,
        color: [16, 14, 20],
        model: Some("items/drawn_face"),
        size: Size::new(2, 2),
        worn: Some(Worn::Mask),
        ..PLAIN
    },
];
