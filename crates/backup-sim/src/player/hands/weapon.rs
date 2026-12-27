use super::Magazine;

/// What the rules have to know about a weapon. Times are in steps, and angles in the steps
/// of a [`Turn`](crate::utils::angle::Turn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weapon {
    /// From the hip to the eye. Bigger guns take longer.
    pub aim_steps: u16,
    /// Taking it out, until it can be used, and putting it away.
    pub draw: u16,
    pub stow: u16,
    /// What is in it to begin with. A tube under the barrel counts as one that stays in.
    pub magazine: Magazine,
    pub loading: Loading,
    /// How it can fire. The first is how it does to begin with.
    pub modes: [Option<Mode>; 2],
    /// From one shot to the next, at least.
    pub between_shots: u16,
    pub recoil: Recoil,
    /// How far a shot can be off to each side, from the hip and with the eye at the sights.
    pub spread: [u16; 2],
    /// How many fly out at once, and how far each can be off from the others.
    pub pellets: u8,
    pub pattern: u16,
    /// What each of them does to whoever it hits.
    pub damage: u16,
    /// Looking how much is loaded.
    pub check: u16,
}

impl Weapon {
    /// With only so many percent of its times, of its kick and of how far shots stray. How
    /// fast it fires is up to the gun.
    pub(crate) fn handled(mut self, percent: u32) -> Self {
        let less = |much: &mut u16| {
            let left = u32::from(*much) * percent;
            // A time that is not zero stays so.
            *much = left.div_ceil(100) as u16;
        };
        for much in [&mut self.aim_steps, &mut self.draw, &mut self.stow] {
            less(much);
        }
        let Recoil { up, side, .. } = &mut self.recoil;
        let [hip, aimed] = &mut self.spread;
        for much in [up, side, hip, aimed, &mut self.check] {
            less(much);
        }
        match &mut self.loading {
            Loading::Magazines {
                out,
                back_in,
                slide_forward,
            } => [out, back_in, slide_forward].map(less),
            Loading::Shells { each, pump } => [each, pump, &mut 0].map(less),
        };
        self
    }

    pub(super) const NUMBERS: usize = 21;

    /// Everything about it as numbers, to compare it by.
    pub(super) fn numbers(self) -> [u32; Self::NUMBERS] {
        let Self {
            aim_steps,
            draw,
            stow,
            magazine,
            loading,
            modes,
            between_shots,
            recoil: Recoil { up, side, recover },
            spread,
            pellets,
            pattern,
            damage,
            check,
        } = self;
        let loading = match loading {
            Loading::Magazines {
                out,
                back_in,
                slide_forward,
            } => [1, out, back_in, slide_forward],
            Loading::Shells { each, pump } => [2, each, pump, 0],
        };
        let [way, first, second, third] = loading.map(u32::from);
        let modes = modes.map(|mode| mode.map_or(0, |mode| mode as u32 + 1));
        [
            1,
            magazine.number(),
            way,
            first,
            second,
            third,
            modes[0],
            modes[1],
            aim_steps.into(),
            draw.into(),
            stow.into(),
            between_shots.into(),
            up.into(),
            side.into(),
            recover.into(),
            spread[0].into(),
            spread[1].into(),
            pellets.into(),
            pattern.into(),
            damage.into(),
            check.into(),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One shot for each pull of the trigger.
    Single,
    /// For as long as the trigger is held.
    Automatic,
}

/// How rounds get into it, and how long each stage of that takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loading {
    /// One magazine is swapped for another of its kind. Each shot brings up the next round.
    Magazines {
        out: u16,
        back_in: u16,
        slide_forward: u16,
    },
    /// Shells of its magazine's kind go into the tube one by one, and the pump, worked by
    /// hand, brings up the next.
    Shells { each: u16, pump: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recoil {
    /// How far a shot throws up the view, which does not come down again by itself.
    pub up: u16,
    /// How far it throws it to the left or right, at most.
    pub side: u16,
    /// Until the gun itself, which jumps as far again, is back in line.
    pub recover: u16,
}
