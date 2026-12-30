//! What the traders' cameras froze on, 26 by 24 voxels each. None of them quite shows a face.

use crate::render::voxel::boxes::{Part, Shade};

const WALL: Shade = [46, 50, 48];
const LIT_WALL: Shade = [84, 88, 78];
const BLACK: Shade = [4, 4, 5];
const SKIN: Shade = [128, 96, 76];
const WHITE: Shade = [255, 255, 255];
const LINEN: Shade = [170, 176, 172];
const RED: Shade = [190, 30, 24];
const SCARF: Shade = [156, 36, 44];

pub const SIZE: [i32; 2] = [26, 24];

/// She stands behind her lamp.
const NURSE: &[Part] = &[
    ([0, 0, 0], [26, 24, 1], WALL),
    ([4, 0, 1], [22, 7, 3], LINEN),
    ([9, 6, 1], [17, 19, 3], SKIN),
    ([8, 17, 1], [18, 21, 4], LINEN),
    ([12, 18, 4], [14, 21, 5], RED),
    ([11, 19, 4], [15, 20, 5], RED),
    ([7, 8, 5], [18, 16, 6], WHITE),
    ([9, 6, 5], [16, 18, 6], WHITE),
];
/// All shadow below the helmet.
const FOREMAN: &[Part] = &[
    ([0, 0, 0], [26, 24, 1], LIT_WALL),
    ([19, 0, 1], [23, 24, 2], WALL),
    ([2, 0, 2], [23, 8, 4], [150, 84, 20]),
    ([6, 0, 4], [8, 8, 5], LINEN),
    ([17, 0, 4], [19, 8, 5], LINEN),
    ([8, 7, 2], [17, 17, 4], BLACK),
    ([7, 16, 2], [18, 21, 5], [220, 150, 30]),
    ([5, 15, 2], [20, 17, 6], [190, 120, 24]),
    ([14, 9, 4], [18, 10, 5], LINEN),
    ([18, 9, 4], [19, 10, 5], RED),
];
/// A flowered headscarf in front of the carpet, and a glass of tea where one would see her.
const BABUSHKA: &[Part] = &[
    ([0, 0, 0], [26, 24, 1], WALL),
    ([1, 6, 1], [25, 23, 2], [92, 30, 26]),
    ([3, 8, 2], [23, 21, 3], [58, 22, 24]),
    ([2, 0, 3], [24, 7, 5], [62, 58, 72]),
    ([7, 5, 3], [19, 21, 5], SCARF),
    ([8, 20, 3], [18, 22, 5], SCARF),
    ([9, 8, 5], [17, 15, 6], SKIN),
    ([8, 14, 5], [18, 18, 7], SCARF),
    ([9, 19, 5], [11, 21, 6], LINEN),
    ([14, 18, 5], [16, 20, 6], [220, 170, 60]),
    ([12, 15, 7], [14, 17, 8], LINEN),
    ([10, 3, 7], [16, 8, 9], [170, 130, 60]),
    ([16, 4, 7], [18, 7, 8], [170, 130, 60]),
    ([11, 8, 7], [15, 12, 9], [170, 78, 22]),
];
/// A hood, and something that glints in it.
const MAGPIE: &[Part] = &[
    ([0, 0, 0], [26, 24, 1], WALL),
    ([0, 14, 1], [6, 24, 2], LIT_WALL),
    ([3, 0, 2], [25, 9, 4], [40, 44, 66]),
    ([7, 6, 2], [21, 20, 4], [48, 52, 78]),
    ([9, 20, 2], [19, 22, 4], [48, 52, 78]),
    ([10, 8, 4], [18, 18, 5], BLACK),
    ([11, 13, 5], [13, 15, 6], [150, 220, 210]),
    ([15, 13, 5], [17, 15, 6], [90, 140, 130]),
];
/// Whoever set up this camera only cares for the paperwork.
const ACTUARY: &[Part] = &[
    ([0, 0, 0], [26, 24, 1], LIT_WALL),
    ([2, 3, 2], [24, 18, 4], [50, 48, 58]),
    ([10, 3, 4], [16, 19, 5], LINEN),
    ([12, 5, 5], [14, 18, 6], RED),
    ([9, 19, 2], [17, 24, 4], SKIN),
    ([0, 0, 5], [26, 4, 8], [70, 48, 30]),
    ([4, 4, 5], [12, 6, 7], LINEN),
];

/// For a trader whose camera shows nothing.
const NOBODY: &[Part] = &[
    ([0, 0, 0], [26, 24, 1], WALL),
    ([9, 9, 1], [17, 18, 3], BLACK),
    ([5, 0, 1], [21, 8, 3], BLACK),
];

/// What the camera of the trader of that id froze on.
pub fn of(id: &str) -> &'static [Part] {
    match id {
        "night_nurse" => NURSE,
        "foreman" => FOREMAN,
        "babushka" => BABUSHKA,
        "magpie" => MAGPIE,
        "actuary" => ACTUARY,
        _ => NOBODY,
    }
}
