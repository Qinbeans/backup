use super::Tile;

/// What beam wants to know about a mesh, in the lists it wants it in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshArrays {
    pub vertices: Vec<f32>,
    pub texcoords: Vec<f32>,
    pub colors: Vec<u8>,
    /// How much the sky lights each corner, as the world's shader reads it. See [`Corner`]. Those
    /// left out at the end are not lit by it.
    pub skies: Vec<f32>,
    pub indices: Vec<u16>,
}

/// How a corner is lit: the colour of what always shines on it, and how much gets to it of what changes
/// with the time of the day, or 1 three times for none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub color: [u8; 3],
    pub sky: [f32; 3],
}

/// Whatever is as it is at any time.
impl From<[u8; 3]> for Corner {
    fn from(color: [u8; 3]) -> Self {
        Self { color, sky: NO_SKY }
    }
}

/// None at all.
pub const NO_SKY: [f32; 3] = [1.0; 3];

/// As many corners as 16 bits count.
const MOST: usize = 1 << 16;

impl MeshArrays {
    /// Whether there is no room for another tile.
    pub fn is_full(&self) -> bool {
        self.vertices.len() / 3 + 4 > MOST
    }

    fn lit(&mut self, Corner { color, sky }: Corner) {
        let [r, g, b] = color;
        self.colors.extend([r, g, b, 255]);
        self.skies.extend(sky);
    }

    /// Add a tile with its corners at `at`, in the order of [`Tile::corners`].
    ///
    /// # Panics
    /// If the mesh is full: 16 bits count 65,536 corners.
    pub fn push<M>(
        &mut self,
        tile: &Tile<M>,
        at: [[f32; 3]; 4],
        uv: [[f32; 2]; 4],
        colors: [impl Into<Corner>; 4],
    ) {
        let first = self.vertices.len() / 3;
        assert!(!self.is_full(), "too many tiles for one mesh, split it up");
        self.vertices.extend(at.as_flattened());
        self.texcoords.extend(uv.as_flattened());
        colors.into_iter().for_each(|one| self.lit(one.into()));
        // Cut along the diagonal that keeps a dark corner from bleeding across.
        let [a, b, c, d] = tile.openness;
        let order = if a + c >= b + d {
            [0, 1, 2, 0, 2, 3]
        } else {
            [1, 2, 3, 1, 3, 0]
        };
        self.indices.extend(order.map(|i| (first + i) as u16));
    }

    /// Add a triangle, anticlockwise seen from outside.
    ///
    /// # Panics
    /// If the mesh is full.
    pub fn triangle(
        &mut self,
        at: [[f32; 3]; 3],
        uv: [[f32; 2]; 3],
        colors: [impl Into<Corner>; 3],
    ) {
        let first = self.vertices.len() / 3;
        assert!(first + 3 <= 1 << 16, "too much for one mesh, split it up");
        self.vertices.extend(at.as_flattened());
        self.texcoords.extend(uv.as_flattened());
        colors.into_iter().for_each(|one| self.lit(one.into()));
        self.indices.extend([0, 1, 2].map(|i| (first + i) as u16));
    }

    /// Add a square of two triangles, anticlockwise seen from outside.
    ///
    /// # Panics
    /// If the mesh is full.
    pub fn square(&mut self, at: [[f32; 3]; 4], uv: [[f32; 2]; 4], colors: [impl Into<Corner>; 4]) {
        let first = self.vertices.len() / 3;
        assert!(!self.is_full(), "too much for one mesh, split it up");
        self.vertices.extend(at.as_flattened());
        self.texcoords.extend(uv.as_flattened());
        colors.into_iter().for_each(|one| self.lit(one.into()));
        let order = [0, 1, 2, 0, 2, 3];
        self.indices.extend(order.map(|i| (first + i) as u16));
    }

    /// The same model turned so that its right side faces +z, and its front +x.
    pub fn facing_sideways(mut self) -> Self {
        for at in self.vertices.chunks_exact_mut(3) {
            (at[0], at[2]) = (-at[2], at[0]);
        }
        self
    }

    /// Say how much light there already is in the colours of the last tile, from 0 to 2, so that
    /// what shines on it later goes by its paint. The world's shader reads it from the fourth part.
    pub fn lit_by(&mut self, light: [f32; 4]) {
        let first = self.colors.len().saturating_sub(16);
        for (color, light) in self.colors[first..].chunks_exact_mut(4).zip(light) {
            color[3] = ((0.5 + 0.22 * light.clamp(0.1, 2.0)) * 255.0) as u8;
        }
    }

    /// The same if its colours are all paint: the light of lamps on it goes where its texture would
    /// be, as it has none.
    pub fn painted(&mut self, lamps: [[u8; 3]; 4]) {
        self.lit_by([1.0; 4]);
        let first = self.texcoords.len().saturating_sub(8);
        for (at, light) in self.texcoords[first..].chunks_exact_mut(2).zip(lamps) {
            let [r, g, b] = light.map(f32::from);
            // As far as a number with a point counts without leaving any out.
            at[0] = 1.0 + r + g * 256.0 + b * 65536.0;
        }
    }

    /// Let the texture drift, as on water. The world's shader looks for this in the fourth part
    /// of the colours.
    pub fn flowing(mut self) -> Self {
        for color in self.colors.chunks_exact_mut(4) {
            color[3] = 0;
        }
        self
    }

    #[cfg(feature = "window")]
    pub fn upload(&self) -> anyhow::Result<beam::Mesh> {
        // The engine knows no other name for three more numbers. Without them the graphics card would
        // read whatever the mesh before had.
        let none = [NO_SKY].repeat(self.vertices.len() / 3 - self.skies.len() / 3);
        let skies = [&self.skies[..], none.as_flattened()].concat();
        Ok(beam::upload_mesh(&beam::MeshData {
            vertices: &self.vertices,
            indices: Some(&self.indices),
            normals: Some(&skies),
            texcoords: Some(&self.texcoords),
            colors: Some(&self.colors),
            dynamic: false,
        })?)
    }
}
