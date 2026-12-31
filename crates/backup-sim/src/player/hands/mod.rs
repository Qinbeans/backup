//! What the player has in their hands: which weapon, whether the eye is at its sights, and
//! what they are doing with it.

mod beneath;
mod handling;
mod magazines;
mod mixed;
#[cfg(test)]
pub(super) mod range;
mod ranging;
pub mod room;
mod striking;
mod weapon;
mod written;

use crate::character::Stats;
use crate::explosives::Grenades;
use crate::health::{Armour, PLATES};
use crate::protocol::{Command, Event};
use crate::utils::angle::Turn;
use crate::wire::wire;
use ranging::Finder;
use striking::Strength;

use beneath::PLACES;
pub use handling::{Doing, SETTLES, Stage};
pub use magazines::{Fullness, Magazine, Magazines};
pub use mixed::{MOST, Mixed};
pub use ranging::{APART, NEAREST};
pub(crate) use striking::Strike;
pub use weapon::{
    Again, Canted, Fold, HEARD, Loading, Magnifier, Mode, POSITIONS, ROUNDS, Recoil, Round, Swing,
    Weapon,
};

/// How far a weapon is raised when it is all the way out. Each one gets there, and goes away
/// again, in its own number of steps.
const OUT: u16 = 27_720;
/// Steps to lower a gun for sprinting, and to bring it up again.
const LOWERS: u16 = 15;

/// How many kinds of loose shells there can be.
pub const KINDS: usize = 64;

/// What is in a weapon when a raid begins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Begins {
    /// As much as goes into it, of the kind of round that most is carried of.
    #[default]
    Full,
    /// This magazine, or none.
    With(Option<Magazine>),
    /// The same, with one round of this kind more that is ready to fire.
    Ready(Option<Magazine>, u8),
}

/// What somebody takes into a raid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loadout {
    pub weapons: [Option<Weapon>; 2],
    /// The launchers under them.
    pub under: [Option<Weapon>; 2],
    /// What is in them.
    pub begins: [Begins; 2],
    /// How many positions the selector and the sight of each were turned on before, and whether
    /// its stock was set the other way.
    pub dials: [[u8; 3]; 2],
    /// Beside the ones in the weapons.
    pub magazines: Magazines,
    /// Loose shells of each kind.
    pub shells: [u16; KINDS],
    /// What is worn, by limb.
    pub armour: [Armour; 4],
    /// In front and behind.
    pub plates: [Armour; PLATES],
    /// Whose it is.
    pub stats: Stats,
    /// What everything they have with them weighs.
    pub grams: u32,
    pub grenades: Grenades,
}

impl Default for Loadout {
    fn default() -> Self {
        Self {
            weapons: Default::default(),
            under: Default::default(),
            begins: Default::default(),
            dials: Default::default(),
            magazines: Default::default(),
            shells: [0; KINDS],
            armour: Default::default(),
            plates: Default::default(),
            stats: Default::default(),
            grams: 0,
            grenades: Grenades::default(),
        }
    }
}

/// The most shells that a tube can hold.
pub const TUBE: usize = 8;

/// What is in a weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loaded {
    /// Whether there is a round ready to fire. If not, the slide is locked back, or the pump
    /// has yet to be worked.
    pub chambered: bool,
    /// An empty shell is still in it, until the pump throws it out.
    pub spent: bool,
    pub magazine: Option<Magazine>,
    /// The kind of round that is ready to fire.
    pub round: u8,
    /// The kind that was put in last.
    pub(super) last: u8,
    /// The round that was ready to fire was taken out on purpose, and the next one does not follow
    /// before the gun is to fire or to be loaded.
    pub(super) cleared: bool,
    /// How many positions its selector was turned on from where it begins.
    turned: u8,
    /// The same for how its sight is set.
    set: u8,
    /// Its stock is set the other way than it comes.
    flipped: bool,
    /// Its magnifier is swung aside.
    aside: bool,
}

