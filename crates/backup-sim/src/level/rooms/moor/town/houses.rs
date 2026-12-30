//! The houses of the town. No two of them are alike.

use crate::level::Block;
use crate::level::rooms::site::Site;

#[derive(Clone, Copy)]
enum Side {
    North,
    South,
    West,
    East,
}
use Side::{East, North, South, West};

/// What is above the rooms: a roof that slopes to the north and the south, or what a fire left.
#[derive(Clone, Copy, PartialEq)]
enum Roof {
    Whole,
    Burnt,
}

pub struct House {
    /// Its first block along x and z, from the middle of the town.
    pub at: [i32; 2],
    pub size: [i32; 2],
    block: Block,
    storeys: i32,
    roof: Roof,
    /// Each on a side, so many blocks along it.
    doors: &'static [(Side, i32)],
    windows: &'static [(Side, i32)],
    /// Where the wall between its rooms is along x, and where the door in it is along z.
    parted: (i32, i32),
}

const HIGH: i32 = 5;
const STOREY: i32 = HIGH + 1;

pub const HOUSES: [House; 6] = [
    // North of the grocery, beside the road in.
    House {
        at: [12, -68],
        size: [22, 18],
        block: Block::Planks,
        storeys: 1,
        roof: Roof::Whole,
        doors: &[(West, 7), (North, 15)],
        windows: &[(West, 2), (West, 13), (South, 4), (South, 16), (East, 8)],
        parted: (12, 3),
    },
    // Along the street to the east.
    House {
        at: [12, 13],
        size: [20, 18],
        block: Block::Plaster,
        storeys: 2,
        roof: Roof::Whole,
        doors: &[(North, 4), (South, 14)],
        windows: &[(North, 10), (North, 15), (South, 4), (West, 11), (East, 8)],
        parted: (9, 12),
    },
    House {
        at: [41, 12],
        size: [19, 16],
        block: Block::Brick,
        storeys: 1,
        roof: Roof::Burnt,
        doors: &[(North, 8), (West, 9)],
        windows: &[(North, 2), (North, 14), (South, 8), (East, 6)],
        parted: (11, 9),
    },
    // Along the street to the west.
    House {
        at: [-34, 13],
        size: [22, 16],
        block: Block::Brick,
        storeys: 1,
        roof: Roof::Whole,
        doors: &[(North, 14), (West, 9), (South, 4)],
        windows: &[(North, 3), (North, 9), (East, 6), (South, 15)],
        parted: (11, 2),
    },
    House {
        at: [-65, 14],
        size: [20, 18],
        block: Block::Planks,
        storeys: 2,
        roof: Roof::Whole,
        doors: &[(North, 14), (East, 11)],
        windows: &[(North, 3), (North, 9), (West, 7), (South, 5), (South, 14)],
        parted: (10, 12),
    },
    // Along the street to the south.
    House {
        at: [-30, 42],
        size: [22, 18],
        block: Block::Plaster,
        storeys: 1,
        roof: Roof::Whole,
        doors: &[(East, 7), (North, 5)],
        windows: &[(East, 13), (North, 14), (South, 6), (South, 15), (West, 8)],
        parted: (12, 12),
    },
];

impl House {
    pub fn build(&self, site: &mut Site) {
        let [wide, deep] = self.size;
        site.fill([0, -1, 0], [wide, 1, deep], Block::Planks);
        for storey in 0..self.storeys {
            self.storey(site, storey * STOREY);
        }
        if self.storeys > 1 {
            // Up along the wall between the rooms.
            let x = self.parted.0 + 1;
            site.stairs([x, 0, 10], [3, STOREY], Block::Planks);
            site.fill([x, HIGH, 6], [3, 1, 6], Block::Air);
            site.fill([x + 3, STOREY, 6], [1, 2, 7], Block::Rail);
        }
        match self.roof {
            Roof::Whole => self.roof(site, self.storeys * STOREY - 1),
            Roof::Burnt => self.burn(site),
        }
        self.furnish(site);
    }

    fn storey(&self, site: &mut Site, y: i32) {
        let ([wide, deep], (parted, door)) = (self.size, self.parted);
        site.walls([0, y, 0], [wide, HIGH, deep], self.block);
        site.fill([0, y + HIGH, 0], [wide, 1, deep], Block::Planks);
        site.fill([parted, y, 1], [1, HIGH, deep - 2], Block::Planks);
        site.door([parted, y, door], [1, 3]);
        let on = |side: Side, along: i32, long: i32| match side {
            North => ([along, y, 0], [long, 1]),
            South => ([along, y, deep - 1], [long, 1]),
            West => ([0, y, along], [1, long]),
            East => ([wide - 1, y, along], [1, long]),
        };
        for (side, along) in self.windows {
            let (from, size) = on(*side, *along, 3);
            site.window(from, size);
        }
        for (side, along) in self.doors {
            let (from, size) = on(*side, *along, 3);
            match y {
                0 => site.door(from, size),
                _ => site.window(from, size),
            }
        }
    }

    fn roof(&self, site: &mut Site, y: i32) {
        let [wide, deep] = self.size;
        for up in 0..deep / 2 + 1 {
            let (front, back) = (up - 1, deep + 1 - up);
            let long = back - front;
            site.fill([0, y + up, front + 1], [wide, 1, long - 2], self.block);
            for z in [front, back - 1] {
                site.fill([0, y + up, z], [wide, 1, 1], Block::Roof);
            }
        }
        // The chimney.
        let top = y + deep / 2 + 3;
        site.fill(
            [wide - 5, y + 2, deep / 2 + 1],
            [2, top - y - 2, 2],
            Block::Brick,
        );
    }

    /// Without a roof, and the walls are lower with every step to the east.
    fn burn(&self, site: &mut Site) {
        let [wide, deep] = self.size;
        site.fill([1, HIGH, 1], [wide - 2, 1, deep - 2], Block::Air);
        for (from, high) in [(8, 4), (12, 3), (15, 2), (17, 1)] {
            let size = [wide - from, STOREY - high, deep];
            site.fill([from, high, 0], size, Block::Air);
        }
        for (x, z, long) in [(3, 5, 6), (6, 10, 4)] {
            site.fill([x, 0, z], [long, 1, 1], Block::Planks);
        }
    }

    fn furnish(&self, site: &mut Site) {
        let [wide, deep] = self.size;
        let parted = self.parted.0;
        // A table in one room, and a bed and a cupboard in the other.
        let table = [parted / 2 - 1, 0, deep / 2 - 1];
        site.fill(table, [3, 2, 2], Block::Planks);
        site.fill([wide - 4, 0, deep - 5], [3, 1, 4], Block::Planks);
        site.fill([parted - 2, 0, deep - 3], [2, 4, 2], Block::Crate);
        for storey in 1..self.storeys {
            let y = storey * STOREY;
            site.fill([1, y, 1], [3, 1, 4], Block::Planks);
            site.fill([wide - 3, y, deep - 3], [2, 2, 2], Block::Crate);
        }
        let lamp = [parted / 2, HIGH - 1, deep / 2];
        if self.roof == Roof::Whole {
            site.fill(lamp, [1, 1, 1], Block::DeadLamp);
        }
    }
}
