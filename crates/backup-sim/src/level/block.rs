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
}

/// What something sounds like when stepped on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Concrete,
    Metal,
    Wood,
}

impl Block {
    /// Whether bodies cannot be where it is.
    pub fn is_solid(self) -> bool {
        self != Self::Air
    }

    /// Whether nothing that is fired gets through it.
    pub fn stops_shots(self) -> bool {
        self.is_solid()
    }

    /// Whether nobody can see through it.
    pub fn stops_sight(self) -> bool {
        self.is_solid()
    }

    pub fn surface(self) -> Surface {
        match self {
            Self::Air | Self::Concrete | Self::Floor => Surface::Concrete,
            Self::Rust | Self::SodiumLamp | Self::GreenLamp => Surface::Metal,
            Self::Crate => Surface::Wood,
        }
    }
}