/// Everything is counted in steps, so that nothing is ever rounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hands {
    /// The two that are carried, and then the launcher under each of them.
    weapons: [Option<Weapon>; PLACES],
    loaded: [Loaded; PLACES],
    magazines: Magazines,
    shells: [u16; KINDS],
    /// How many steps further than the nearest the scope of each is set, or for how many metres it has
    /// set itself.
    ranged: [u16; PLACES],
    finder: Finder,
    out: u8,
    raised: u16,
    /// Steps by which it is lowered, because the player sprints.
    lowered: u16,
    /// Steps by which its muzzle is up, because something is right in front of it.
    crowded: u16,
    /// For how many steps it still comes back from being worked on.
    returning: u16,
    aimed: u16,
    /// Whatever shines on it does so.
    lit: bool,
    doing: Option<Doing>,
    before: Pressed,
    /// A pull that came before the gun was ready again.
    waiting: bool,
    /// The same for a short press of the key to reload.
    tapped: bool,
    /// The same for a press of the key to strike.
    wound_up: bool,
    /// How they can strike now, and whether the strike that has begun lacks breath.
    strength: Strength,
    is_weak: bool,
    /// How long everything takes them, in percent: more than 100 with an arm that is broken.
    takes: u16,
    /// The second sight is the one to aim with, as long as this gun is out.
    canted: bool,
    /// A press of the key for the other sight that nothing came of yet.
    crossing: bool,
    /// The same for the key for the magnifier.
    swinging: bool,
    /// How many ways the sight is still to be set on, or back.
    turning: i8,
    /// Shots of a burst that are still to come from the last pull.
    burst: u8,
    /// The last shot pushed the trigger forward again, and it is still being pulled.
    pushed: bool,
    /// Steps for which that key has been held.
    held: u16,
    /// Steps until the gun, held aside to look at it or to load it, is back in line.
    settling: u16,
    /// Steps until it can fire again.
    cooling: u16,
    /// Steps until it is back in line.
    recovering: u16,
    /// Shots fired in all.
    shots: u32,
}

/// What was held down in the last step, as some things take a new press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pressed {
    fire: bool,
    aiming: bool,
    mode: bool,
    look_over: bool,
    count: bool,
    chamber: bool,
    adjust: bool,
    canted: bool,
    magnifier: bool,
    fold: bool,
    strike: bool,
    under: bool,
}

/// A shot that has just been fired: what the raid needs to work out where it went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shot {
    /// How many have been fired with it.
    pub number: u32,
    pub weapon: u8,
    pub recoil: Recoil,
    /// What was fired.
    pub round: Round,
    /// How far the gun is still thrown up by the shot before.
    pub above: u16,
    /// How far off it can be.
    pub spread: u16,
    /// How far off its sight is set, in metres.
    pub zero: u16,
    pub last: bool,
}

impl Shot {
    /// Leave only so many percent of how far it can be off, and of its kick.
    pub(crate) fn steady(&mut self, percent: u32) {
        let Recoil { up, side, .. } = &mut self.recoil;
        for much in [&mut self.spread, up, side] {
            *much = (u32::from(*much) * percent / 100) as u16;
        }
    }
}

impl Hands {
    /// The first weapon there is comes out.
    pub fn new(loadout: &Loadout) -> Self {
        let Loadout {
            weapons,
            under: _,
            begins,
            dials,
            magazines,
            mut shells,
            armour: _,
            plates: _,
            stats,
            grams: _,
            grenades: _,
        } = *loadout;
        let weapons = weapons.map(|weapon| weapon.map(|weapon| stats.handle(weapon)));
        let first = weapons.iter().position(Option::is_some).unwrap_or(0);
        let weapons =
            weapons.map(|weapon| weapon.map(|weapon| loaded_first(weapon, &magazines, &shells)));
        let inside = |place: usize| {
            let Some(weapon) = weapons[place] else {
                return Loaded::default();
            };
            let loaded = match begins[place] {
                _ if weapon.swing.is_some() => Loaded::default(),
                Begins::Full => Loaded::with(weapon.magazine),
                Begins::With(magazine) => Loaded::of(&weapon, magazine),
                Begins::Ready(magazine, round) => Loaded::left(&weapon, magazine, Some(round)),
            };
            loaded.dialled(dials[place], &weapon)
        };
        let [first_under, second_under] = Self::beneath(loadout, &mut shells);
        let [one, other] = weapons;
        let ([first_loaded, second_loaded], first) = ([0, 1].map(inside), first as u8);
        Self {
            weapons: [one, other, first_under.0, second_under.0],
            loaded: [first_loaded, second_loaded, first_under.1, second_under.1],
            magazines,
            shells,
            ranged: [0; PLACES],
            finder: Finder::default(),
            out: first,
            raised: 0,
            lowered: 0,
            crowded: 0,
            returning: 0,
            aimed: 0,
            lit: false,
            doing: None,
            before: Pressed::default(),
            waiting: false,
            burst: 0,
            pushed: false,
            tapped: false,
            wound_up: false,
            strength: Strength::default(),
            is_weak: false,
            takes: 100,
            canted: false,
            crossing: false,
            swinging: false,
            turning: 0,
            held: 0,
            settling: 0,
            cooling: 0,
            recovering: 0,
            shots: 0,
        }
    }

