use crate::wire::wire;

/// What fills one cell of a level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Block {
    #[default]
    Air,
    Concrete,
    Floor,
    /// Rusted steel panels.
    Rust,
    Crate,
    /// An orange sodium lamp.
    SodiumLamp,
    /// A sick green one.
    GreenLamp,
    /// An orange one that only comes on now and then.
    DyingLamp,
    DeadLamp,
    /// The floor of a catwalk, and what keeps one from falling off it. Shots and light go
    /// through both.
    Grating,
    Rail,
    /// Green enamel, on pumps and lockers.
    Machine,
    Pipe,
    Tile,
    /// Yellow and black stripes.
    Hazard,
    /// Concrete under a little water.
    WetFloor,
    /// The forest floor.
    Earth,
    Grass,
    Gravel,
    /// The bed of a shallow stream.
    Water,
    Rock,
    /// What trees are made of, standing or not.
    Bark,
    Needles,
    /// Sawn boards.
    Planks,
    /// Shingles.
    Roof,
    /// Two rails between posts.
    Fence,
    /// The surface of a road, without and with the line down its middle.
    Asphalt,
    RoadLine,
    Sand,
    /// Deep water, up to its surface. Nobody gets in.
    Lake,
    Brick,
    /// Painted walls of rooms and houses.
    Plaster,
    /// What is written over the doors of a town, 4 m wide and a metre high.
    PoliceSign,
    GrocerySign,
    /// Nothing that can be seen, where nobody goes: over deep water, and over a cliff. Shots, light
    /// and sight pass.
    Brink,
}

/// What something sounds like when stepped on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Concrete,
    Metal,
    Wood,
    Grating,
    Tile,
    Wet,
    Earth,
    Grass,
    Gravel,
    Water,
}

impl Block {
    /// Whether bodies cannot be where it is.
    pub fn is_solid(self) -> bool {
        self != Self::Air
    }

    /// Whether nothing that is fired gets through it.
    pub fn stops_shots(self) -> bool {
        self.is_solid() && !self.has_holes() && !matches!(self, Self::Fence | Self::Brink)
    }

    /// Whether nobody can see through it.
    pub fn stops_sight(self) -> bool {
        self.stops_shots()
    }

    /// Whether it only keeps bodies out of a tree, which is not as wide as its blocks.
    pub fn is_tree(self) -> bool {
        matches!(self, Self::Bark | Self::Needles)
    }

    /// Whether there is more air in it than anything else.
    pub fn has_holes(self) -> bool {
        matches!(self, Self::Grating | Self::Rail)
    }

    /// Whether it is a part of the ground outdoors, or a roof. Where that is one block higher
    /// beside it, there is a slope and no step to be seen.
    pub fn is_sloped(self) -> bool {
        matches!(
            self,
            Self::Earth
                | Self::Grass
                | Self::Gravel
                | Self::Water
                | Self::Rock
                | Self::Roof
                | Self::Sand
                | Self::Lake
        )
    }

    pub fn surface(self) -> Surface {
        match self {
            Self::Air
            | Self::Concrete
            | Self::Floor
            | Self::Rock
            | Self::Asphalt
            | Self::RoadLine
            | Self::Brick
            | Self::Plaster
            | Self::Brink => Surface::Concrete,
            Self::Rust
            | Self::SodiumLamp
            | Self::GreenLamp
            | Self::DyingLamp
            | Self::DeadLamp
            | Self::Machine
            | Self::Pipe
            | Self::Hazard
            | Self::PoliceSign
            | Self::GrocerySign => Surface::Metal,
            Self::Crate | Self::Bark | Self::Planks | Self::Roof | Self::Fence => Surface::Wood,
            Self::Grating | Self::Rail => Surface::Grating,
            Self::Tile => Surface::Tile,
            Self::WetFloor => Surface::Wet,
            Self::Earth | Self::Needles | Self::Sand => Surface::Earth,
            Self::Grass => Surface::Grass,
            Self::Gravel => Surface::Gravel,
            Self::Water | Self::Lake => Surface::Water,
        }
    }

    /// Whether it is a part of a lamp that is always on.
    pub fn shines(self) -> bool {
        matches!(self, Self::SodiumLamp | Self::GreenLamp)
    }
}

wire!(
    enum Block {
        Air,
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
        Earth,
        Grass,
        Gravel,
        Water,
        Rock,
        Bark,
        Needles,
        Planks,
        Roof,
        Fence,
        Asphalt,
        RoadLine,
        Sand,
        Lake,
        Brick,
        Plaster,
        PoliceSign,
        GrocerySign,
        Brink,
    }
);
wire!(
    enum Surface {
        Concrete,
        Metal,
        Wood,
        Grating,
        Tile,
        Wet,
        Earth,
        Grass,
        Gravel,
        Water,
    }
);
