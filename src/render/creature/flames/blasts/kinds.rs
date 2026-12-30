//! How a blast looks, by what the packs say about what goes off: the more splinters it has for its size,
//! the more flakes glow and the less it kicks up.

use backup_sim::explosives::Burst;

/// The fewest flakes, and how many more there are at most.
const FEW: f32 = 18.0;
const MANY: f32 = 60.0;
/// What splinters weigh against the blast for the fewest and for the most flakes.
const MOSTLY_BLAST: f32 = 2.0;
const MOSTLY_SPLINTERS: f32 = 9.0;
/// What a launcher fires is small, and so are its splinters.
const FIRED: f32 = 0.4;
/// How far the blast of the usual one hurts, in metres.
const USUAL: f32 = 3.5;

/// How many there are of each, and how far and fast they go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Looks {
    pub flakes: usize,
    pub puffs: usize,
    /// Of the ground, low along it.
    pub dust: usize,
    pub debris: usize,
    /// How fast flakes fly at most, in metres a second.
    pub fast: f32,
    /// How far the smoke gets, in metres.
    pub wide: f32,
    /// How much its wave bends the air, and how thick its dust hangs, from 0.
    pub wave: f32,
    pub haze: f32,
}

impl Looks {
    pub fn of(burst: &Burst, is_fired: bool) -> Self {
        let wide = f32::from(burst.wide) / 10.0;
        let blast = (f32::from(burst.damage) * wide * wide).max(1.0);
        let own = burst.splinters;
        let count = f32::from(own.count);
        let weight = count * f32::from(own.damage) / blast * if is_fired { FIRED } else { 1.0 };
        let share = (weight - MOSTLY_BLAST) / (MOSTLY_SPLINTERS - MOSTLY_BLAST);
        let share = share.clamp(0.0, 1.0);
        let more = MANY + count.sqrt() * f32::from(own.reach) / 90.0;
        let large = (wide / USUAL).clamp(0.6, 1.5) * if is_fired { 0.85 } else { 1.0 };
        let some =
            |blast: f32, splinters: f32| ((blast + (splinters - blast) * share) * large) as usize;
        Self {
            flakes: (FEW + share * more) as usize,
            puffs: some(12.0, 8.0),
            dust: some(30.0, 14.0),
            debris: some(46.0, 26.0),
            fast: 9.0 + 9.0 * share,
            wide: wide * 0.62,
            wave: (1.0 - 0.45 * share) * if is_fired { 0.5 } else { 1.0 },
            haze: (1.2 - 0.3 * share) * if is_fired { 0.8 } else { 1.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::content::pack::Ammo;
    use crate::content::placeholders;

    use super::*;

    #[test]
    fn what_has_more_splinters_glows_more_and_smokes_less() {
        let kinds = placeholders::grenades().collect::<Vec<_>>();
        let rules = placeholders::grenade_rules().unwrap();
        let grenade = |name: &str| {
            let kind = format!("placeholder:{name}");
            let number = kinds.iter().position(|own| *own == kind).unwrap();
            let burst = rules[number].unwrap().burst;
            Looks::of(&burst, false)
        };
        let round = |name: &str| {
            let id = format!("core:{name}");
            let ammo = Ammo::load(&id).unwrap();
            let burst = ammo.bursting(ammo.speed).unwrap().burst;
            Looks::of(&burst, true)
        };
        let blasts = [grenade("mk11"), round("40mm_he"), round("35mm_he")];
        let light = [grenade("g5"), grenade("gn")];
        let heavy = [
            grenade("mk2"),
            grenade("mk67"),
            grenade("go"),
            round("35mm_splinter"),
        ];
        for one in blasts {
            assert!((15..=25).contains(&one.flakes), "{one:?}");
        }
        for one in light {
            assert!((40..=60).contains(&one.flakes), "{one:?}");
        }
        for one in heavy {
            assert!((80..=120).contains(&one.flakes), "{one:?}");
            assert!(one.dust < blasts[1].dust && one.fast > blasts[0].fast);
            assert!(one.flakes <= grenade("go").flakes, "the most: {one:?}");
        }
    }
}