    /// As its stock is set now, with the sight that is used, and as slow as these hands are.
    fn weapon(&self, index: u8) -> Option<Weapon> {
        let index = usize::from(index);
        let weapon = (*self.weapons.get(index)?)?;
        let weapon = match self.canted && index == usize::from(self.out) {
            true => weapon.canted(),
            false if self.loaded[index].aside => weapon,
            false => weapon.magnified(),
        };
        let weapon = match self.loaded[index].flipped {
            true => weapon.flipped(),
            false => weapon,
        };
        // A tube is a part of its gun.
        let inside = self.loaded[index].magazine;
        let inside = inside.filter(|_| matches!(weapon.loading, Loading::Magazines { .. }));
        Some(weapon.holding(inside).slowed(self.takes))
    }

    /// From now on everything takes so long, in percent. What has begun ends as it would have.
    pub(super) fn fumble(&mut self, takes: u16) {
        if self.takes == takes {
            return;
        }
        self.with_eye_there(|hands| hands.takes = takes);
    }

    /// Change something, and leave the eye as near to the sights as it is.
    fn with_eye_there(&mut self, change: impl FnOnce(&mut Self)) {
        let aimed = self.aimed();
        change(self);
        let steps = self.weapon(self.out).map_or(1, |w| w.aim_steps.max(1));
        self.aimed = (aimed * f32::from(steps)).round() as u16;
    }

    /// Whether the weapon that is out has a second sight at its side.
    pub fn has_canted(&self) -> bool {
        self.weapon(self.out)
            .is_some_and(|weapon| weapon.canted.is_some())
    }

    /// How far it is rolled over from the first sight to the second one, from 0 to 1.
    pub fn canted(&self) -> f32 {
        let part = match self.doing {
            Some(Doing {
                stage: Stage::Cant,
                done,
                takes,
            }) => f32::from(done) / f32::from(takes),
            _ => 0.0,
        };
        if self.canted { 1.0 - part } else { part }
    }

    /// Whether the weapon that is out has a magnifier.
    pub fn has_magnifier(&self) -> bool {
        self.weapon(self.out)
            .is_some_and(|weapon| weapon.magnifier.is_some())
    }

    /// How far that is swung aside, from 0, behind the sight, to 1.
    pub fn aside(&self) -> f32 {
        let part = match self.doing {
            Some(Doing {
                stage: Stage::Swing,
                done,
                takes,
            }) => f32::from(done) / f32::from(takes),
            _ => 0.0,
        };
        let aside = self.loaded[usize::from(self.out)].aside;
        if aside { 1.0 - part } else { part }
    }

    /// Whether the stock of the weapon that is out is set the other way.
    pub fn is_flipped(&self) -> bool {
        self.loaded[usize::from(self.out)].flipped
    }

    /// The weapon that is out, or is being put away.
    pub fn out(&self) -> u8 {
        self.out % 2
    }

    /// How far it has been taken out, from 0 to 1.
    pub fn raised(&self) -> f32 {
        f32::from(self.raised) / f32::from(OUT)
    }

    /// How far it is lowered for sprinting, from 0 to 1.
    pub fn lowered(&self) -> f32 {
        f32::from(self.lowered) / f32::from(LOWERS)
    }

    /// Lower it by one step, or bring it up.
    pub(super) fn lower(&mut self, sprints: bool) {
        if sprints && self.is_aside() {
            // It is only looked at. First it comes back.
            self.break_off();
        }
        self.lowered = match sprints {
            true if self.settling > 0 => self.lowered,
            true => (self.lowered + 1).min(LOWERS),
            false => self.lowered.saturating_sub(1),
        };
    }

    /// Something throws the eye off the sights. It has to find them again.
    pub(crate) fn is_shaken(&mut self) {
        self.aimed = 0;
    }

    /// How near the eye is to its sights, from 0, at the hip, to 1.
    pub fn aimed(&self) -> f32 {
        let steps = self.weapon(self.out).map_or(1, |w| w.aim_steps.max(1));
        // It can have another magazine in it than a moment ago.
        (f32::from(self.aimed) / f32::from(steps)).min(1.0)
    }

    /// Whether a torch or a laser on it would be on.
    pub fn is_lit(&self) -> bool {
        self.lit
    }

