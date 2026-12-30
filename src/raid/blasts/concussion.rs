//! What a blast does to the head of whoever is near it: the view shakes, then sways, and the world is seen
//! twice. How strongly, how long and how far away all come from what the blast does and how far it gets, so
//! that whatever goes off has it. It is only for the eyes: where shots go is up to the rules.

use backup_sim::explosives::Burst;

use crate::render::shaders::Double;

/// The strongest there is: what it does, times how far it gets in tenths of a metre. More is not felt more.
const MOST: f32 = 210.0 * 50.0;
/// Seconds that the strongest is felt, and how much sooner a weaker one is over, as a power. Further away it
/// gets weaker sooner than it gets shorter.
const LASTS: f32 = 1.95;
const SOONER: f32 = 1.25;
/// Within its reach one feels all of it. It is felt no more at so many times that, and the strongest so
/// many times further.
const FELT: f32 = 3.0;
const FURTHER: f32 = 3.0;
/// What is left of it behind a wall.
const BEHIND: f32 = 0.2;
/// Seconds until it is as strong as it gets, and for which it shakes hard.
const RISES: f32 = 0.05;
const HARD: f32 = 0.3;
/// How far that is, up, to the right and over, in degrees, and how often.
const SHAKES: [f32; 3] = [2.6, 1.8, 2.2];
const QUICK: [f32; 3] = [71.0, 53.0, 47.0];
/// The same for the sway after it. It is mostly over, so that the middle stays where one aims.
const SWAYS: [f32; 3] = [0.5, 0.4, 2.4];
const SLOW: [f32; 3] = [5.3, 4.1, 3.3];
/// How far aside the second picture is at most, in halves of its height, and how strongly it is seen.
const ASIDE: [f32; 2] = [0.075, 0.03];
const SEEN: f32 = 0.5;
/// How often it drifts to and fro.
const DRIFTS: [f32; 2] = [2.1, 1.4];

/// One blast.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Jolt {
    /// From 0 to 1.
    much: f32,
    /// How many seconds it is felt, and how many have gone by.
    lasts: f32,
    age: f32,
}

impl Jolt {
    /// Something so far away. `open` is how much of one it gets to past what is in between, from 0 to 1.
    fn of(burst: &Burst, away: f32, open: f32) -> Self {
        let does = f32::from(burst.damage) * f32::from(burst.wide);
        let force = (does / MOST).min(1.0).sqrt();
        let reach = (f32::from(burst.wide) / 10.0).max(0.1);
        let past = (away / reach - 1.0) / (FELT + FURTHER * force - 1.0);
        let near = (1.0 - past.clamp(0.0, 1.0)) * (BEHIND + (1.0 - BEHIND) * open);
        Self {
            much: force * near,
            lasts: LASTS * force.powf(SOONER) * near.sqrt(),
            age: 0.0,
        }
    }

    fn rises(&self) -> f32 {
        (self.age / RISES).min(1.0)
    }

    /// How strong it still is.
    fn now(&self) -> f32 {
        let part = self.age / self.lasts.max(0.001);
        self.much * self.rises() * (1.0 - smooth(part))
    }

    /// How hard it still shakes.
    fn shakes(&self) -> f32 {
        let left = (1.0 - self.age / HARD.min(self.lasts.max(0.001))).max(0.0);
        self.much * self.rises() * left * left
    }
}

/// What is felt of the last few. The strongest at each moment counts, so that many are no worse than one.
#[derive(Clone, Copy, Debug, Default)]
pub struct Concussion([Jolt; 4]);

impl Concussion {
    pub fn feel(&mut self, burst: &Burst, away: f32, open: f32) {
        self.add(Jolt::of(burst, away, open));
    }

    /// Somebody as large as a door ran into one. `much` is from 0 to 1.
    pub fn ram(&mut self, much: f32) {
        self.add(Jolt {
            much,
            lasts: LASTS * much.powf(SOONER),
            age: 0.0,
        });
    }

    fn add(&mut self, one: Jolt) {
        let weakest = self.0.iter_mut().min_by(|a, b| a.now().total_cmp(&b.now()));
        if let Some(weakest) = weakest.filter(|_| one.much > 0.0) {
            *weakest = one;
        }
    }

    pub fn update(&mut self, delta: f32) {
        for jolt in &mut self.0 {
            jolt.age += delta;
            if jolt.age >= jolt.lasts {
                *jolt = Jolt::default();
            }
        }
    }

    fn most(&self, of: impl Fn(&Jolt) -> f32) -> f32 {
        self.0.iter().map(of).fold(0.0, f32::max)
    }

    /// How far the view is thrown aside, up, to the right and over, in degrees. `share` is how much of it
    /// one wants, from 0 to 1.
    pub fn shaken(&self, time: f32, share: f32) -> [f32; 3] {
        let (hard, sways) = (self.most(Jolt::shakes), self.most(Jolt::now));
        std::array::from_fn(|i| {
            let hard = (time * QUICK[i]).sin() * SHAKES[i] * hard;
            (hard + (time * SLOW[i]).sin() * SWAYS[i] * sways) * share
        })
    }

