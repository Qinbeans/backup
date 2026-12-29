//! The plan of the mountain: where everything is, in metres along x (east) and z (south).

use super::Spot;

/// Where one starts: at the ends of the road below, and behind the mountain.
pub const GATES: [Spot; 4] = [[16.0, 372.0], [384.0, 372.0], [24.0, 52.0], [376.0, 44.0]];

/// The mountain itself: a line along its tops, with how much higher they are than its foot.
pub const TOPS: [Spot; 7] = [
    [96.0, 224.0],
    [140.0, 198.0],
    [172.0, 188.0],
    [200.0, 170.0],
    [246.0, 150.0],
    [285.0, 130.0],
    [322.0, 108.0],
];
pub const HIGH: [f32; 7] = [22.0, 44.0, 56.0, 72.0, 47.0, 60.0, 26.0];
/// How far down from that line its foot is.
pub const WIDE: f32 = 142.0;

/// The way up from the station in the valley, over the station in the middle, the hut and the
/// shoulder to the top. On another one it goes over the bridge and the horn.
pub const TOP: Spot = [200.0, 170.0];
pub const SHOULDER: Spot = [140.0, 198.0];
pub const HORN: Spot = [285.0, 130.0];
pub const HUT: Spot = [122.0, 250.0];
pub const MIDDLE: Spot = [200.0, 252.0];
pub const VALLEY: Spot = [200.0, 334.0];
/// Behind the mountain: a place where wood was sawn.
pub const YARD: Spot = [150.0, 52.0];

/// A camp on the slope behind the mountain that Rick and his people of Solenya hold: see `camp.rs`.
pub const CAMP: Spot = [236.0, 92.0];

/// Where the pylons of the cable car stand. No cable hangs on them any more.
pub const PYLONS: [Spot; 3] = [[200.0, 304.0], [200.0, 273.0], [200.0, 218.0]];

/// Half as wide as a path is, and as the road below.
pub const PATH: f32 = 1.7;
pub const ROAD: f32 = 3.0;

pub const ROADS: [&[Spot]; 2] = [
    &[
        [0.0, 372.0],
        [90.0, 374.0],
        [150.0, 366.0],
        [250.0, 368.0],
        [320.0, 375.0],
        [400.0, 372.0],
    ],
    &[[200.0, 367.0], [200.0, 342.0]],
];

pub const PATHS: [&[Spot]; 11] = [
    // Up to the station in the middle.
    &[
        [200.0, 326.0],
        [172.0, 308.0],
        [224.0, 290.0],
        [178.0, 272.0],
        [196.0, 258.0],
    ],
    // To the hut, over the shoulder and to the top.
    &[
        [192.0, 250.0],
        [160.0, 238.0],
        [130.0, 256.0],
        [112.0, 256.0],
        [104.0, 230.0],
        [140.0, 198.0],
        [168.0, 204.0],
        [200.0, 176.0],
    ],
    // Over the bridge to the horn, and along the saddle.
    &[
        [208.0, 252.0],
        [238.0, 246.0],
        [259.0, 236.0],
        [281.0, 236.0],
        [304.0, 206.0],
        [272.0, 184.0],
        [306.0, 160.0],
        [285.0, 130.0],
        [246.0, 150.0],
        [222.0, 178.0],
        [204.0, 172.0],
    ],
    // From behind.
    &[
        [24.0, 52.0],
        [72.0, 84.0],
        [66.0, 130.0],
        [104.0, 150.0],
        [98.0, 182.0],
        [140.0, 198.0],
    ],
    &[
        [376.0, 44.0],
        [336.0, 66.0],
        [348.0, 104.0],
        [306.0, 100.0],
        [285.0, 130.0],
    ],
    &[
        [24.0, 52.0],
        [90.0, 40.0],
        [150.0, 52.0],
        [230.0, 36.0],
        [310.0, 50.0],
        [376.0, 44.0],
    ],
    &[
        [150.0, 52.0],
        [168.0, 84.0],
        [214.0, 96.0],
        [206.0, 126.0],
        [246.0, 150.0],
    ],
    // Through the camp, and up to it from the north.
    &[
        [214.0, 96.0],
        [226.0, 92.0],
        [246.0, 92.0],
        [272.0, 88.0],
        [306.0, 100.0],
    ],
    &[[230.0, 36.0], [246.0, 58.0], [236.0, 82.0]],
    // To the two mouths of the tunnel.
    &[[16.0, 372.0], [34.0, 300.0], [30.0, 235.0], [36.0, 196.0]],
    &[
        [384.0, 372.0],
        [372.0, 300.0],
        [366.0, 240.0],
        [346.0, 216.0],
        [318.0, 214.0],
    ],
];

/// The tunnel: how high its floor is, in blocks, the lines along which its two halves lie, and
/// where the hall is in which they meet.
pub const TUNNEL: i32 = 34;
pub const WEST: f32 = 196.0;
pub const EAST: f32 = 214.0;
pub const HALL: [Spot; 2] = [[196.0, 190.0], [212.0, 220.0]];
/// Half as wide as it is inside.
pub const BORE: f32 = 2.5;

/// What the water has cut into the slope, how deep it is there, and half as wide as its bed is.
pub const GORGE: [Spot; 5] = [
    [252.0, 206.0],
    [266.0, 222.0],
    [270.0, 236.0],
    [277.0, 262.0],
    [292.0, 292.0],
];
pub const DEEP: [f32; 5] = [0.0, 9.0, 11.0, 9.0, 0.0];
pub const BED: f32 = 3.0;
/// Where the bridge goes over it, from west to east.
pub const BRIDGE: [Spot; 2] = [[259.0, 236.0], [281.0, 236.0]];