    /// How much further off an enemy sees who holds it.
    pub(crate) fn seen(&self) -> f32 {
        let weapon = self.weapon(self.out).filter(|_| self.lit);
        weapon.map_or(1.0, |weapon| f32::from(weapon.seen) / 100.0)
    }

    /// What is in one of the weapons.
    pub fn loaded(&self, weapon: u8) -> Option<Loaded> {
        self.weapon(weapon)?;
        Some(self.loaded[usize::from(weapon)])
    }

    /// The number of the position that the selector of the weapon that is out is in, from 0.
    pub fn position(&self) -> usize {
        let weapon = self.weapon(self.out);
        let turned = self.loaded[usize::from(self.out)].turned;
        weapon.map_or(0, |weapon| weapon.position(turned))
    }

    /// How the first sight of the weapon that is out is set, from 0.
    pub fn setting(&self) -> u8 {
        let out = usize::from(self.out);
        let settings = self.weapons[out].map_or(1, |weapon| weapon.settings);
        self.loaded[out].set % settings.max(1)
    }

    /// How that one fires there.
    pub fn mode(&self) -> Option<Mode> {
        let turned = self.loaded[usize::from(self.out)].turned;
        Some(self.weapon(self.out)?.mode(turned))
    }

    pub fn magazines(&self) -> &Magazines {
        &self.magazines
    }

    /// The one that can be seen: in the weapon that is out or, while it is on its way in, in
    /// the hand.
    pub fn magazine(&self) -> Option<Magazine> {
        let weapon = self.weapon(self.out)?;
        if self.doing.is_some_and(|d| d.stage == Stage::MagazineIn) {
            return self.coming(&weapon);
        }
        self.loaded[usize::from(self.out)].magazine
    }

    /// Whether the last shot pushed the trigger forward again, against the finger on it.
    pub fn is_pushed(&self) -> bool {
        self.pushed
    }

    pub fn doing(&self) -> Option<Doing> {
        self.doing
    }

    /// How much of the last shot's jump is left in the gun, from 1 to 0.
    pub fn recoiling(&self) -> f32 {
        self.weapon(self.out).map_or(0.0, |weapon| {
            f32::from(self.recovering) / f32::from(weapon.recoil.recover.max(1))
        })
    }

    /// How many degrees above the middle of the view the gun still points, and so shoots.
    pub fn above(&self) -> f32 {
        let weapon = self.weapon(self.out);
        let up = weapon.map_or(0, |weapon| i32::from(weapon.recoil.up));
        Turn::degrees(up) * self.recoiling()
    }

    /// Whether what is out is only swung, and no gun.
    pub fn is_swung(&self) -> bool {
        self.weapon(self.out).is_some_and(|w| w.swing.is_some())
    }

    pub(crate) fn step(&mut self, command: &Command, events: &mut Vec<Event>) -> Option<Shot> {
        let other = command.weapon != self.out() && self.weapon(command.weapon).is_some();
        let out = self.weapon(self.out);
        let part = |steps: u16| OUT.div_ceil(steps.max(1));
        if other {
            let part = part(out.map_or(1, |weapon| weapon.stow));
            self.raised = self.raised.saturating_sub(part);
        } else {
            let part = part(out.map_or(1, |weapon| weapon.draw));
            self.raised = self.raised.saturating_add(part).min(OUT);
        }
        let ready = !other && self.raised == OUT && self.lowered == 0;
        self.lit = command.light && self.raised > 0;
        let shot = self.handle(command, ready, events);
        match self.weapon(self.out) {
            Some(weapon) if command.aiming && ready && self.has_room() && !self.is_aside() => {
                self.aimed = (self.aimed + 1).min(weapon.aim_steps.max(1));
            }
            _ => self.aimed = self.aimed.saturating_sub(1),
        }
        if other && self.raised == 0 {
            self.swap(command.weapon);
        }
        shot
    }

    /// From now on this is carried to load guns with, and these magazines and tubes are in the weapons,
    /// with the kinds of rounds that are ready to fire. What is in the hands just then stays.
    pub(crate) fn restock(
        &mut self,
        magazines: impl IntoIterator<Item = Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
        chambers: [Option<u8>; 2],
    ) {
        self.magazines.restock(magazines, self.doing.is_some());
        self.set_shells(shells);
        for (place, (magazine, chamber)) in (0u8..).zip(inside.into_iter().zip(chambers)) {
            let Some(weapon) = self.weapon(place) else {
                continue;
            };
            let loaded = &mut self.loaded[usize::from(place)];
            // A tube is a part of its gun, and never gone.
            let is_tube = matches!(weapon.loading, Loading::Shells { .. });
            let magazine = magazine.or(loaded.magazine.filter(|_| is_tube));
            let magazine = magazine.filter(|_| weapon.swing.is_none());
            let now = loaded.reloaded(magazine, chamber);
            if *loaded == now {
                continue;
            }
            *loaded = now;
            let begun = self.doing.map(|doing| doing.stage);
            if place == self.out && begun.is_some_and(|stage| stage != Stage::Strike) {
                // It is not the gun any more that this was begun with.
                self.break_off();
            }
        }
    }