    /// The second picture of the world, if there is one.
    pub fn doubled(&self, time: f32, share: f32) -> Option<Double> {
        let much = self.most(Jolt::now) * share;
        let [to, up] = DRIFTS.map(|often| (time * often).sin());
        (much > 0.0).then(|| Double {
            aside: [ASIDE[0] * much * (0.75 + 0.25 * to), ASIDE[1] * much * up],
            seen: SEEN * smooth(much * 4.0),
        })
    }
}

/// From 0 to 1, slowly at both ends.
fn smooth(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::placeholders;

    const STEP: f32 = 1.0 / 60.0;

    /// Everything in the pack that goes off.
    fn all() -> Vec<Burst> {
        let grenades = placeholders::grenade_rules().unwrap();
        let grenades = grenades.iter().flatten().map(|one| one.burst);
        let rounds = (0..=u8::MAX).filter_map(placeholders::bursts_of);
        let all: Vec<Burst> = grenades.chain(rounds).collect();
        assert!(all.len() >= 11, "{}", all.len());
        all
    }

    fn felt(burst: &Burst, away: f32) -> Concussion {
        let mut one = Concussion::default();
        one.feel(burst, away, 1.0);
        one
    }

    /// How strong it gets, and how long it is felt.
    fn course(mut one: Concussion) -> (f32, f32) {
        let (mut most, mut time) = (0.0_f32, 0.0);
        while one.0.iter().any(|jolt| jolt.much > 0.0) {
            assert!(time < 2.0, "it ends");
            one.update(STEP);
            time += STEP;
            most = most.max(one.most(Jolt::now));
        }
        (most, time)
    }

    #[test]
    fn more_explosive_means_more_concussive() {
        let all = all();
        for (weak, strong) in all.iter().flat_map(|a| all.iter().map(move |b| (a, b))) {
            if weak.damage > strong.damage || weak.wide > strong.wide {
                continue;
            }
            for away in 0..40 {
                let [weak, strong] = [weak, strong].map(|burst| course(felt(burst, away as f32)));
                assert!(
                    strong.0 >= weak.0 && strong.1 >= weak.1,
                    "{away} m: {weak:?} {strong:?}"
                );
            }
        }
        // The strongest is felt for close to two seconds, the weakest is a jolt.
        let lasts = all.iter().map(|burst| course(felt(burst, 1.0)).1);
        let (least, most) = lasts.fold((9.0_f32, 0.0_f32), |(a, b), t| (a.min(t), b.max(t)));
        assert!((0.4..0.65).contains(&least) && most > 1.8, "{least} {most}");
    }

    #[test]
    fn splinters_do_not_count() {
        let burst = all()[0];
        let mut without = burst;
        without.splinters = Default::default();
        assert_eq!(Jolt::of(&burst, 5.0, 1.0), Jolt::of(&without, 5.0, 1.0));
    }

    #[test]
    fn it_is_all_there_within_the_reach_and_gone_far_away() {
        for burst in all() {
            let reach = f32::from(burst.wide) / 10.0;
            let at = |away: f32| Jolt::of(&burst, away, 1.0).much;
            assert_eq!(at(0.0), at(reach));
            assert!(at(reach) > at(reach * 1.5) && at(reach * 1.5) > at(reach * 2.0));
            assert_eq!(at(reach * (FELT + FURTHER)), 0.0);
            let behind = Jolt::of(&burst, reach, 0.0).much;
            assert!(behind < at(reach) * 0.3, "behind a wall");
        }
    }

    #[test]
    fn several_are_no_worse_than_the_strongest() {
        let burst = Burst {
            damage: 210,
            wide: 50,
            ..all()[0]
        };
        let mut many = felt(&burst, 1.0);
        for i in 0..300 {
            if i % 7 == 0 {
                many.feel(&burst, (i % 5) as f32, 1.0);
            }
            many.update(STEP);
            let time = i as f32 * STEP;
            let double = many.doubled(time, 1.0).unwrap();
            assert!(double.aside[0] <= ASIDE[0] && double.seen <= SEEN);
            let shaken = many.shaken(time, 1.0);
            assert!((0..3).all(|i| shaken[i].abs() <= SHAKES[i] + SWAYS[i]));
        }
        assert!(course(many).1 < 2.0);
    }

    #[test]
    fn it_never_jumps_and_can_be_turned_off() {
        let burst = Burst {
            damage: 210,
            wide: 50,
            ..all()[0]
        };
        let mut one = felt(&burst, 1.0);
        let mut before = 0.0;
        for i in 0..150 {
            let time = i as f32 * STEP;
            assert_eq!(one.shaken(time, 0.0), [0.0; 3]);
            assert_eq!(one.doubled(time, 0.0), None);
            let aside = one.doubled(time, 1.0).map_or(0.0, |double| double.aside[0]);
            let most = if i < 5 { 0.03 } else { 0.0025 };
            assert!((aside - before).abs() < most, "{i}: {before} {aside}");
            before = aside;
            one.update(STEP);
        }
        assert_eq!(before, 0.0);
    }
}
