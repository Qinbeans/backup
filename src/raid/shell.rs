//! A shell on its way, as it is seen: up in a high arc, and down where it bursts.

use backup_sim::STEP;
use backup_sim::utils::vec3::Vec3;

/// How fast it falls, in metres a second for each second.
const FALLS: f32 = 9.8;

#[derive(Clone, Copy, Debug)]
pub struct Shell {
    from: Vec3,
    to: Vec3,
    began: u64,
    flies: u16,
}

impl Shell {
    pub fn new([from, to]: [Vec3; 2], began: u64, flies: u16) -> Self {
        Self {
            from,
            to,
            began,
            flies: flies.max(1),
        }
    }

    pub fn is_there(&self, step: u64) -> bool {
        step < self.began + u64::from(self.flies)
    }

    pub fn at(&self, step: u64) -> Vec3 {
        let since = step.saturating_sub(self.began) as f32;
        let part = (since / f32::from(self.flies)).min(1.0);
        let lasts = f32::from(self.flies) * STEP;
        // What it takes to be back down after so long.
        let up = FALLS / 2.0 * lasts * lasts * part * (1.0 - part);
        self.from.lerp(self.to, part) + Vec3::new(0.0, up, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_up_and_comes_down_where_it_should() {
        let (from, to) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(30.0, 1.0, 9.0));
        let shell = Shell::new([from, to], 100, 120);
        assert!((shell.at(100) - from).length() < 1e-3);
        assert!((shell.at(220) - to).length() < 1e-3);
        assert!(shell.at(160).y > 6.0);
        assert!(shell.is_there(219) && !shell.is_there(220));
    }
}