    /// From now on there is this weapon in one of the two places, or none, with what is in it.
    /// If that is where the one in the hands was, the new one still has to be taken out.
    pub(crate) fn carry(
        &mut self,
        place: u8,
        carried: Option<(Weapon, Loaded)>,
        under: Option<Weapon>,
    ) {
        let i = usize::from(place);
        if i >= 2 {
            return;
        }
        self.hang(i, under);
        self.weapons[i] = carried.map(|(weapon, _)| weapon);
        self.ranged[i] = 0;
        self.loaded[i] =
            carried.map_or_else(Loaded::default, |(weapon, loaded)| loaded.for_a(&weapon));
        if place == self.out() {
            self.doing = None;
            (self.raised, self.cooling) = (0, 0);
            self.swap(place);
        }
        // Empty hands take what there is.
        if self.weapon(self.out).is_none()
            && let Some(other) = self.weapons[..2].iter().position(Option::is_some)
        {
            self.raised = 0;
            self.swap(other as u8);
        }
    }

    /// Whether the weapon that is out has a bolt that is worked by hand after each shot.
    pub fn has_bolt(&self) -> bool {
        self.weapon(self.out)
            .is_some_and(|weapon| weapon.has_bolt())
    }

    /// Whether the gun is held aside: it takes both hands, and the eyes, to load it or to
    /// look at it.
    pub fn is_aside(&self) -> bool {
        let stage = self.doing.map(|doing| doing.stage);
        stage.is_some_and(|stage| {
            !matches!(
                stage,
                Stage::Pump | Stage::Adjust | Stage::Cant | Stage::Swing
            )
        })
    }

    /// The same without the magazines and rounds in the backpack, which nobody else sees.
    pub(super) fn as_seen(&self) -> Self {
        Self {
            magazines: Magazines::default(),
            shells: [0; KINDS],
            ..*self
        }
    }

    /// Everything about them as numbers, to compare them by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self {
            weapons,
            loaded,
            magazines,
            shells,
            ranged,
            finder,
            out,
            raised,
            lowered,
            crowded,
            returning,
            aimed,
            lit,
            doing,
            before,
            waiting,
            burst,
            pushed,
            tapped,
            wound_up,
            strength,
            is_weak,
            takes,
            canted,
            crossing,
            swinging,
            turning,
            held,
            settling,
            cooling,
            recovering,
            shots,
        } = self;
        let Pressed {
            fire,
            aiming,
            mode,
            look_over,
            count,
            chamber,
            adjust,
            canted: cants,
            magnifier: swings,
            fold,
            strike,
            under,
        } = before;
        let weapons = weapons
            .iter()
            .flat_map(|weapon| weapon.map_or([0; Weapon::NUMBERS], |weapon| weapon.numbers()));
        let loaded = loaded.iter().zip(ranged).flat_map(|(loaded, ranged)| {
            let is = [loaded.chambered, loaded.spent].map(u32::from);
            let magazine = loaded.magazine.map_or(0, Magazine::number);
            let mixed = loaded
                .magazine
                .map_or(0, |magazine| magazine.mixed.number());
            let burden = loaded.magazine.map_or(0, Magazine::burden);
            [
                is[0],
                is[1],
                u32::from(loaded.turned)
                    | u32::from(loaded.flipped) << 8
                    | u32::from(loaded.aside) << 9
                    | u32::from(loaded.cleared) << 10,
                u32::from(loaded.set) | u32::from(*ranged) << 8,
                magazine,
                mixed,
                burden,
                u32::from(loaded.round),
                u32::from(loaded.last),
            ]
        });
        let doing = doing.map_or([0; 2], |d| [d.stage as u32 + 1, u32::from(d.done)]);
        let looks = [
            look_over, count, chamber, adjust, fold, strike, wound_up, is_weak, canted, crossing,
            cants, swinging, swings, under,
        ];
        let looks = looks
            .into_iter()
            .zip(0..)
            .map(|(is, n)| u32::from(*is) << n);
        [fire, aiming, mode, waiting, tapped, lit, pushed]
            .map(|is| u32::from(*is))
            .into_iter()
            .chain([looks.sum()])
            .chain([*strength as u32, i32::from(*turning) as u32])
            .chain([u32::from(*out), u32::from(*burst), *shots])
            .chain([*raised, *lowered, *crowded, *returning, *aimed, *held].map(u32::from))
            .chain([*settling, *cooling, *recovering, *takes].map(u32::from))
            .chain(shells.map(u32::from))
            .chain(doing)
            .chain(loaded)
            .chain(weapons)
            .chain(magazines.numbers())
            .chain(self.finds().map(|_| finder.number()))
    }
}

