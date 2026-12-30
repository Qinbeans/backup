use super::Magazine;
use crate::explosives::Bursting;
use crate::wire::wire;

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
    /// The positions of its selector, in order. It begins in the first that fires.
    pub selector: [Option<Mode>; POSITIONS],
    /// From one shot to the next, at least.
    pub between_shots: u16,
    pub recoil: Recoil,
    /// How far a shot can be off to each side, from the hip and with the eye at the sights.
    pub spread: [u16; 2],
    /// The kinds of round that it takes, and what each does when fired from it. The usual
    /// one comes first.
    pub rounds: [Option<Round>; ROUNDS],
    /// Looking how much is loaded.
    pub check: u16,
    /// How many ways there are to set its sight. With fewer than two there is nothing to set.
    pub settings: u8,
    /// For how many distances its scope can be set. With fewer than two there is only the usual
    /// one.
    pub ranges: u8,
    /// How far off it measures how far away something is, and sets itself for that, in metres. Most
    /// sights cannot.
    pub finds: u16,
    /// How far off an enemy sees somebody whose gun shines, in percent of the usual.
    pub seen: u16,
    /// How far its grip is in front of the eye, and its muzzle in front of that, in
    /// millimetres. Without a barrel it goes through walls.
    pub grip: u16,
    pub barrel: u16,
    /// Whether every part is there that it needs to fire.
    pub is_whole: bool,
    /// If its stock folds.
    pub fold: Option<Fold>,
    /// If each shot pushes its trigger forward again.
    pub again: Option<Again>,
    /// If there is a second sight at its side.
    pub canted: Option<Canted>,
    /// If there is a magnifier behind the first sight.
    pub magnifier: Option<Magnifier>,
    /// If it is no gun, but only swung.
    pub swing: Option<Swing>,
    /// What it weighs with everything on it, without a magazine.
    pub grams: u16,
}

/// A trigger that is pushed forward again by each shot, so that whoever keeps pulling it on semi
/// fires again at once. This is what differs for the shots after the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Again {
    /// From one shot to the next.
    pub between_shots: u16,
    /// How much they kick, and how far they stray from the hip and at the eye, in percent.
    pub recoil: u16,
    pub spread: [u16; 2],
}

/// What is different while a second sight is used, which sits at an angle beside the first one: the
/// gun is rolled over for it. It cannot be set, and does not zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Canted {
    /// From the hip to the eye.
    pub aim_steps: u16,
    /// How far a shot can be off with the eye at it.
    pub spread: u16,
}

/// What a magnifier does to its gun while it is behind the sight, and not swung aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Magnifier {
    /// Percent of what it is otherwise: how long it takes to aim, and how far shots stray then.
    pub aim: u16,
    pub spread: u16,
}

/// What a stock that folds does to its gun when it is set the other way: folded, or open if the
/// gun comes with it folded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fold {
    /// Steps it takes either way.
    pub takes: u16,
    /// Percent of what they are otherwise: times, kick, and how far shots stray at the hip and
    /// at the eye.
    pub aim: u16,
    pub draw: u16,
    pub recoil: u16,
    pub spread: [u16; 2],
}

/// Something that is only swung with both hands, such as a hammer. It has no trigger, nothing goes into
/// it, and one does not aim with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swing {
    /// Steps that a blow takes in all. It lands halfway.
    pub takes: u16,
    /// How far from the eye it reaches, in centimetres.
    pub reach: u16,
    /// What it does to a torso, and how hard it pushes whoever is hit.
    pub damage: u16,
    pub pushes: u16,
    /// The breath it takes.
    pub breath: u16,
}

impl Weapon {
    /// One that is only swung. `draw` is for taking it out, and `stow` for putting it away.
    pub fn to_swing(swing: Swing, draw: u16, stow: u16) -> Self {
        Self {
            aim_steps: 1,
            draw,
            stow,
            magazine: Magazine::NOTHING,
            loading: Loading::Magazines {
                out: 1,
                back_in: 1,
                slide_forward: 1,
            },
            selector: [Some(Mode::Safe), None, None, None],
            between_shots: 1,
            recoil: Recoil {
                up: 0,
                side: 0,
                recover: 1,
            },
            spread: [0; 2],
            rounds: [None; ROUNDS],
            check: 1,
            settings: 1,
            ranges: 1,
            finds: 0,
            seen: 100,
            grip: 0,
            barrel: 0,
            is_whole: true,
            fold: None,
            again: None,
            canted: None,
            magnifier: None,
            swing: Some(swing),
            grams: 0,
        }
    }

