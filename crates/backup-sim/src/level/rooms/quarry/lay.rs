//! The plan of the quarry: where everything is, in metres along x (east) and z (south).

use super::Spot;

/// Where one starts: at the ends of the roads that lead away.
pub const GATES: [Spot; 3] = [[24.0, 40.0], [296.0, 60.0], [58.0, 294.0]];

/// How high the land around the pit is, and how high its bottom is, in blocks.
pub const RIM: i32 = 88;
pub const BOTTOM: i32 = 24;

/// The middle of the pit.
pub const PIT: Spot = [160.0, 156.0];
/// How far its edge is from there, and its foot, in metres. Both go in and out by so much, so many
/// times around, and the first of them begins so many degrees from the north.
pub const EDGE: f32 = 90.0;
pub const EDGE_VARIES: [(f32, u16, f32); 2] = [(9.0, 3, 20.0), (3.5, 5, 70.0)];
pub const FOOT: f32 = 37.0;
pub const FOOT_VARIES: [(f32, u16, f32); 1] = [(4.0, 3, 20.0)];

/// What was left standing in the middle: where, how far it goes around that at its foot, and how high it
/// is, in blocks.
pub const STUMP: Spot = [164.0, 150.0];
pub const STUMP_WIDE: f32 = 13.0;
pub const STUMP_HIGH: i32 = RIM - 14;

/// Two roads lead down, one from each side. Each goes around so many times, and the first begins so
/// many degrees from the north.
pub const TURNS: f32 = 1.25;
pub const BEGINS: f32 = 312.0;
/// Half as wide as they are, and as the ledge between two of them is, in metres.
pub const ROAD: f32 = 3.6;
pub const LEDGE: f32 = 1.5;

/// Where the rock has come down, in degrees from the north, and one gets from one road to the next: how
/// far from the middle of the pit that begins and ends, in metres.
pub const SCREES: [(f32, [f32; 2]); 9] = [
    (8.0, [26.0, 58.0]),
    (52.0, [54.0, 92.0]),
    (88.0, [26.0, 62.0]),
    (128.0, [56.0, 96.0]),
    (168.0, [30.0, 66.0]),
    (205.0, [58.0, 96.0]),
    (242.0, [26.0, 60.0]),
    (282.0, [52.0, 92.0]),
    (335.0, [48.0, 90.0]),
];
/// Half as wide as one is, in metres.
pub const SCREE: f32 = 5.0;

/// A place on the bottom from which one gets everywhere else.
pub const START: Spot = [150.0, 192.0];
/// Heaps of what nobody wanted: where, how far they go to each side, and how high they are, in metres.
/// Those on the bottom are stone that nobody fetched.
pub const HEAPS: [(Spot, f32, f32); 22] = [
    ([134.0, 160.0], 7.5, 4.0),
    ([190.0, 162.0], 8.0, 4.5),
    ([172.0, 124.0], 6.5, 3.5),
    ([174.0, 192.0], 5.0, 2.5),
    ([92.0, 40.0], 17.0, 8.0),
    ([196.0, 34.0], 19.0, 9.5),
    ([232.0, 62.0], 13.0, 6.0),
    ([284.0, 142.0], 19.0, 9.0),
    ([290.0, 196.0], 14.0, 7.0),
    ([266.0, 206.0], 9.0, 4.5),
    ([196.0, 288.0], 14.0, 7.0),
    ([120.0, 294.0], 14.0, 6.5),
    ([96.0, 262.0], 13.0, 6.5),
    ([28.0, 206.0], 16.0, 8.0),
    ([26.0, 112.0], 15.0, 7.5),
    ([30.0, 74.0], 9.0, 4.0),
    ([252.0, 98.0], 9.0, 4.5),
    ([152.0, 28.0], 9.0, 5.0),
    ([34.0, 146.0], 9.0, 4.5),
    ([74.0, 252.0], 8.0, 4.0),
    ([290.0, 100.0], 10.0, 5.0),
    ([26.0, 176.0], 8.0, 4.0),
];
/// Water stands there, and how far to each side.
pub const POND: (Spot, f32) = ([150.0, 128.0], 7.0);
/// Even ground for whatever stands on it, from corner to corner.
pub const YARDS: [[Spot; 2]; 7] = [
    // The house over the way up from the mines, and the office.
    [[118.0, 16.0], [138.0, 46.0]],
    [[42.0, 82.0], [60.0, 98.0]],
    // The store for what they blew it up with, the workshop, and where the conveyor ends.
    [[246.0, 16.0], [284.0, 44.0]],
    [[250.0, 226.0], [298.0, 270.0]],
    [[146.0, 240.0], [176.0, 266.0]],
    // The huts, and boxes of steel.
    [[16.0, 236.0], [46.0, 284.0]],
    [[206.0, 278.0], [240.0, 300.0]],
];

/// On the land around: from the gates to the roads down, and from one place to the next.
pub const WAYS: [&[Spot]; 4] = [
    &[[0.0, 38.0], [24.0, 40.0], [62.0, 60.0], [96.0, 98.0]],
    &[
        [320.0, 58.0],
        [296.0, 60.0],
        [278.0, 110.0],
        [262.0, 168.0],
        [244.0, 226.0],
        [222.0, 226.0],
    ],
    &[
        [58.0, 320.0],
        [58.0, 294.0],
        [52.0, 240.0],
        [50.0, 160.0],
        [62.0, 60.0],
    ],
    &[
        [58.0, 294.0],
        [150.0, 278.0],
        [222.0, 270.0],
        [244.0, 226.0],
    ],
];
/// Half as wide.
pub const WAY: f32 = 3.0;