/// A weapon comes loaded with the kind of round that most is carried of for it, and with its
/// usual one if nothing is.
fn loaded_first(mut weapon: Weapon, magazines: &Magazines, shells: &[u16; KINDS]) -> Weapon {
    let carried = |round: &Round| match weapon.loading {
        Loading::Shells { .. } => shells.get(usize::from(round.kind)).map_or(0, |&n| n.into()),
        Loading::Magazines { .. } => magazines
            .iter()
            .filter(|m| m.kind == weapon.magazine.kind && m.round == round.kind)
            .map(|m| u32::from(m.rounds))
            .sum::<u32>(),
    };
    let rounds = weapon.rounds.iter().flatten();
    // Of two with as much, the one that comes first.
    let most = rounds.rev().max_by_key(|round| carried(round));
    if let Some(round) = most.filter(|round| carried(round) > 0) {
        weapon.magazine.round = round.kind;
    }
    weapon
}

wire!(struct Loaded { chambered, spent, magazine, round, last, cleared, turned, set, flipped, aside });
wire!(struct Pressed { fire, aiming, mode, look_over, count, chamber, adjust, canted, magnifier, fold, strike, under });
wire!(struct Hands { weapons, loaded, magazines, shells, ranged, finder, out, raised, lowered, crowded, returning, aimed, lit, doing, before, waiting, tapped, wound_up, strength, is_weak, takes, canted, crossing, swinging, turning, burst, pushed, held, settling, cooling, recovering, shots });

#[cfg(test)]
mod tests {
    use super::range::PISTOL;

    const DRAW: u16 = PISTOL.draw;
    const STOW: u16 = PISTOL.stow;
    use super::*;

    const LIGHT: Option<Weapon> = Some(PISTOL);
    const HEAVY: Option<Weapon> = Some(Weapon {
        aim_steps: 20,
        ..PISTOL
    });

    fn hands(weapons: [Option<Weapon>; 2]) -> Hands {
        Hands::new(&Loadout {
            weapons,
            ..Default::default()
        })
    }

    fn steps(hands: &mut Hands, count: u16, weapon: u8, aiming: bool) {
        for _ in 0..count {
            let command = Command {
                weapon,
                aiming,
                ..Default::default()
            };
            hands.step(&command, &mut Vec::new());
        }
    }

    #[test]
    fn bigger_guns_take_longer_to_aim() {
        for (weapon, needed) in [(LIGHT, 10), (HEAVY, 20)] {
            let mut hands = hands([weapon, None]);
            steps(&mut hands, DRAW, 0, false);
            steps(&mut hands, needed - 1, 0, true);
            assert!(hands.aimed() < 1.0);
            steps(&mut hands, 5, 0, true);
            assert_eq!(hands.aimed(), 1.0);
            steps(&mut hands, needed, 0, false);
            assert_eq!(hands.aimed(), 0.0);
        }
    }

    #[test]
    fn handy_people_are_quicker_and_steadier() {
        let hands = |points| {
            let stats = Stats::new([3, points, 3, 3, 3, 3]).unwrap();
            let weapons = [HEAVY, None];
            Hands::new(&Loadout {
                weapons,
                stats,
                ..Default::default()
            })
        };
        let [plain, handy] = [Stats::FIRST, Stats::MOST].map(|points| hands(points).weapon(0));
        let (plain, handy) = (plain.unwrap(), handy.unwrap());
        assert_eq!(Some(plain), HEAVY);
        assert_eq!((plain.aim_steps, handy.aim_steps), (20, 15));
        assert!(handy.draw < plain.draw && handy.recoil.up < plain.recoil.up);
        assert!(handy.spread[0] < plain.spread[0] && handy.loading != plain.loading);
        assert_eq!(
            handy.between_shots, plain.between_shots,
            "that is the gun's"
        );
        assert_eq!(handy.rounds, plain.rounds);
    }

