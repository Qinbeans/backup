//! Turning things in space, one turn after another.

use backup_sim::utils::vec3::Vec3;

/// Which way something is turned, as the rows of a matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation([Vec3; 3]);

impl Rotation {
    pub const NONE: Self = Self([
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ]);

    /// By this many degrees around x (0), y (1) or z (2), anticlockwise when the axis points
    /// at you.
    pub fn about(axis: usize, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut turned = Self::NONE;
        (turned.0[u][u], turned.0[u][v]) = (cos, -sin);
        (turned.0[v][u], turned.0[v][v]) = (sin, cos);
        turned
    }

    /// What has these three axes afterwards. They stand at right angles to each other, and are one long.
    pub fn of_axes(axes: [Vec3; 3]) -> Self {
        Self(axes).back()
    }

    /// This, and after it another.
    pub fn then(self, after: Self) -> Self {
        let column = |i: usize| Vec3::new(self.0[0][i], self.0[1][i], self.0[2][i]);
        let columns = [column(0), column(1), column(2)];
        Self(after.0.map(|row| {
            let [x, y, z] = columns.map(|column| row.dot(column));
            Vec3::new(x, y, z)
        }))
    }

    pub fn turn(self, at: Vec3) -> Vec3 {
        let [x, y, z] = self.0.map(|row| row.dot(at));
        Vec3::new(x, y, z)
    }

    /// The other way round.
    pub fn back(self) -> Self {
        let [a, b, c] = self.0;
        Self([
            Vec3::new(a.x, b.x, c.x),
            Vec3::new(a.y, b.y, c.y),
            Vec3::new(a.z, b.z, c.z),
        ])
    }

    /// All of it as one turn: along its axis, and as long as it has degrees, up to 180.
    pub fn as_one(self) -> Vec3 {
        let [a, b, c] = self.0;
        let axis = Vec3::new(c.y - b.z, a.z - c.x, b.x - a.y);
        let (sin, cos) = (axis.length() / 2.0, (a.x + b.y + c.z - 1.0) / 2.0);
        let degrees = sin.atan2(cos).to_degrees();
        if sin > 1e-4 {
            return axis * (degrees / (sin * 2.0));
        }
        if cos > 0.0 {
            return Vec3::ZERO;
        }
        // Half a turn: the longest column of what is left has the axis in it.
        let columns = [
            Vec3::new(a.x + 1.0, b.x, c.x),
            Vec3::new(a.y, b.y + 1.0, c.y),
            Vec3::new(a.z, b.z, c.z + 1.0),
        ];
        let longest = columns
            .into_iter()
            .max_by(|a, b| a.length().total_cmp(&b.length()));
        longest.map_or(Vec3::ZERO, |axis| axis.normalized() * 180.0)
    }

    /// The opposite of [`Self::as_one`].
    pub fn of_one(turn: Vec3) -> Self {
        let degrees = turn.length();
        if degrees < 1e-6 {
            return Self::NONE;
        }
        let Vec3 { x, y, z } = turn * (1.0 / degrees);
        let (sin, cos) = degrees.to_radians().sin_cos();
        let rest = 1.0 - cos;
        Self([
            Vec3::new(
                cos + x * x * rest,
                x * y * rest - z * sin,
                x * z * rest + y * sin,
            ),
            Vec3::new(
                y * x * rest + z * sin,
                cos + y * y * rest,
                y * z * rest - x * sin,
            ),
            Vec3::new(
                z * x * rest - y * sin,
                z * y * rest + x * sin,
                cos + z * z * rest,
            ),
        ])
    }

    /// The same in degrees around x, then y, then z, which is how beam wants it.
    pub fn euler(self) -> [f32; 3] {
        let [first, second, third] = self.0;
        let y = (-third[0]).clamp(-1.0, 1.0).asin();
        let (x, z) = if third[0].abs() < 0.9999 {
            (third[1].atan2(third[2]), second[0].atan2(first[0]))
        } else {
            // Turned a quarter around y, x and z are the same axis.
            ((-second[2]).atan2(second[1]), 0.0)
        };
        [x, y, z].map(f32::to_degrees)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) {
        assert!((a - b).length() < 1e-3, "{a:?} {b:?}");
    }

    fn of([x, y, z]: [f32; 3]) -> Rotation {
        let [x, y, z] = [(0, x), (1, y), (2, z)].map(|(axis, by)| Rotation::about(axis, by));
        x.then(y).then(z)
    }

    #[test]
    fn turns_anticlockwise_in_the_order_asked_for() {
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        let up = Rotation::about(0, 90.0);
        near(up.turn(ahead), Vec3::new(0.0, 1.0, 0.0));
        let over = up.then(Rotation::about(2, 90.0));
        near(over.turn(ahead), Vec3::new(-1.0, 0.0, 0.0));
        near(
            Rotation::about(1, 90.0).turn(ahead),
            Vec3::new(-1.0, 0.0, 0.0),
        );
    }

    #[test]
    fn can_be_told_in_angles_again() {
        let at = Vec3::new(0.3, -1.2, 2.0);
        for angles in [
            [10.0, 20.0, 30.0],
            [-160.0, 70.0, 100.0],
            [30.0, 90.0, 20.0],
            [30.0, -90.0, 20.0],
        ] {
            near(of(angles).turn(at), of(of(angles).euler()).turn(at));
        }
    }

    #[test]
    fn any_turn_is_one_turn() {
        near(Rotation::about(1, 40.0).as_one(), Vec3::new(0.0, 40.0, 0.0));
        let at = Vec3::new(0.3, -1.2, 2.0);
        for angles in [
            [0.0, 0.0, 0.0],
            [10.0, 20.0, 30.0],
            [-60.0, 70.0, 100.0],
            [180.0, 0.0, 0.0],
            [0.0, 0.0, 180.0],
        ] {
            let turn = of(angles);
            near(Rotation::of_one(turn.as_one()).turn(at), turn.turn(at));
            near(turn.then(turn.back()).turn(at), at);
        }
    }
}
