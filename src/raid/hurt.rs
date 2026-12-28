//! How badly somebody is hurt from the beginning, for pictures and tests.

use std::str::FromStr;

use backup_sim::health::Limb;

use crate::content::pack::LIMBS;

/// The names for both of them at once.
const PAIRS: [(&str, [Limb; 2]); 2] = [("arms", Limb::ARMS), ("legs", Limb::LEGS)];

/// What is left of each limb, for those of which it is not everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hurt([Option<u16>; Limb::COUNT]);

impl Hurt {
    pub fn limbs(self) -> impl Iterator<Item = (Limb, u16)> {
        let limbs = Limb::ALL.into_iter().zip(self.0);
        limbs.filter_map(|(limb, left)| Some((limb, left?)))
    }
}

/// One limb, or two.
fn limbs(text: &str) -> Option<(Vec<Limb>, u16)> {
    let (name, left) = text.trim().split_once('=')?;
    let pair = PAIRS.iter().find(|(own, _)| *own == name);
    let limbs = match pair {
        Some((_, pair)) => pair.to_vec(),
        None => vec![LIMBS.iter().find(|(own, _)| *own == name)?.1],
    };
    let left = left.parse().ok()?;
    // Nobody begins dead.
    let lives = left > 0
        || !limbs
            .iter()
            .any(|limb| matches!(limb, Limb::Head | Limb::Torso));
    lives.then_some((limbs, left))
}

impl FromStr for Hurt {
    type Err = String;

    /// Such as `torso=20,left_arm=0,legs=0`.
    fn from_str(text: &str) -> Result<Self, String> {
        let mut hurt = Self::default();
        for part in text.split(',') {
            let (limbs, left) = limbs(part).ok_or_else(|| {
                let names = LIMBS.map(|(name, _)| name).join(", ");
                format!(
                    "{part:?} is not one of {names}, arms or legs and what is left of it, as in legs=0; \
                     a head and a torso need at least 1"
                )
            })?;
            for limb in limbs {
                hurt.0[limb as usize] = Some(left);
            }
        }
        Ok(hurt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_is_left() {
        let hurt: Hurt = "torso=20, legs=0, left_arm=3".parse().unwrap();
        let limbs: Vec<_> = hurt.limbs().collect();
        assert_eq!(
            limbs,
            [
                (Limb::Torso, 20),
                (Limb::LeftArm, 3),
                (Limb::LeftLeg, 0),
                (Limb::RightLeg, 0)
            ]
        );
        for wrong in [
            "", "legs", "tail=3", "torso=0", "head=0", "arms=-1", "left=3",
        ] {
            assert!(wrong.parse::<Hurt>().is_err(), "{wrong}");
        }
    }
}