    #[test]
    fn a_gun_begins_with_the_magazine_that_is_in_it() {
        let magazine = |rounds| Magazine {
            rounds,
            id: Some(4),
            ..PISTOL.magazine
        };
        let inside = |begins| {
            let hands = Hands::new(&Loadout {
                weapons: [LIGHT, None],
                begins: [begins, Begins::Full],
                ..Default::default()
            });
            let loaded = hands.loaded(0).unwrap();
            (loaded.chambered, loaded.magazine.map(|m| (m.rounds, m.id)))
        };
        let holds = PISTOL.magazine.rounds;
        assert_eq!(inside(Begins::Full), (true, Some((holds - 1, None))));
        let with = |rounds| inside(Begins::With(Some(magazine(rounds))));
        assert_eq!(with(3), (true, Some((2, None))), "one is ready to fire");
        assert_eq!(with(0), (false, Some((0, None))));
        assert_eq!(inside(Begins::With(None)), (false, None));
    }

    #[test]
    fn a_magazine_put_in_by_hand_breaks_off_a_reload() {
        let spare = Magazine {
            rounds: 2,
            id: Some(1),
            ..PISTOL.magazine
        };
        let mut hands = Hands::new(&Loadout {
            weapons: [LIGHT, None],
            begins: [Begins::With(None); 2],
            magazines: Magazines::new([spare]),
            ..Default::default()
        });
        steps(&mut hands, DRAW, 0, false);
        for reload in [true, false, false] {
            let command = Command {
                reload,
                ..Default::default()
            };
            hands.step(&command, &mut Vec::new());
        }
        assert!(hands.doing().is_some());
        // The same as before changes nothing.
        let ready = [0, 1].map(|place| hands.loaded(place)?.ready());
        hands.restock([spare], [0; KINDS], [None; 2], ready);
        assert!(hands.doing().is_some());
        hands.restock([], [0; KINDS], [Some(spare), None], ready);
        assert!(hands.doing().is_none());
        let loaded = hands.loaded(0).unwrap();
        assert_eq!(loaded.magazine.map(|m| (m.rounds, m.id)), Some((2, None)));
        assert!(!loaded.chambered, "the slide is still back");
        assert_eq!(hands.magazines().iter().count(), 0);
    }

    #[test]
    fn changing_weapons_ends_aiming() {
        let mut hands = hands([HEAVY, LIGHT]);
        steps(&mut hands, 60, 0, true);
        steps(&mut hands, STOW, 1, true);
        assert_eq!((hands.out(), hands.raised(), hands.aimed()), (1, 0.0, 0.0));
        steps(&mut hands, DRAW - 1, 1, true);
        assert_eq!(hands.aimed(), 0.0, "not before it is out");
        steps(&mut hands, 10, 1, true);
        assert_eq!(hands.aimed(), 1.0);
    }

    #[test]
    fn each_gun_takes_its_own_time_to_come_out_and_go_away() {
        let slow = Some(Weapon {
            draw: 45,
            stow: 36,
            ..PISTOL
        });
        let mut hands = hands([LIGHT, slow]);
        steps(&mut hands, DRAW, 0, false);
        assert_eq!(hands.raised(), 1.0);
        steps(&mut hands, STOW + 44, 1, false);
        assert!(hands.out() == 1 && hands.raised() < 1.0);
        steps(&mut hands, 1, 1, false);
        assert_eq!(hands.raised(), 1.0);
        steps(&mut hands, 35, 0, false);
        assert_eq!(hands.out(), 1);
        steps(&mut hands, 1, 0, false);
        assert_eq!((hands.out(), hands.raised()), (0, 0.0));
    }

    /// Whoever changes their mind has the first gun back in the time it was on its way.
    #[test]
    fn a_change_can_be_called_off() {
        let mut hands = hands([LIGHT, HEAVY]);
        steps(&mut hands, DRAW, 0, false);
        steps(&mut hands, STOW / 2, 1, false);
        steps(&mut hands, DRAW, 0, false);
        assert_eq!((hands.out(), hands.raised()), (0, 1.0));
    }