    /// As it is aimed with the second sight, if it has one.
    pub(super) fn canted(mut self) -> Self {
        if let Some(Canted { aim_steps, spread }) = self.canted {
            (self.aim_steps, self.spread[1]) = (aim_steps, spread);
            (self.settings, self.ranges, self.finds) = (1, 1, 0);
        }
        self
    }

    /// With the magnifier behind its sight, if it has one.
    pub(super) fn magnified(mut self) -> Self {
        if let Some(Magnifier { aim, spread }) = self.magnifier {
            self.aim_steps = share(self.aim_steps, aim.into());
            self.spread[1] = share(self.spread[1], spread.into());
        }
        self
    }

    /// With its stock set the other way.
    pub fn flipped(mut self) -> Self {
        let Some(fold) = self.fold else { return self };
        let by = |much: &mut u16, percent: u16| {
            let left = u32::from(*much) * u32::from(percent);
            *much = left.div_ceil(100).min(u16::MAX.into()) as u16;
        };
        by(&mut self.aim_steps, fold.aim);
        by(&mut self.draw, fold.draw);
        by(&mut self.recoil.up, fold.recoil);
        by(&mut self.recoil.side, fold.recoil);
        for (much, percent) in self.spread.iter_mut().zip(fold.spread) {
            by(much, percent);
        }
        self
    }

    /// With only so many percent of its times, of its kick and of how far shots stray. How
    /// fast it fires is up to the gun.
    pub(crate) fn handled(mut self, percent: u32) -> Self {
        let Recoil { up, side, .. } = &mut self.recoil;
        let [hip, aimed] = &mut self.spread;
        for much in [up, side, hip, aimed] {
            *much = share(*much, percent);
        }
        if let Some(canted) = &mut self.canted {
            canted.spread = share(canted.spread, percent);
        }
        self.slowed(percent as u16)
    }

