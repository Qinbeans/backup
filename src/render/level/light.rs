//! Light worked out once, at the corners of tiles, as the PS1 did.

use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::utils::vec3::Vec3;

/// Light has no upper end, but textures at most double in brightness.
pub const SODIUM: [f32; 3] = [2.0, 1.25, 0.5];
pub const GREEN: [f32; 3] = [0.75, 1.7, 0.95];

const AMBIENT: [f32; 3] = [0.12, 0.155, 0.135];
/// The distance at which a lamp has half its strength, in metres.
const HALF: f32 = 2.2;

struct Lamp {
    position: Vec3,
    color: [f32; 3],
}

/// All the lamps in a level.
pub struct Lights(Vec<Lamp>);

impl Lights {
    pub fn of(level: &Level) -> Self {
        let lamps = level.blocks().filter_map(|([x, y, z], block)| {
            let color = match block {
                Block::SodiumLamp => SODIUM,
                Block::GreenLamp => GREEN,
                _ => return None,
            };
            let middle = Vec3::new(x as f32 + 0.5, y as f32 - 0.5, z as f32 + 0.5);
            Some(Lamp {
                position: middle * BLOCK_SIZE,
                // Lamps are two blocks long.
                color: color.map(|channel| channel / 2.0),
            })
        });
        Self(lamps.collect())
    }

    /// The light on a surface at `point`. Lamps shine through walls, for now.
    pub fn at(&self, point: Vec3, normal: Vec3) -> [f32; 3] {
        self.0.iter().fold(AMBIENT, |sum, lamp| {
            let towards = lamp.position - point;
            let distance = towards.length();
            // Some light gets around, so what faces away is not flat black.
            let facing = towards.normalized().dot(normal).max(0.0) * 0.85 + 0.15;
            let strength = facing / (1.0 + (distance / HALF) * (distance / HALF));
            std::array::from_fn(|i| sum[i] + lamp.color[i] * strength * 1.3)
        })
    }
}

/// A brightness as a vertex colour, where 1.0 is half of the range.
pub fn to_color(brightness: f32) -> u8 {
    (brightness * 127.5).round().clamp(0.0, 255.0) as u8
}
