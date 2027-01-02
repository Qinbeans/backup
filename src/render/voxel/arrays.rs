#[cfg(feature = "window")]
use std::borrow::Cow;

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

    /// The same picture with fewer corners: those that are alike in everything are there once. Mostly
    /// that is what tiles beside each other share.
    pub fn joined(mut self) -> Self {
        /// Nobody has this place yet.
        const FREE: u32 = u32::MAX;
        let count = self.vertices.len() / 3;
        self.skies.resize(count * 3, 1.0);
        let places = (count * 2).next_power_of_two();
        let mut known = vec![FREE; places];
        let mut new = Vec::with_capacity(count);
        let mut kept = 0;
        for i in 0..count {
            let corner = self.corner(i);
            let mut place = corner.iter().fold(0u64, |mixed, part| {
                (mixed.rotate_left(5) ^ u64::from(*part)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            });
            place ^= place >> 32;
            // One of the next places is free, as only half of them can be taken.
            let one = loop {
                let known = &mut known[place as usize & (places - 1)];
                if *known == FREE {
                    *known = kept as u32;
                    break kept;
                }
                if self.corner(*known as usize) == corner {
                    break *known as usize;
                }
                place += 1;
            };
            if one == kept {
                self.vertices.copy_within(i * 3..i * 3 + 3, kept * 3);
                self.texcoords.copy_within(i * 2..i * 2 + 2, kept * 2);
                self.colors.copy_within(i * 4..i * 4 + 4, kept * 4);
                self.skies.copy_within(i * 3..i * 3 + 3, kept * 3);
                kept += 1;
            }
            new.push(one as u16);
        }
        self.vertices.truncate(kept * 3);
        self.texcoords.truncate(kept * 2);
        self.colors.truncate(kept * 4);
        self.skies.truncate(kept * 3);
        for index in &mut self.indices {
            *index = new[usize::from(*index)];
        }
        self
    }

    /// All there is to one corner.
    fn corner(&self, i: usize) -> [u32; 9] {
        let at = |n: usize| self.vertices[i * 3 + n].to_bits();
        let uv = |n: usize| self.texcoords[i * 2 + n].to_bits();
        let sky = |n: usize| self.skies[i * 3 + n].to_bits();
        let color = |n: usize| self.colors[i * 4 + n];
        let color = u32::from_le_bytes([color(0), color(1), color(2), color(3)]);
        [
            at(0),
            at(1),
            at(2),
            uv(0),
            uv(1),
            color,
            sky(0),
            sky(1),
            sky(2),
        ]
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
        let mut skies = Cow::Borrowed(&self.skies[..]);
        if skies.len() < self.vertices.len() {
            skies.to_mut().resize(self.vertices.len(), 1.0);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor of so many tiles, each with corners of its own.
    fn floor(wide: i32, long: i32, shade: impl Fn(i32, i32) -> [u8; 3]) -> MeshArrays {
        let mut arrays = MeshArrays::default();
        for (x, z) in (0..long).flat_map(|z| (0..wide).map(move |x| (x, z))) {
            let at = [[x, z], [x, z + 1], [x + 1, z + 1], [x + 1, z]];
            let corners = at.map(|[x, z]| [x as f32, 0.0, z as f32]);
            let uv = at.map(|[x, z]| [x as f32, z as f32]);
            arrays.square(corners, uv, [shade(x, z); 4]);
        }
        arrays
    }

    /// Everything about each corner of each triangle, one after the other.
    fn drawn(arrays: &MeshArrays) -> Vec<[u32; 9]> {
        let all = arrays.indices.iter();
        all.map(|i| arrays.corner(usize::from(*i))).collect()
    }

    #[test]
    fn joined_tiles_share_corners_and_look_the_same() {
        let plain = floor(20, 10, |_, _| [90; 3]);
        let joined = plain.clone().joined();
        assert_eq!(plain.vertices.len() / 3, 800);
        assert_eq!(joined.vertices.len() / 3, 21 * 11);
        assert_eq!(drawn(&joined), drawn(&plain));
        assert_eq!(joined.clone().joined(), joined);
    }

    #[test]
    fn corners_that_differ_in_anything_are_not_joined() {
        let checked = floor(8, 8, |x, z| [if (x + z) % 2 == 0 { 90 } else { 91 }; 3]);
        let joined = checked.clone().joined();
        assert_eq!(drawn(&joined), drawn(&checked));
        // Those across from each other have the same colour.
        assert!(joined.vertices.len() < checked.vertices.len());
        assert!(joined.vertices.len() / 3 > 9 * 9);
        let nothing = MeshArrays::default().joined();
        assert_eq!(nothing, MeshArrays::default());
    }

    /// Whoever leaves the sky out means that there is none.
    #[test]
    fn a_corner_without_a_sky_is_like_one_with_none() {
        let mut short = floor(3, 1, |_, _| [90; 3]);
        short.skies.truncate(12);
        assert_eq!(short.joined(), floor(3, 1, |_, _| [90; 3]).joined());
    }
}
