use backup_sim::level::{BLOCK_SIZE, Block, Cell};

use super::light::{GREEN, SODIUM};
use crate::render::textures::TEXELS_PER_METRE;

/// How a block looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Concrete,
    Floor,
    Rust,
    Crate,
    SodiumLamp,
    GreenLamp,
    DyingLamp,
    DeadLamp,
    Grating,
    Rail,
    Machine,
    Pipe,
    Tile,
    Hazard,
    WetFloor,
    Planks,
    Earth,
    Grass,
    Gravel,
    Water,
    Rock,
    Roof,
    Bark,
    /// Where a trunk was cut.
    Stump,
    Needles,
    Asphalt,
    RoadLine,
    Sand,
    Brick,
    Plaster,
    PoliceSign,
    GrocerySign,
    /// Voxels, whose colours are not from a picture.
    Painted,
    /// The windows of a car.
    Pane,
}

impl Material {
    /// The material of a block, or none for air and for what is drawn by [`super::outdoors`].
    pub fn of(block: Block) -> Option<Self> {
        Some(match block {
            Block::Air => return None,
            Block::Concrete => Self::Concrete,
            Block::Floor => Self::Floor,
            Block::Rust => Self::Rust,
            Block::Crate => Self::Crate,
            Block::SodiumLamp => Self::SodiumLamp,
            Block::GreenLamp => Self::GreenLamp,
            Block::DyingLamp => Self::DyingLamp,
            Block::DeadLamp => Self::DeadLamp,
            Block::Grating => Self::Grating,
            Block::Rail => Self::Rail,
            Block::Machine => Self::Machine,
            Block::Pipe => Self::Pipe,
            Block::Tile => Self::Tile,
            Block::Hazard => Self::Hazard,
            Block::WetFloor => Self::WetFloor,
            Block::Planks => Self::Planks,
            Block::Asphalt => Self::Asphalt,
            Block::RoadLine => Self::RoadLine,
            Block::Brick => Self::Brick,
            Block::Plaster => Self::Plaster,
            Block::PoliceSign => Self::PoliceSign,
            Block::GrocerySign => Self::GrocerySign,
            Block::Earth | Block::Grass | Block::Gravel | Block::Water | Block::Rock => {
                return None;
            }
            // One runs into the brink of the deep, but there is nothing to be seen.
            Block::Sand | Block::Lake | Block::Brink => return None,
            Block::Roof | Block::Bark | Block::Needles | Block::Fence => return None,
        })
    }

    /// Whether one sees what is behind it.
    pub fn has_holes(self) -> bool {
        matches!(self, Self::Grating | Self::Rail)
    }

    /// The name of its texture. Where the land is dry, the ground and what grows there have others.
    pub fn texture(self, is_dry: bool) -> Option<&'static str> {
        Some(match self {
            Self::Earth if is_dry => "dry_earth",
            Self::Grass if is_dry => "dry_grass",
            Self::Gravel if is_dry => "dry_gravel",
            Self::Rock if is_dry => "dry_rock",
            Self::Sand if is_dry => "dry_sand",
            Self::Plaster if is_dry => "dry_plaster",
            Self::Needles if is_dry => "dry_needles",
            Self::Concrete => "concrete",
            Self::Floor => "floor",
            Self::Rust => "rust",
            Self::Crate => "crate",
            Self::SodiumLamp | Self::GreenLamp | Self::DyingLamp => "lamp",
            Self::DeadLamp => "dead_lamp",
            Self::Grating => "grating",
            Self::Rail => "rail",
            Self::Machine => "machine",
            Self::Pipe => "pipe",
            Self::Tile => "tile",
            Self::Hazard => "hazard",
            Self::WetFloor => "wet_floor",
            Self::Planks => "planks",
            Self::Earth => "earth",
            Self::Grass => "grass",
            Self::Gravel => "gravel",
            Self::Water => "water",
            Self::Rock => "rock",
            Self::Roof => "roof",
            Self::Bark => "bark",
            Self::Stump => "stump",
            Self::Needles => "needles",
            Self::Asphalt => "asphalt",
            Self::RoadLine => "road_line",
            Self::Sand => "sand",
            Self::Brick => "brick",
            Self::Plaster => "plaster",
            Self::PoliceSign => "police_sign",
            Self::GrocerySign => "grocery_sign",
            Self::Painted | Self::Pane => return None,
        })
    }

    /// The edge of its texture, in texels.
    pub fn texels(self) -> f32 {
        match self {
            Self::Crate
            | Self::Grating
            | Self::Rail
            | Self::Hazard
            | Self::Bark
            | Self::Needles
            | Self::Roof => 32.0,
            Self::SodiumLamp | Self::GreenLamp | Self::DyingLamp | Self::DeadLamp | Self::Stump => {
                16.0
            }
            // One sign is 4 m wide, and there are four above each other in the picture.
            Self::PoliceSign | Self::GrocerySign => 128.0,
            _ => 64.0,
        }
    }

    /// The colour of something that shines by itself.
    pub fn glow(self) -> Option<[u8; 3]> {
        let color = match self {
            Self::SodiumLamp | Self::DyingLamp => SODIUM,
            Self::GreenLamp => GREEN,
            _ => return None,
        };
        Some(color.map(super::light::to_color))
    }

    /// Where on the texture a point of a face is. Textures lie across the whole world,
    /// starting on top of the lowest layer of blocks, which is the floor.
    pub fn texcoord(self, [x, y, z]: [f32; 3], normal: Cell) -> [f32; 2] {
        let up = BLOCK_SIZE - y;
        // Seen from its front, every wall's texture runs to the right.
        let [u, v] = match normal {
            [1, _, _] => [-z, up],
            [-1, _, _] => [z, up],
            [_, _, 1] => [x, up],
            [_, _, -1] => [-x, up],
            _ => [x, z],
        };
        [u, v].map(|metres| metres * TEXELS_PER_METRE / self.texels())
    }
}
