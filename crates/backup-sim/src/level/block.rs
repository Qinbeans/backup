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
}

impl Block {
    /// Whether bodies cannot be where it is.
    pub fn is_solid(self) -> bool {
        self != Self::Air
    }

    /// Whether nothing that is fired gets through it.
    pub fn stops_shots(self) -> bool {
        self.is_solid() && !self.has_holes()
    }

    /// Whether nobody can see through it.
    pub fn stops_sight(self) -> bool {
        self.is_solid() && !self.has_holes()
    }

    /// Whether there is more air in it than anything else.
    pub fn has_holes(self) -> bool {
        matches!(self, Self::Grating | Self::Rail)
    }

    pub fn surface(self) -> Surface {
        match self {
            Self::Air | Self::Concrete | Self::Floor => Surface::Concrete,
            Self::Rust
            | Self::SodiumLamp
            | Self::GreenLamp
            | Self::DyingLamp
            | Self::DeadLamp
            | Self::Machine
            | Self::Pipe
            | Self::Hazard => Surface::Metal,
            Self::Crate => Surface::Wood,
            Self::Grating | Self::Rail => Surface::Grating,
            Self::Tile => Surface::Tile,
            Self::WetFloor => Surface::Wet,
        }
    }
}
