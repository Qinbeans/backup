//! Lines across the land: ridges, ways and streams.

/// A place on the ground, in metres along x and z.
type Spot = [f32; 2];

fn between([ax, az]: Spot, [bx, bz]: Spot) -> f32 {
    ((ax - bx) * (ax - bx) + (az - bz) * (az - bz)).sqrt()
}

/// The nearest place on a line to a spot.
pub struct Near {
    /// How far away that is.
    pub away: f32,
    /// How far along the line, in metres, and how long the whole line is.
    pub along: f32,
    pub long: f32,
    /// Between which two of its points, and how far from the first to the second, from 0 to 1.
    pub part: usize,
    pub share: f32,
}

pub fn nearest(line: &[Spot], [x, z]: Spot) -> Near {
    let mut near = Near {
        away: f32::INFINITY,
        along: 0.0,
        long: 0.0,
        part: 0,
        share: 0.0,
    };
    for (part, ends) in line.windows(2).enumerate() {
        let ([ax, az], [bx, bz]) = (ends[0], ends[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let share = ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz);
        let share = share.clamp(0.0, 1.0);
        let away = between([ax + dx * share, az + dz * share], [x, z]);
        let long = between(ends[0], ends[1]);
        if away < near.away {
            near = Near {
                away,
                along: near.long + long * share,
                part,
                share,
                ..near
            };
        }
        near.long += long;
    }
    near
}

pub fn away(line: &[Spot], spot: Spot) -> f32 {
    nearest(line, spot).away
}