    /// The same, but only everything that hands do with it takes so long, in percent.
    pub(super) fn slowed(mut self, percent: u16) -> Self {
        if percent == 100 {
            return self;
        }
        let less = |much: &mut u16| *much = share(*much, percent.into());
        for much in [&mut self.aim_steps, &mut self.draw, &mut self.stow] {
            less(much);
        }
        less(&mut self.check);
        if let Some(canted) = &mut self.canted {
            less(&mut canted.aim_steps);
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

    /// With this in it, which can make it slower to raise.
    pub fn holding(mut self, magazine: Option<Magazine>) -> Self {
        let percent = magazine.map_or(100, |magazine| magazine.raise);
        self.aim_steps = share(self.aim_steps, percent.into());
        self
    }

    /// Steps for taking this magazine out by hand, and for putting that one in: the same as in a
    /// reload. One that has no magazines takes none.
    pub fn by_hand(&self, magazines: [Option<Magazine>; 2]) -> [u16; 2] {
        let [first, second] =
            magazines.map(|m| move |steps: u16| m.map_or(steps, |m| m.takes(steps)).max(1));
        match self.loading {
            Loading::Magazines { out, back_in, .. } => [first(out), second(back_in)],
            Loading::Shells { .. } => [0; 2],
        }
    }

    /// How it fires once its selector was turned this many positions on from the first that
    /// fires.
    pub fn mode(&self, turned: u8) -> Mode {
        let mut all = self.selector.iter().flatten().copied();
        all.nth(self.position(turned)).unwrap_or(Mode::Semi)
    }

    /// Whether its pump or its bolt is worked by hand to bring up the next round.
    pub(super) fn is_worked(&self) -> bool {
        matches!(self.loading, Loading::Shells { pump, .. } if pump > 0) || self.has_bolt()
    }

    /// Whether the round that is loaded is ready to fire at once, as in a drum or a single barrel. What
    /// was fired stays in there.
    pub fn has_drum(&self) -> bool {
        matches!(self.loading, Loading::Shells { pump: 0, .. })
    }

    /// Whether it is a bolt that is worked after each shot.
    pub fn has_bolt(&self) -> bool {
        self.selector.contains(&Some(Mode::Bolt))
    }

    /// How many positions its selector has, and one if it has none.
    pub(super) fn positions(&self) -> u8 {
        self.selector.iter().flatten().count().max(1) as u8
    }

    /// The number of its selector's position then, from 0.
    pub fn position(&self, turned: u8) -> usize {
        let all = || self.selector.iter().flatten();
        let first = all().position(|mode| *mode != Mode::Safe).unwrap_or(0);
        (first + usize::from(turned)) % all().count().max(1)
    }

    /// Whether it can be loaded with this magazine: it has to fit, and what is in it too.
    pub fn takes(&self, magazine: Magazine) -> bool {
        self.swing.is_none()
            && magazine.kind == self.magazine.kind
            && (magazine.rounds == 0 || self.fires(magazine.round))
    }

    /// Whether a round of this kind can be fired from it.
    pub fn fires(&self, kind: u8) -> bool {
        self.rounds.iter().flatten().any(|round| round.kind == kind)
    }

    pub(super) const NUMBERS: usize = 46 + ROUNDS * Round::NUMBERS;

    /// What a round of this kind does when fired from it. For a kind that it does not take,
    /// what its usual one does.
    pub fn round(&self, kind: u8) -> Round {
        let mut rounds = self.rounds.iter().flatten();
        let own = rounds.find(|round| round.kind == kind).copied();
        own.or(self.rounds[0]).unwrap_or_default()
    }

    /// Everything about it as numbers, to compare it by.
    pub(super) fn numbers(self) -> [u32; Self::NUMBERS] {
        let Self {
            aim_steps,
            draw,
            stow,
            magazine,
            loading,
            selector,
            between_shots,
            recoil: Recoil { up, side, recover },
            spread,
            rounds,
            check,
            settings,
            ranges,
            finds,
            seen,
            grip,
            barrel,
            is_whole,
            fold,
            again,
            canted,
            magnifier,
            swing,
            grams,
        } = self;
        let fold = fold.map_or([0; 6], |fold| {
            let [hip, aimed] = fold.spread;
            [fold.takes, fold.aim, fold.draw, fold.recoil, hip, aimed].map(u32::from)
        });
        let again = again.map_or([0; 4], |again| {
            let [hip, aimed] = again.spread;
            [again.between_shots, again.recoil, hip, aimed].map(u32::from)
        });
        let canted = canted.map_or([0; 2], |canted| {
            [canted.aim_steps, canted.spread].map(u32::from)
        });
        let magnifier = magnifier.map_or([0; 2], |m| [m.aim, m.spread].map(u32::from));
        let swing = swing.map_or([0; 5], |swing| {
            let Swing {
                takes,
                reach,
                damage,
                pushes,
                breath,
            } = swing;
            [takes, reach, damage, pushes, breath].map(u32::from)
        });
        let loading = match loading {
            Loading::Magazines {
                out,
                back_in,
                slide_forward,
            } => [1, out, back_in, slide_forward],
            Loading::Shells { each, pump } => [2, each, pump, 0],
        };
        let [way, first, second, third] = loading.map(u32::from);
        let [a, b, c, d] = selector.map(|mode| mode.map_or(0, Mode::number));
        let first = [
            1,
            magazine.number(),
            magazine.burden(),
            way,
            first,
            second,
            third,
            a,
            b,
            c,
            d,
            aim_steps.into(),
            draw.into(),
            stow.into(),
            between_shots.into(),
            up.into(),
            side.into(),
            recover.into(),
            spread[0].into(),
            spread[1].into(),
            check.into(),
            u32::from(settings) | u32::from(ranges.saturating_sub(1)) << 8 | u32::from(finds) << 16,
            seen.into(),
            grip.into(),
            barrel.into(),
            is_whole.into(),
            grams.into(),
        ];
        let mut all = [0; Self::NUMBERS];
        let folds = first.len() + fold.len();
        let seconds = folds + again.len();
        let thirds = seconds + canted.len();
        let fourths = thirds + magnifier.len();
        let own = fourths + swing.len();
        all[..first.len()].copy_from_slice(&first);
        all[first.len()..folds].copy_from_slice(&fold);
        all[folds..seconds].copy_from_slice(&again);
        all[seconds..thirds].copy_from_slice(&canted);
        all[thirds..fourths].copy_from_slice(&magnifier);
        all[fourths..own].copy_from_slice(&swing);
        let each = all[own..].chunks_exact_mut(Round::NUMBERS);
        for (place, round) in each.zip(rounds) {
            place.copy_from_slice(&round.map_or([0; Round::NUMBERS], Round::numbers));
        }
        all
    }
}

/// How many positions a selector can have.
pub const POSITIONS: usize = 4;

/// How many kinds of round one weapon can take.
pub const ROUNDS: usize = 5;

/// How far off a shot with a plain loudness is heard, in metres.
pub const HEARD: u8 = 36;

/// What one kind of round does when fired from a certain weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// Tells it from the other kinds.
    pub kind: u8,
    /// How many fly out of one, and how far each can be off from the others: to either side,
    /// and up or down.
    pub pellets: u8,
    pub pattern: [u16; 2],
    /// What each of them does to whoever it hits, and what it gets through armour with.
    pub damage: u16,
    pub penetration: u8,
    /// How much it kicks, in percent of the weapon's recoil.
    pub kick: u16,
    /// Metres a second as it leaves the muzzle.
    pub speed: u16,
    /// How far off it is heard, in metres.
    pub noise: u8,
    /// Whether it is hard to say from where, as something on the muzzle takes the crack out of it.
    pub muffled: bool,
    /// How much the air slows it. See [`Flight`](crate::raid::Flight).
    pub slows: u16,
    /// From where to where one sees it fly, in metres. Both are 0 if it is no tracer.
    pub traces: [u16; 2],
    /// If it goes off where it hits.
    pub bursts: Option<Bursting>,
}

impl Round {
    const NUMBERS: usize = 12;

