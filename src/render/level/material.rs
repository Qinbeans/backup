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
}

impl Material {
    pub const ALL: [Self; 6] = [
        Self::Concrete,
        Self::Floor,
        Self::Rust,
        Self::Crate,
        Self::SodiumLamp,
        Self::GreenLamp,
    ];

    /// The material of a block, or none for air.
    pub fn of(block: Block) -> Option<Self> {
        Some(match block {
            Block::Air => return None,
            Block::Concrete => Self::Concrete,
            Block::Floor => Self::Floor,
            Block::Rust => Self::Rust,
            Block::Crate => Self::Crate,
            Block::SodiumLamp => Self::SodiumLamp,
            Block::GreenLamp => Self::GreenLamp,
        })
    }

    pub fn texture(self) -> &'static str {
        match self {
            Self::Concrete => "concrete",
            Self::Floor => "floor",
            Self::Rust => "rust",
            Self::Crate => "crate",
            Self::SodiumLamp | Self::GreenLamp => "lamp",
        }
    }

    /// The edge of its texture, in texels.
    fn texels(self) -> f32 {
        match self {
            Self::Concrete | Self::Floor | Self::Rust => 64.0,
            Self::Crate => 32.0,
            Self::SodiumLamp | Self::GreenLamp => 16.0,
        }
    }

    /// The colour of something that shines by itself.
    pub fn glow(self) -> Option<[u8; 3]> {
        let color = match self {
            Self::SodiumLamp => SODIUM,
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