    #[test]
    fn another_gun_can_be_carried_later() {
        let numbers = |hands: &Hands| hands.numbers().collect::<Vec<_>>();
        let found = HEAVY.map(|weapon| (weapon, Loaded::with(weapon.magazine)));
        let mut hands = hands([LIGHT, None]);
        steps(&mut hands, DRAW, 0, false);
        let before = numbers(&hands);
        hands.carry(1, found, None);
        assert_ne!(numbers(&hands), before);
        assert_eq!((hands.out(), hands.raised()), (0, 1.0), "it stays out");
        steps(&mut hands, STOW + DRAW, 1, false);
        assert_eq!((hands.out(), hands.raised()), (1, 1.0));

        // In place of the one in the hands, it has to be taken out first.
        let left = hands.loaded(1);
        hands.carry(1, LIGHT.map(|weapon| (weapon, left.unwrap())), None);
        assert_eq!((hands.out(), hands.raised()), (1, 0.0));
        steps(&mut hands, DRAW, 1, false);
        assert_eq!((hands.raised(), hands.loaded(1)), (1.0, left));

        // Put away for good, the other one comes out by itself.
        hands.carry(1, None, None);
        assert_eq!((hands.out(), hands.raised()), (0, 0.0));
        hands.carry(0, None, None);
        steps(&mut hands, DRAW, 0, true);
        assert_eq!((hands.loaded(0), hands.aimed()), (None, 0.0));
        hands.carry(1, found, None);
        steps(&mut hands, DRAW, 0, false);
        assert_eq!((hands.out(), hands.raised()), (1, 1.0));
        hands.carry(7, found, None);
    }

    /// The same gun with another barrel takes the same magazines, but not with the same rounds.
    #[test]
    fn a_gun_of_another_calibre_leaves_what_it_cannot_fire() {
        let wide = |round: Round| Round { kind: 1, ..round };
        let changed = Weapon {
            rounds: PISTOL.rounds.map(|round| round.map(wide)),
            magazine: Magazine {
                round: 1,
                ..PISTOL.magazine
            },
            ..PISTOL
        };
        let spare = |round, rounds| Magazine {
            round,
            rounds,
            ..PISTOL.magazine
        };
        let mut hands = Hands::new(&Loadout {
            weapons: [LIGHT, None],
            magazines: Magazines::new([spare(0, 5), spare(1, 2)]),
            ..Loadout::default()
        });
        steps(&mut hands, DRAW, 0, false);
        // Its magazine came out before the barrel, and the round that was ready did not.
        let ready = Loaded {
            magazine: None,
            ..hands.loaded(0).unwrap()
        };
        assert!(ready.chambered);
        hands.carry(0, Some((changed, ready)), None);
        assert!(!hands.loaded(0).unwrap().chambered, "it is no use now");
        steps(&mut hands, DRAW, 0, false);
        let mut events = Vec::new();
        let press = |reload| Command {
            reload,
            ..range::NOTHING
        };
        for i in 0..200 {
            hands.step(&press(i < 3), &mut events);
        }
        let loaded = hands.loaded(0).unwrap();
        let inside = loaded.magazine.map(|m| (m.round, m.rounds));
        assert_eq!(
            (loaded.chambered, loaded.round, inside),
            (true, 1, Some((1, 1)))
        );
        let left = hands.magazines().iter().map(|m| (m.round, m.rounds));
        assert!(left.eq([(0, 5)]), "the fuller one is for the other barrel");

        // With one of those still in it, which cannot happen, it is as good as empty.
        let wrong = Loaded::with(spare(0, 5));
        hands.carry(0, Some((changed, wrong)), None);
        let now = hands.loaded(0).unwrap();
        assert_eq!((now.chambered, now.magazine), (false, None));
    }

    #[test]
    fn a_trigger_that_is_held_counts_for_the_checksum() {
        let numbers = |hands: &Hands| hands.numbers().collect::<Vec<_>>();
        let mut held = hands([Some(range::DOUBLE), None]);
        steps(&mut held, DRAW, 0, false);
        held.step(&range::FIRE, &mut Vec::new());
        assert!(held.is_pushed());
        let let_go = Hands {
            pushed: false,
            ..held
        };
        assert_ne!(numbers(&held), numbers(&let_go));
        let plain = Weapon {
            again: None,
            ..range::DOUBLE
        };
        let [with, without] = [range::DOUBLE, plain].map(|gun| numbers(&hands([Some(gun), None])));
        assert_ne!(with, without);
    }

    #[test]
    fn what_is_not_there_cannot_be_used() {
        let mut empty = hands([None, None]);
        steps(&mut empty, 60, 1, true);
        assert_eq!((empty.out(), empty.aimed()), (0, 0.0));
        let mut one = hands([None, LIGHT]);
        assert_eq!(one.out(), 1);
        for weapon in [0, 2, 255] {
            steps(&mut one, 60, weapon, false);
            assert_eq!((one.out(), one.raised()), (1, 1.0));
        }
    }
}
