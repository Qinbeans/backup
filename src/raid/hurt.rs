//! How badly somebody is hurt from the beginning, for pictures and tests.

use std::str::FromStr;

use backup_sim::health::Limb;

const LIMBS: [(&str, Limb); 4] = [
    ("head", Limb::Head),
    ("torso", Limb::Torso),
    ("arms", Limb::Arms),
    ("legs", Limb::Legs),
];

/// What is left of each limb, for those of which it is not everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hurt([Option<u16>; 4]);

impl Hurt {
    pub fn limbs(self) -> impl Iterator<Item = (Limb, u16)> {
        let limbs = Limb::ALL.into_iter().zip(self.0);
        limbs.filter_map(|(limb, left)| Some((limb, left?)))
    }
}

fn limb(text: &str) -> Option<(Limb, u16)> {
    let (name, left) = text.trim().split_once('=')?;
    let (_, limb) = LIMBS.into_iter().find(|(own, _)| *own == name)?;
    let left = left.parse().ok()?;
    // Nobody begins dead.
    let lives = left > 0 || matches!(limb, Limb::Arms | Limb::Legs);
    lives.then_some((limb, left))
}

impl FromStr for Hurt {
    type Err = String;

    /// Such as `torso=20,legs=0`.
    fn from_str(text: &str) -> Result<Self, String> {
        let mut hurt = Self::default();
        for part in text.split(',') {
            let (limb, left) = limb(part).ok_or_else(|| {
                let names = LIMBS.map(|(name, _)| name).join(", ");
                format!(
                    "{part:?} is not one of {names} and what is left of it, as in legs=0; \
                     a head and a torso need at least 1"
                )
            })?;
            hurt.0[limb as usize] = Some(left);
        }
        Ok(hurt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_is_left() {
        let hurt: Hurt = "torso=20, legs=0".parse().unwrap();
        let limbs: Vec<_> = hurt.limbs().collect();
        assert_eq!(limbs, [(Limb::Torso, 20), (Limb::Legs, 0)]);
        for wrong in ["", "legs", "tail=3", "torso=0", "head=0", "arms=-1"] {
            assert!(wrong.parse::<Hurt>().is_err(), "{wrong}");
        }
    }
}
