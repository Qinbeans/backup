use super::{MeshArrays, Tile};

/// The edge of the texture that is laid over them, in texels.
const TEXELS: f32 = 32.0;

pub type Shade = [u8; 3];

/// A mesh with its shading in the colours. Lamps do not reach these models, so their sides
/// are told apart by a fixed shade. `centre`, in voxels, ends up at the origin.
pub fn shaded(
    tiles: impl IntoIterator<Item = Tile<Shade>>,
    voxel: f32,
    centre: [f32; 3],
) -> MeshArrays {
    let mut arrays = MeshArrays::default();
    for tile in tiles {
        let side = match tile.normal {
            [_, 1, _] => 1.25,
            [_, _, 1] => 0.95,
            [-1, _, _] => 0.8,
            [_, -1, _] => 0.45,
            _ => 0.65,
        };
        let colors = tile.openness.map(|open| {
            let light = side * (0.7 + 0.1 * f32::from(open));
            tile.material
                .map(|channel| (f32::from(channel) * light).min(255.0) as u8)
        });
        let flat = tile.normal.map(|n| n == 0);
        let uv = tile.corners.map(|corner| {
            let mut along = (0..3)
                .filter(|&i| flat[i])
                .map(|i| corner[i] as f32 / TEXELS);
            [(); 2].map(|()| along.next().unwrap_or(0.0))
        });
        let corners = tile
            .corners
            .map(|corner| std::array::from_fn(|i| (corner[i] as f32 - centre[i]) * voxel));
        arrays.push(&tile, corners, uv, colors);
    }
    arrays.joined()
}