    fn numbers(self) -> [u32; Self::NUMBERS] {
        let Self {
            kind,
            pellets,
            pattern: [aside, up],
            damage,
            penetration,
            kick,
            speed,
            noise,
            muffled,
            slows,
            traces: [lights, burns_out],
            bursts,
        } = self;
        let [blast, splinters, each, wakes] = bursts.map_or([0; 4], Bursting::numbers);
        [
            u32::from_le_bytes([1, kind, pellets, penetration]),
            u32::from(aside) << 16 | u32::from(up),
            damage.into(),
            kick.into(),
            speed.into(),
            u32::from(muffled) << 8 | u32::from(noise),
            slows.into(),
            u32::from(lights) << 16 | u32::from(burns_out),
            blast,
            splinters,
            each,
            wakes,
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Not at all.
    Safe,
    /// One shot for each pull of the trigger.
    Semi,
    /// The same, and the pump has to be worked by hand after each.
    Pump,
    /// The same with a bolt, on a gun with magazines.
    Bolt,
    /// For as long as the trigger is held.
    Auto,
    /// So many shots for each pull, even if the trigger is let go.
    Burst(u8),
}

impl Mode {
    fn number(self) -> u32 {
        match self {
            Self::Safe => 1,
            Self::Semi => 2,
            Self::Pump => 3,
            Self::Auto => 4,
            Self::Bolt => 5,
            Self::Burst(shots) => 16 + u32::from(shots),
        }
    }
}

/// How rounds get into it, and how long each stage of that takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loading {
    /// One magazine is swapped for another of its kind. Each shot brings up the next round, or
    /// else `slide_forward` is how long it takes to work the bolt back and forth by hand.
    Magazines {
        out: u16,
        back_in: u16,
        slide_forward: u16,
    },
    /// Shells of its magazine's kind go into the tube one by one. The pump, worked by hand,
    /// brings up the first, and each one after a shot unless the gun does so by itself. Without a pump
    /// they lie in a drum, or straight in the barrel. The tube holds one less than fits then.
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
/// So much of it, in percent. A time that is not zero stays so.
pub(super) fn share(much: u16, percent: u32) -> u16 {
    (u32::from(much) * percent).div_ceil(100) as u16
}

wire!(struct Weapon { aim_steps, draw, stow, magazine, loading, selector, between_shots, recoil, spread, rounds, check, settings, ranges, finds, seen, grip, barrel, is_whole, fold, again, canted, magnifier, swing, grams });
wire!(struct Swing { takes, reach, damage, pushes, breath });
wire!(struct Canted { aim_steps, spread });
wire!(struct Magnifier { aim, spread });
wire!(struct Again { between_shots, recoil, spread });
wire!(struct Fold { takes, aim, draw, recoil, spread });
wire!(struct Round { kind, pellets, pattern, damage, penetration, kick, speed, noise, muffled, slows, traces, bursts });
wire!(
    enum Mode {
        Safe,
        Semi,
        Pump,
        Bolt,
        Auto,
        Burst(shots),
    }
);
wire!(enum Loading { Magazines { out, back_in, slide_forward }, Shells { each, pump } });
wire!(struct Recoil { up, side, recover });
