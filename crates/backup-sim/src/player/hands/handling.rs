//! Firing, loading, checking what is loaded and looking a gun over.

use super::striking::Strength;
use super::weapon::{Loading, Mode, Recoil, Weapon};
use super::{Hands, Loaded, Magazine, Pressed, Shot};
use crate::protocol::{Command, Event, Why};
use crate::wire::wire;

/// The key to reload checks what is loaded instead when it is held for this many steps.
const CHECK_AFTER: u16 = 18;
/// Held on after that, or since another weapon was out, it does nothing more.
const TAKEN: u16 = CHECK_AFTER + 1;
/// Steps to bring a gun that was held aside back in line, before it can fire.
pub const SETTLES: u16 = 7;
/// Looking a gun over from both sides.
const LOOKING_OVER: u16 = 150;
/// Opening it a little to see what is in the chamber.
const PEEKING: u16 = 72;
/// Setting its sight in another way.
const ADJUSTING: u16 = 30;
/// Rolling it over from one sight to the other.
const CANTING: u16 = 15;
/// Swinging a magnifier aside, or back.
const SWINGING: u16 = 18;
/// The bit of what its sight is set to that says that its magnifier is aside.
const ASIDE: u8 = 7;

/// What hands do with a gun beside firing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    MagazineOut,
    MagazineIn,
    SlideForward,
    /// One shell goes into the tube.
    Shell,
    /// The pump goes back and forth, or a bolt that is worked by hand. The gun stays where it
    /// points.
    Pump,
    /// Looking how much is loaded.
    Check,
    LookOver,
    /// The same, but counting them.
    Count,
    /// Looking what is in the chamber.
    Chamber,
    /// The other hand goes to the sight and sets it. The gun stays where it points.
    Adjust,
    /// The gun is rolled over, from its first sight to the second one or back.
    Cant,
    /// The magnifier is swung aside, or back behind the sight. The gun stays where it points.
    Swing,
    /// The stock is folded, or opened again.
    Fold,
    /// Somebody is struck with it.
    Strike,
}

impl Stage {
    /// Whether it is part of a reload, and not only a look.
    pub(super) fn loads(self) -> bool {
        match self {
            Self::MagazineOut | Self::MagazineIn | Self::SlideForward | Self::Shell => true,
            Self::Pump
            | Self::Check
            | Self::LookOver
            | Self::Count
            | Self::Chamber
            | Self::Adjust
            | Self::Cant
            | Self::Swing
            | Self::Fold
            | Self::Strike => false,
        }
    }

    fn only_looks(self) -> bool {
        !self.loads() && !matches!(self, Self::Pump | Self::Cant | Self::Swing | Self::Strike)
    }
}

/// A stage that has begun. Nothing about the gun changes until it is finished, so if it is
/// interrupted, the gun stays as the last finished stage left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Doing {
    pub stage: Stage,
    /// Steps it has taken so far, and will take in all.
    pub done: u16,
    pub takes: u16,
}

impl Loaded {
    /// The first round comes out of the magazine.
    pub fn with(magazine: Magazine) -> Self {
        let mut loaded = Self {
            magazine: Some(Magazine {
                id: None,
                ..magazine
            }),
            round: magazine.round,
            last: magazine.round,
            ..Self::default()
        };
        loaded.chamber();
        loaded
    }

    /// As a gun was left, with this magazine or tube, and the kind of round that is ready to fire. Nothing
    /// goes in there by itself.
    pub fn left(weapon: &Weapon, magazine: Option<Magazine>, chamber: Option<u8>) -> Self {
        let last = magazine.map_or(weapon.magazine.round, |magazine| {
            magazine.top().unwrap_or(magazine.round)
        });
        let magazine = magazine.map(|magazine| Magazine {
            id: None,
            ..magazine
        });
        Self {
            chambered: chamber.is_some(),
            cleared: chamber.is_none(),
            magazine,
            round: chamber.unwrap_or(last),
            last,
            ..Self::default()
        }
    }

    /// The same with whatever magazine there is for a weapon, or none.
    pub fn of(weapon: &Weapon, magazine: Option<Magazine>) -> Self {
        let empty = Self {
            round: weapon.magazine.round,
            last: weapon.magazine.round,
            ..Self::default()
        };
        magazine.map_or(empty, Self::with)
    }

    /// How many positions its selector and its sight were turned on, and 1 if its stock is set
    /// the other way. The highest bit of the second one says that its magnifier is aside.
    pub fn dials(&self) -> [u8; 3] {
        [
            self.turned,
            self.set | u8::from(self.aside) << ASIDE,
            self.flipped.into(),
        ]
    }

    /// With the stock like this, if it folds.
    pub fn with_stock(self, flipped: bool, weapon: &Weapon) -> Self {
        Self {
            flipped: flipped && weapon.fold.is_some(),
            ..self
        }
    }

    /// With those turned on so far. A gun that was left on safe begins with the first way to fire.
    pub fn dialled(self, [turned, set, flipped]: [u8; 3], weapon: &Weapon) -> Self {
        let is_safe = weapon.mode(turned) == Mode::Safe;
        let turned = if is_safe { 0 } else { turned };
        self.set_to([turned, set, flipped], weapon)
    }

    /// With those turned on so far, and still on safe if it was.
    pub fn set_to(self, [turned, set, flipped]: [u8; 3], weapon: &Weapon) -> Self {
        // It may have other parts now, or have been written down wrongly.
        Self {
            turned: turned % weapon.positions(),
            set: (set & !(1 << ASIDE)) % weapon.settings.max(1),
            aside: set >> ASIDE != 0 && weapon.magnifier.is_some(),
            flipped: flipped != 0 && weapon.fold.is_some(),
            ..self
        }
    }

    /// With another magazine in it, or none. What is ready to fire stays.
    pub fn holding(self, magazine: Option<Magazine>) -> Self {
        let magazine = magazine.map(|magazine| Magazine {
            id: None,
            ..magazine
        });
        let new = magazine.filter(|_| magazine != self.magazine);
        let last = new.map_or(self.last, |new| new.top().unwrap_or(new.round));
        Self {
            magazine,
            last,
            ..self
        }
    }

    /// The same with the tube of this weapon, which may hold more or fewer now. The kinds of
    /// the shells that have no room in it any more are returned, the last that went in first.
    pub fn in_tube_of(mut self, weapon: &Weapon) -> (Self, Vec<u8>) {
        let mut out = Vec::new();
        let Loading::Shells { .. } = weapon.loading else {
            return (self, out);
        };
        if let Some(tube) = &mut self.magazine {
            tube.holds = weapon.magazine.holds;
            while tube.rounds > tube.holds {
                out.extend(tube.pop());
            }
        }
        (self, out)
    }

    /// Without whatever it cannot fire or be loaded with, now that it has other parts.
    pub(super) fn for_a(self, weapon: &Weapon) -> Self {
        let takes = |magazine: &Magazine| match weapon.loading {
            Loading::Magazines { .. } => weapon.takes(*magazine),
            Loading::Shells { .. } => true,
        };
        Self {
            chambered: self.chambered && weapon.fires(self.round),
            magazine: self.magazine.filter(takes),
            flipped: self.flipped && weapon.fold.is_some(),
            ..self
        }
        .in_tube_of(weapon)
        .0
    }

    fn chamber(&mut self) {
        self.chambered = false;
        self.cleared = false;
        if let Some(round) = self.magazine.as_mut().and_then(Magazine::pop) {
            self.chambered = true;
            self.round = round;
        }
    }

    /// With this magazine or tube in it, and this kind of round ready to fire, or none.
    pub(super) fn reloaded(self, magazine: Option<Magazine>, chamber: Option<u8>) -> Self {
        let now = self.ready();
        let mut loaded = self.holding(magazine);
        if now != chamber {
            loaded.chambered = chamber.is_some();
            loaded.cleared = chamber.is_none();
            loaded.spent = self.spent && chamber.is_none();
            loaded.round = chamber.unwrap_or(self.round);
        }
        loaded
    }

    /// The kind of round that is ready to fire.
    pub fn ready(&self) -> Option<u8> {
        self.chambered.then_some(self.round)
    }

    fn rounds(&self) -> u8 {
        self.magazine.map_or(0, |magazine| magazine.rounds)
    }
}

impl Hands {
    /// Whether there is something to be done with the gun, for which it cannot be lowered.
    pub(crate) fn is_busy(&self) -> bool {
        let does = self.doing.is_some_and(|doing| !doing.stage.only_looks());
        does || self.waiting
            || self.tapped
            || self.wound_up
            || self.burst > 0
            || self.held == CHECK_AFTER
    }

    /// Whether a magazine or shells are on their way into the gun.
    pub(crate) fn is_loading(&self) -> bool {
        let loads = |stage| matches!(stage, Stage::MagazineOut | Stage::MagazineIn | Stage::Shell);
        self.doing.is_some_and(|doing| loads(doing.stage))
    }

    /// Do with the weapon what the command says. `ready` is whether it is out.
    pub(super) fn handle(
        &mut self,
        command: &Command,
        ready: bool,
        events: &mut Vec<Event>,
    ) -> Option<Shot> {
        let Pressed {
            fire,
            aiming,
            mode,
            look_over,
            count,
            chamber,
            adjust,
            canted,
            magnifier,
            fold,
            strike,
            under,
        } = self.before;
        self.before = Pressed {
            fire: command.fire,
            aiming: command.aiming,
            mode: command.mode,
            look_over: command.look_over,
            count: command.count,
            chamber: command.chamber,
            adjust: command.adjust,
            canted: command.canted,
            magnifier: command.magnifier,
            fold: command.fold,
            strike: command.strike,
            under: command.under,
        };
        self.waiting |= command.fire && !fire;
        // One that comes near the end of another follows it.
        let too_soon = self.is_striking() && self.doing.is_some_and(|d| d.done < d.lands());
        self.wound_up |= command.strike && !strike && !too_soon;
        self.cooling = self.cooling.saturating_sub(1);
        self.settling = self.settling.saturating_sub(1);
        let above = self.recovering;
        self.recovering = self.recovering.saturating_sub(1);
        self.press(command);

        let Some(weapon) = self.weapon(self.out) else {
            if self.waiting || self.tapped || self.wound_up {
                events.push(Event::Refused { why: Why::NoWeapon });
            }
            (self.waiting, self.tapped, self.wound_up) = (false, false, false);
            return None;
        };
        if !ready {
            self.break_off();
            (self.burst, self.crossing, self.swinging) = (0, false, false);
            self.let_go(&weapon);
            return None;
        }
        if self.reach_beneath(command, under, events) {
            return None;
        }
        if command.mode && !mode {
            self.change_mode(&weapon, events);
        }
        let adjusts = command.adjust && !adjust;
        if adjusts && weapon.settings < 2 {
            let why = Why::NothingToSet;
            events.push(Event::Refused { why });
        }
        // It only matters to an eye at the sights.
        self.crossing |= command.canted && !canted && weapon.canted.is_some();
        self.crossing &= command.aiming;
        self.swinging |= command.magnifier && !magnifier && weapon.magnifier.is_some();
        self.turn(command, &weapon);
        self.elevate(command, &weapon, events);
        if self.wound_up && self.strength == Strength::Lying {
            self.wound_up = false;
            events.push(Event::Refused { why: Why::Lying });
        }
        let stage = self.doing.map(|doing| doing.stage);
        if self.wound_up && stage.is_some_and(|stage| stage.only_looks() || stage.loads()) {
            self.break_off();
        }
        let folds = command.fold && !fold;
        if folds && weapon.fold.is_none() {
            let why = Why::NothingToFold;
            events.push(Event::Refused { why });
        }
        // The last one that was pressed.
        let look = [
            (command.look_over && !look_over, Stage::LookOver),
            (command.count && !count, Stage::Count),
            (command.chamber && !chamber, Stage::Chamber),
            (
                (adjusts && weapon.settings > 1) || self.turning != 0,
                Stage::Adjust,
            ),
            (folds && weapon.fold.is_some(), Stage::Fold),
        ];
        let look = look.into_iter().rev().find(|(is, _)| *is);
        let look = look.map(|(_, stage)| stage);
        let looks = self.doing.map(|doing| doing.stage);
        if let Some(looks) = looks.filter(|stage| stage.only_looks()) {
            // One look follows another at once, but the same one is not begun again.
            // A sight can be set with the eye at it.
            let aims = command.aiming && !aiming && looks != Stage::Adjust;
            if aims || look.is_some_and(|look| look != looks) {
                self.break_off();
            }
        }
        let shot = self.fire(command, &weapon, above, events);
        self.go_on(&weapon, events);
        self.begin(look, &weapon, events);
        shot
    }

    /// Take in how far the sight is turned beside the key for it, as long as there is another
    /// setting that way.
    fn turn(&mut self, command: &Command, weapon: &Weapon) {
        if !command.aiming || self.is_striking() || weapon.settings < 2 {
            self.turning = 0;
            return;
        }
        let set = self.inside().set;
        let wanted = self.turning.saturating_add(command.turn.signum());
        let wanted = turned(set, wanted, weapon.settings.max(1));
        self.turning = (i16::from(wanted) - i16::from(set)) as i8;
    }

    /// Take the other weapon, once this one is put away.
    pub(super) fn swap(&mut self, weapon: u8) {
        self.out = weapon;
        (self.aimed, self.recovering, self.settling) = (0, 0, 0);
        // What was pressed was meant for this one. What swings a hammer fires a gun.
        let held = self.before.fire || self.before.strike;
        (self.before.fire, self.before.strike) = (held, held);
        (self.waiting, self.tapped, self.burst) = (false, false, 0);
        self.pushed = false;
        (self.wound_up, self.turning) = (false, 0);
        (self.canted, self.crossing, self.swinging) = (false, false, false);
        self.held = if self.held > 0 { TAKEN } else { 0 };
    }

    fn inside(&mut self) -> &mut Loaded {
        &mut self.loaded[usize::from(self.out)]
    }

    /// Stop what is being done. The gun has to come back in line first if it was held aside.
    pub(super) fn break_off(&mut self) {
        if self.is_aside() {
            self.settling = SETTLES;
        }
        self.doing = None;
    }

    fn change_mode(&mut self, weapon: &Weapon, events: &mut Vec<Event>) {
        let positions = weapon.positions();
        self.burst = 0;
        self.let_go(weapon);
        let inside = self.inside();
        inside.turned = (inside.turned + 1) % positions;
        let mode = weapon.mode(inside.turned);
        events.push(Event::ModeChanged { mode });
    }

    /// Whether the trigger that the last shot pushed forward has been pulled ever since. Whatever
    /// comes between ends that.
    fn keeps_pulling(&mut self, command: &Command, weapon: &Weapon) -> bool {
        if !command.fire || self.doing.is_some() || self.tapped || !self.has_room() {
            self.let_go(weapon);
        }
        self.pushed
    }

    /// The next shot takes a new pull, which does not have to wait any longer than on another
    /// trigger.
    fn let_go(&mut self, weapon: &Weapon) {
        if std::mem::take(&mut self.pushed)
            && let Some(again) = weapon.again
        {
            let longer = again.between_shots.saturating_sub(weapon.between_shots);
            self.cooling = self.cooling.saturating_sub(longer);
        }
    }

    fn fire(
        &mut self,
        command: &Command,
        weapon: &Weapon,
        above: u16,
        events: &mut Vec<Event>,
    ) -> Option<Shot> {
        let inside = *self.inside();
        let mode = weapon.mode(inside.turned);
        let automatic = mode == Mode::Auto;
        let pulls = self.keeps_pulling(command, weapon);
        if pulls && !inside.chambered && self.cooling == 0 {
            // It clicks once when nothing more comes.
            self.let_go(weapon);
            self.waiting = true;
        }
        let more = (automatic && command.fire) || self.burst > 0 || pulls;
        let goes_on = more && inside.chambered && self.doing.is_none() && !self.tapped;
        if !goes_on {
            self.burst = 0;
        }
        if !self.has_room() {
            self.burst = 0;
            if std::mem::take(&mut self.waiting) {
                events.push(Event::Refused { why: Why::NoRoom });
            }
            return None;
        }
        // Holding the trigger does not say again and again that something is missing.
        if !self.waiting && !(goes_on && weapon.is_whole) {
            return None;
        }
        if !weapon.is_whole {
            self.waiting = false;
            events.push(Event::Refused {
                why: Why::Incomplete,
            });
            return None;
        }
        if mode == Mode::Safe {
            self.waiting = false;
            events.push(Event::Refused { why: Why::OnSafe });
            return None;
        }
        // With a pump or such a bolt, there is something to fire once that has been worked.
        let can = inside.chambered || (weapon.is_worked() && inside.rounds() > 0);
        match self.doing.map(|doing| doing.stage) {
            // It waits for these.
            Some(Stage::Pump | Stage::Cant | Stage::Swing | Stage::Strike) => return None,
            Some(stage) if stage.only_looks() || can => self.break_off(),
            // It does not break off a reload: that is what is needed now.
            Some(_) => {
                self.waiting = false;
                events.push(Event::Refused {
                    why: Why::Reloading,
                });
                return None;
            }
            None => {}
        }
        if self.settling > 0 || self.cooling > 0 {
            return None;
        }
        if !inside.chambered {
            if !can {
                self.waiting = false;
                let why = match inside.magazine {
                    None if matches!(weapon.loading, Loading::Shells { .. }) => Why::Empty,
                    None => Why::NoMagazine,
                    Some(magazine) if magazine.rounds > 0 => Why::SlideBack,
                    Some(_) => Why::Empty,
                };
                events.extend([Event::DryFired, Event::Refused { why }]);
            }
            return None;
        }
        if self.burst > 0 {
            // A pull that came during a burst begins another one after it.
            self.burst -= 1;
        } else {
            self.waiting = false;
            self.burst = match mode {
                Mode::Burst(shots) => shots.saturating_sub(1),
                _ => 0,
            };
        }
        let inside = self.inside();
        let inside_round = inside.round;
        if matches!(mode, Mode::Pump | Mode::Bolt) {
            (inside.chambered, inside.spent) = (false, true);
        } else {
            inside.chamber();
            if !weapon.has_drum() {
                events.push(Event::Ejected);
            }
        }
        let last = !inside.chambered && inside.rounds() == 0;
        // Held on, it clicks once when nothing more comes.
        self.waiting |= last && automatic;
        let again = weapon.again.filter(|_| pulls);
        let pushes = weapon.again.filter(|_| mode == Mode::Semi && command.fire);
        self.pushed = pushes.is_some();
        self.cooling = pushes.map_or(weapon.between_shots, |again| again.between_shots);
        let round = weapon.round(inside_round);
        let kick = u32::from(round.kick) * again.map_or(100, |again| again.recoil.into()) / 100;
        let kicks = |much: u16| (u32::from(much) * kick / 100) as u16;
        let recoil = Recoil {
            up: kicks(weapon.recoil.up),
            side: kicks(weapon.recoil.side),
            recover: weapon.recoil.recover,
        };
        self.recovering = weapon.recoil.recover;
        self.shots = self.shots.wrapping_add(1);
        let [hip, aimed] = weapon.spread.map(u32::from);
        let [wider, wider_aimed] = again.map_or([100; 2], |again| again.spread.map(u32::from));
        let (hip, aimed) = (hip * wider / 100, aimed * wider_aimed / 100);
        let steps = u32::from(weapon.aim_steps.max(1));
        let near = u32::from(self.aimed).min(steps);
        let recover = u32::from(weapon.recoil.recover.max(1));
        Some(Shot {
            number: self.shots,
            weapon: self.out,
            recoil,
            round,
            above: (u32::from(weapon.recoil.up) * u32::from(above) / recover) as u16,
            spread: ((hip * (steps - near) + aimed * near) / steps) as u16,
            zero: self.zero(),
            last,
        })
    }

    /// Let what is being done take one more step.
    fn go_on(&mut self, weapon: &Weapon, events: &mut Vec<Event>) {
        let Some(doing) = &mut self.doing else { return };
        doing.done += 1;
        let Doing { stage, done, takes } = *doing;
        if done == doing.lands() {
            self.halfway(stage, weapon, events);
        }
        if self.swings() {
            events.push(Event::Swung);
        }
        if done < takes {
            return;
        }
        events.push(Event::Handled { stage });
        let next = match stage {
            Stage::MagazineOut => {
                if let Some(magazine) = self.inside().magazine.take() {
                    self.magazines.put(magazine);
                }
                Some(Stage::MagazineIn)
            }
            Stage::MagazineIn => {
                let last = self.inside().last;
                let mut magazine = self.magazines.take(|m| weapon.takes(m), last);
                if let Some(magazine) = &mut magazine {
                    self.magazines.takes_place(*magazine);
                    magazine.id = None;
                }
                let inside = self.inside();
                inside.magazine = magazine;
                inside.last = magazine.map_or(last, |magazine| magazine.round);
                let closes = match weapon.is_worked() {
                    // The empty case is still in there.
                    true => Stage::Pump,
                    false => Stage::SlideForward,
                };
                (!self.inside().chambered).then_some(closes)
            }
            Stage::Shell => {
                if let Some(shell) = self.next_shell(weapon) {
                    if let Some(shells) = self.shells.get_mut(usize::from(shell)) {
                        *shells = shells.saturating_sub(1);
                    }
                    let inside = self.inside();
                    inside.last = shell;
                    inside.cleared = false;
                    if let Some(magazine) = &mut inside.magazine {
                        magazine.push(shell);
                    }
                    if weapon.has_drum() && !inside.chambered {
                        inside.chamber();
                    }
                }
                self.next(weapon).ok()
            }
            Stage::SlideForward | Stage::Pump => {
                if !self.inside().chambered {
                    self.inside().chamber();
                }
                None
            }
            Stage::Cant => {
                self.with_eye_there(|hands| hands.canted = !hands.canted);
                None
            }
            Stage::Swing => {
                self.with_eye_there(|hands| {
                    let inside = hands.inside();
                    inside.aside = !inside.aside;
                });
                None
            }
            Stage::Fold => {
                let inside = self.inside();
                inside.flipped = !inside.flipped;
                None
            }
            Stage::Check
            | Stage::LookOver
            | Stage::Count
            | Stage::Chamber
            | Stage::Adjust
            | Stage::Strike => None,
        };
        match next {
            Some(stage) => self.doing = Some(self.beginning(stage, weapon)),
            None => self.break_off(),
        }
    }

    /// The magazine that goes in next, if any helps.
    pub(super) fn coming(&self, weapon: &Weapon) -> Option<Magazine> {
        let last = self.loaded[usize::from(self.out)].last;
        self.magazines.next(|m| weapon.takes(m), last)
    }

    /// A stage with this weapon. A large magazine takes longer than a small one.
    fn beginning(&self, stage: Stage, weapon: &Weapon) -> Doing {
        let doing = Doing::new(stage, weapon);
        let magazine = match stage {
            Stage::MagazineOut => self.loaded[usize::from(self.out)].magazine,
            Stage::MagazineIn => self.coming(weapon),
            _ => None,
        };
        let takes = magazine.map_or(doing.takes, |magazine| magazine.takes(doing.takes));
        Doing { takes, ..doing }
    }

    /// Some things happen in the middle of a stage.
    fn halfway(&mut self, stage: Stage, weapon: &Weapon, events: &mut Vec<Event>) {
        match stage {
            Stage::Check => {
                let inside = *self.inside();
                let seen = inside.magazine.map(|magazine| match weapon.loading {
                    Loading::Magazines { .. } => magazine,
                    // One looks into the chamber of these too.
                    Loading::Shells { .. } => Magazine {
                        holds: magazine.holds + 1,
                        rounds: magazine.rounds + u8::from(inside.chambered),
                        ..magazine
                    },
                });
                events.push(Event::Checked {
                    magazine: seen.map(Magazine::fullness),
                });
            }
            Stage::Count => {
                let magazine = self.inside().magazine;
                events.push(Event::Counted { magazine });
            }
            Stage::Chamber => {
                let inside = *self.inside();
                let round = inside.chambered.then_some(inside.round);
                let spent = inside.spent;
                events.push(Event::ChamberSeen { round, spent });
            }
            Stage::Adjust => {
                let settings = weapon.settings.max(1);
                let turning = std::mem::take(&mut self.turning);
                let inside = self.inside();
                inside.set = match turning {
                    // By the key, it goes round.
                    0 => (inside.set + 1) % settings,
                    by => turned(inside.set, by, settings),
                };
                let setting = inside.set;
                events.push(Event::SightSet { setting });
            }
            Stage::Pump if self.inside().spent => {
                self.inside().spent = false;
                events.push(Event::Ejected);
            }
            _ => {}
        }
    }

    /// Follow the key to reload: a short press goes on with a reload, or begins one, and a
    /// long one checks what is loaded.
    fn press(&mut self, command: &Command) {
        let before = self.held;
        let stage = self.doing.map(|doing| doing.stage);
        let loads = stage.is_some_and(Stage::loads);
        if command.reload && before == 0 && stage.is_some_and(Stage::only_looks) {
            self.break_off();
        }
        self.held = match command.reload {
            // It is being done already, and that takes the press.
            true if loads => TAKEN,
            true if before == TAKEN => TAKEN,
            true => (before + 1).min(CHECK_AFTER),
            false => 0,
        };
        self.tapped |= !command.reload && (1..CHECK_AFTER).contains(&before);
        if loads {
            self.tapped = false;
        }
    }

    /// Begin the next thing to do, if there is one.
    fn begin(&mut self, look: Option<Stage>, weapon: &Weapon, events: &mut Vec<Event>) {
        if self.doing.is_some() {
            return;
        }
        // Any round of a drum can be the next.
        if weapon.has_drum() && !self.inside().chambered && self.inside().rounds() > 0 {
            self.inside().chamber();
        }
        let inside = *self.inside();
        // What was cleared on purpose stays so until something is wanted of the gun.
        let is_wanted = !inside.cleared || self.waiting || self.tapped;
        let is_open = weapon.is_worked() && !inside.chambered && is_wanted;
        let stage = if is_open && inside.rounds() > 0 {
            Some(Stage::Pump)
        } else if std::mem::take(&mut self.wound_up) {
            Some(Stage::Strike)
        } else if self.waiting {
            // The shot comes first.
            None
        } else if self.held == CHECK_AFTER {
            self.held = TAKEN;
            Some(Stage::Check)
        } else if std::mem::take(&mut self.tapped) {
            let next = self.next(weapon);
            if let Err(why) = next {
                events.push(Event::Refused { why });
            }
            next.ok()
        } else if self.burst == 0 && std::mem::take(&mut self.crossing) {
            Some(Stage::Cant)
        } else if self.burst == 0 && std::mem::take(&mut self.swinging) {
            Some(Stage::Swing)
        } else {
            look
        };
        self.doing = stage.map(|stage| self.beginning(stage, weapon));
        if let Some(doing) = self.doing.as_mut().filter(|d| d.stage == Stage::Strike) {
            self.is_weak = self.strength != Strength::Full;
            doing.takes = weapon.strikes_for(self.is_weak);
        }
    }

    /// The kind of shell that goes in next, if one is carried that fits: the one that was put
    /// in last, or else the one that most is left of.
    fn next_shell(&self, weapon: &Weapon) -> Option<u8> {
        let last = self.loaded[usize::from(self.out)].last;
        let kinds = weapon.rounds.iter().flatten().map(|round| round.kind);
        let left = kinds.filter(|&kind| self.loose(kind) > 0);
        left.max_by_key(|&kind| (kind == last, self.loose(kind)))
    }

    /// What a reload has to do now, from however the gun was left, or why it does nothing.
    fn next(&self, weapon: &Weapon) -> Result<Stage, Why> {
        let inside = self.loaded[usize::from(self.out)];
        let is_changed = matches!(weapon.loading, Loading::Magazines { .. });
        // A tube is a part of its gun, and a magazine can be larger than the usual one.
        let own = inside.magazine.filter(|_| is_changed);
        let is_full = inside.rounds() >= own.unwrap_or(weapon.magazine).holds
            && (inside.chambered || !weapon.has_drum());
        match weapon.loading {
            Loading::Shells { .. } if is_full => Err(Why::Full),
            Loading::Shells { .. } if self.next_shell(weapon).is_none() => Err(Why::NoShells),
            Loading::Shells { .. } => Ok(Stage::Shell),
            Loading::Magazines { .. } => {
                let spare = self.coming(weapon).ok_or(Why::NoSpare);
                match inside.magazine {
                    Some(_) if !inside.chambered && inside.rounds() > 0 => Ok(Stage::SlideForward),
                    Some(_) if is_full => Err(Why::Full),
                    Some(_) => spare.map(|_| Stage::MagazineOut),
                    None => spare.map(|_| Stage::MagazineIn),
                }
            }
        }
    }
}

/// So many settings on from this one, or back, but not past the ends.
fn turned(set: u8, by: i8, settings: u8) -> u8 {
    set.saturating_add_signed(by)
        .min(settings.saturating_sub(1))
}

impl Doing {
    /// The step in the middle, in which it does what it is there for.
    pub fn lands(&self) -> u16 {
        self.takes.div_ceil(2)
    }

    fn new(stage: Stage, weapon: &Weapon) -> Self {
        let takes = match (stage, weapon.loading) {
            (Stage::Check, _) => weapon.check,
            // It takes a closer look.
            (Stage::Count, _) => weapon.check + weapon.check / 2,
            (Stage::Chamber, _) => PEEKING,
            (Stage::Adjust, _) => ADJUSTING,
            (Stage::Cant, _) => CANTING,
            (Stage::Swing, _) => SWINGING,
            (Stage::Fold, _) => weapon.fold.map_or(1, |fold| fold.takes),
            (Stage::LookOver, _) => LOOKING_OVER,
            (Stage::MagazineOut, Loading::Magazines { out, .. }) => out,
            (Stage::MagazineIn, Loading::Magazines { back_in, .. }) => back_in,
            (Stage::SlideForward | Stage::Pump, Loading::Magazines { slide_forward, .. }) => {
                slide_forward
            }
            (Stage::Shell, Loading::Shells { each, .. }) => each,
            (Stage::Pump, Loading::Shells { pump, .. }) => pump,
            // No such stage is ever begun.
            _ => 1,
        };
        Self {
            stage,
            done: 0,
            takes: takes.max(1),
        }
    }
}

wire!(
    enum Stage {
        MagazineOut,
        MagazineIn,
        SlideForward,
        Shell,
        Pump,
        Check,
        LookOver,
        Count,
        Chamber,
        Adjust,
        Cant,
        Swing,
        Fold,
        Strike,
    }
);
wire!(struct Doing { stage, done, takes });

#[cfg(test)]
mod tests {
    use super::super::range::*;
    use super::super::{Fullness, Loadout, Magazines, Magnifier, Mixed, Weapon};
    use super::*;
    use crate::player::{Canted, Fold};

    const REFUSED: fn(Why) -> Event = |why| Event::Refused { why };

    #[test]
    fn one_shot_a_click_until_it_is_empty() {
        let mut range = Range::new(&[]);
        range.go(FIRE, 100);
        assert_eq!(range.shots.len(), 1, "held");
        range.go(NOTHING, 1);
        for _ in 0..4 {
            range.click();
        }
        let last: Vec<_> = range.shots.iter().map(|shot| shot.last).collect();
        assert_eq!(last, [false, false, false, false, true]);
        assert_eq!(range.inside(), (false, Some(0)));
        range.events.clear();
        range.click();
        assert_eq!(range.shots.len(), 5);
        assert_eq!(range.events, [Event::DryFired, REFUSED(Why::Empty)]);
    }

    #[test]
    fn nothing_happens_without_a_part_that_it_needs() {
        let broken = Weapon {
            is_whole: false,
            ..AUTOMATIC
        };
        let mut range = Range::with([broken; 2], &[]);
        range.go(FIRE, 30);
        assert!(range.shots.is_empty());
        assert_eq!(range.events, [REFUSED(Why::Incomplete)]);
    }

    #[test]
    fn a_sight_is_set_while_aiming_and_a_shot_breaks_that_off() {
        let dot = Weapon {
            settings: 2,
            ..PISTOL
        };
        let mut range = Range::with([dot, PISTOL], &[]);
        let set = |range: &Range| {
            let sets = |e: &Event| matches!(e, Event::SightSet { .. });
            let sets = range.events.iter().filter(|e| sets(e)).count();
            (range.hands.setting(), sets)
        };
        let adjust = Command {
            adjust: true,
            ..AIM
        };
        range.go(AIM, 30);
        range.go(adjust, 90);
        assert_eq!(set(&range), (1, 1), "once for each press");
        assert_eq!(range.hands.aimed(), 1.0, "the eye stays at it");
        range.go(AIM, 1);
        range.go(adjust, 90);
        assert_eq!(set(&range), (0, 2), "round again");
        // A shot does not wait for it.
        range.go(AIM, 1);
        range.go(adjust, 2);
        range.go(Command { fire: true, ..AIM }, 1);
        range.go(AIM, 90);
        assert_eq!((range.shots.len(), set(&range)), (1, (0, 2)));
        // The other one has nothing to set.
        range.go(OTHER, 60);
        range.events.clear();
        range.go(
            Command {
                adjust: true,
                ..OTHER
            },
            60,
        );
        assert_eq!(range.events, [REFUSED(Why::NothingToSet)]);
    }

    /// A scope that can be set and ranged, with a second sight beside it.
    const TWO: Weapon = Weapon {
        settings: 3,
        ranges: 4,
        canted: Some(Canted {
            aim_steps: 5,
            spread: 90,
        }),
        ..PISTOL
    };
    const CROSS: Command = Command {
        canted: true,
        ..AIM
    };

    #[test]
    fn a_key_goes_from_one_sight_to_the_other_and_back() {
        let mut range = Range::with([TWO, PISTOL], &[]);
        let shoots = |range: &mut Range| {
            range.go(Command { fire: true, ..AIM }, 1);
            range.go(AIM, 60);
            let shot = range.shots.last().unwrap();
            (shot.spread, shot.zero)
        };
        range.go(
            Command {
                canted: true,
                ..NOTHING
            },
            30,
        );
        assert_eq!(range.hands.canted(), 0.0, "only at the eye");
        range.go(AIM, 30);
        range.go(Command { elevate: 1, ..AIM }, 1);
        range.go(Command { turn: 1, ..AIM }, 1);
        range.go(AIM, 60);
        assert_eq!(shoots(&mut range), (20, 100));
        range.go(CROSS, 1);
        let mut last = range.hands.canted();
        while range.hands.doing().is_some() {
            range.go(CROSS, 1);
            assert!(range.hands.canted() > last, "it never jumps back");
            last = range.hands.canted();
        }
        range.go(CROSS, 90);
        assert_eq!(range.hands.canted(), 1.0, "once for each press");
        assert_eq!(range.hands.aimed(), 1.0, "the eye stays up");
        assert_eq!(shoots(&mut range), (90, 50));
        // Nothing is done to the scope meanwhile.
        range.events.clear();
        for change in [
            Command { turn: 1, ..AIM },
            Command { turn: -1, ..AIM },
            Command { elevate: 1, ..AIM },
        ] {
            range.go(change, 1);
            range.go(AIM, 60);
        }
        assert_eq!((range.events.len(), range.hands.range()), (0, None));
        // It stays with it from the hip and after a look.
        range.go(NOTHING, 60);
        assert_eq!((range.hands.canted(), range.hands.aimed()), (1.0, 0.0));
        range.go(AIM, 5);
        assert_eq!(range.hands.aimed(), 1.0, "as fast as that one is");
        range.go(CROSS, 1);
        range.go(AIM, 60);
        assert_eq!((range.hands.canted(), range.hands.setting()), (0.0, 1));
        assert_eq!(shoots(&mut range), (20, 100));
    }

    #[test]
    fn a_shot_waits_for_the_other_sight_and_that_waits_for_the_bolt() {
        let bolt = Weapon {
            canted: TWO.canted,
            ..BOLT
        };
        let mut range = Range::with([bolt, PISTOL], &[]);
        range.go(AIM, 30);
        range.go(CROSS, 2);
        range.go(Command { fire: true, ..AIM }, 1);
        assert!(range.shots.is_empty());
        range.go(AIM, 14);
        assert_eq!((range.shots.len(), range.hands.canted()), (1, 1.0));
        // Pressed while the bolt goes back.
        assert_eq!(range.hands.doing().map(|d| d.stage), Some(Stage::Pump));
        range.go(CROSS, 1);
        range.go(AIM, 60);
        assert_eq!(range.hands.canted(), 0.0);
        assert!(range.inside().0, "and it is ready again");
    }

    #[test]
    fn the_first_sight_is_back_with_another_gun_and_without_the_second_one() {
        let mut range = Range::with([TWO, PISTOL], &[]);
        let cross = |range: &mut Range| {
            range.go(AIM, 30);
            range.go(CROSS, 1);
            range.go(AIM, 30);
            range.hands.canted()
        };
        assert_eq!(cross(&mut range), 1.0);
        range.go(OTHER, 60);
        assert_eq!(range.hands.canted(), 0.0);
        let aims = Command {
            canted: true,
            ..AIM
        };
        range.go(Command { weapon: 1, ..aims }, 60);
        assert_eq!(range.hands.canted(), 0.0, "that one has none");
        range.go(NOTHING, 60);
        assert_eq!(cross(&mut range), 1.0);
        let loaded = range.hands.loaded(0).unwrap();
        let without = Weapon {
            canted: None,
            ..TWO
        };
        range.hands.carry(0, Some((without, loaded)), None);
        assert_eq!(
            (range.hands.canted(), range.hands.has_canted()),
            (0.0, false)
        );
        assert_eq!(cross(&mut range), 0.0);
    }

    #[test]
    fn a_magnifier_is_swung_aside_and_stays_so() {
        const SWING: Command = Command {
            magnifier: true,
            ..AIM
        };
        let gun = Weapon {
            aim_steps: 20,
            spread: [900, 100],
            magnifier: Some(Magnifier {
                aim: 150,
                spread: 60,
            }),
            settings: 2,
            ..PISTOL
        };
        let steps = |range: &Range| {
            let weapon = range.hands.weapon(0).unwrap();
            (weapon.aim_steps, weapon.spread)
        };
        let mut range = Range::with([gun, PISTOL], &[]);
        assert_eq!((range.hands.aside(), steps(&range)), (0.0, (30, [900, 60])));
        range.go(AIM, 40);
        range.go(SWING, 1);
        // A shot waits for it.
        range.go(Command { fire: true, ..AIM }, 1);
        assert!(range.shots.is_empty());
        range.go(AIM, 30);
        assert_eq!(range.shots.len(), 1);
        assert_eq!((range.hands.aside(), range.hands.aimed()), (1.0, 1.0));
        assert_eq!(steps(&range), (20, [900, 100]), "as if there was none");
        // It stays with the gun, and the sight is set as before.
        range.go(
            Command {
                adjust: true,
                ..AIM
            },
            60,
        );
        range.go(OTHER, 60);
        range.go(NOTHING, 60);
        assert_eq!((range.hands.aside(), range.hands.setting()), (1.0, 1));
        let loaded = range.hands.loaded(0).unwrap();
        let again = Loaded::default().dialled(loaded.dials(), &gun);
        assert_eq!((again.aside, again.set), (true, 1));
        let without = Weapon {
            magnifier: None,
            ..gun
        };
        let again = Loaded::default().dialled(loaded.dials(), &without);
        assert_eq!((again.aside, again.set), (false, 1));
        // From the hip too, and once for each press.
        let at_hip = Command {
            magnifier: true,
            ..NOTHING
        };
        range.go(at_hip, 90);
        assert_eq!(range.hands.aside(), 0.0);
    }

    #[test]
    fn the_wheel_sets_a_sight_step_by_step_and_stops_at_both_ends() {
        let scope = Weapon {
            settings: 3,
            ..PISTOL
        };
        let mut range = Range::with([scope, PISTOL], &[]);
        let notch = |turn| Command { turn, ..AIM };
        let sets = |range: &mut Range| {
            let events = std::mem::take(&mut range.events).into_iter();
            let sets = events.filter_map(|event| match event {
                Event::SightSet { setting } => Some(setting),
                _ => None,
            });
            sets.collect::<Vec<_>>()
        };
        range.go(AIM, 30);
        for (turn, wanted) in [(1, 1), (1, 2)] {
            range.go(notch(turn), 1);
            range.go(AIM, 60);
            assert_eq!(sets(&mut range), [wanted]);
        }
        range.go(notch(1), 1);
        assert_eq!(range.hands.doing(), None, "there is nothing after that");
        range.go(AIM, 60);
        assert_eq!(sets(&mut range), []);
        assert_eq!(range.hands.aimed(), 1.0, "the eye stays at it");
        // Several at once are one movement of the hand, and too many do no harm.
        range.go(notch(-1), 5);
        range.go(AIM, 60);
        assert_eq!((sets(&mut range), range.hands.setting()), (vec![0], 0));
        // The key goes round, and at the hip the wheel does nothing.
        for _ in 0..3 {
            range.go(
                Command {
                    adjust: true,
                    ..AIM
                },
                1,
            );
            range.go(AIM, 60);
        }
        assert_eq!(sets(&mut range), [1, 2, 0]);
        range.go(Command { turn: 1, ..NOTHING }, 5);
        range.go(NOTHING, 60);
        assert_eq!(sets(&mut range), []);
        // Nor does it say that there is nothing to set, as the key does.
        range.go(OTHER, 60);
        range.events.clear();
        range.go(
            Command {
                turn: 1,
                ..notch(1)
            },
            1,
        );
        range.go(
            Command {
                weapon: 1,
                ..notch(1)
            },
            30,
        );
        assert_eq!(range.events, []);
    }

    #[test]
    fn a_click_that_comes_too_soon_is_not_lost() {
        let mut range = Range::new(&[]);
        for _ in 0..2 {
            range.go(FIRE, 1);
            range.go(NOTHING, 1);
        }
        assert_eq!(range.shots.len(), 1);
        range.go(NOTHING, 5);
        assert_eq!(range.shots.len(), 1);
        range.go(NOTHING, 1);
        assert_eq!(range.shots.len(), 2);
        assert!(range.shots[1].above > 0, "the gun was not back in line");
        // Nor is one while it is still being taken out.
        range.go(OTHER, 13);
        range.go(
            Command {
                fire: true,
                ..OTHER
            },
            1,
        );
        range.go(OTHER, 11);
        assert_eq!(range.shots.len(), 3);
        assert_eq!(range.shots[2].weapon, 1);
    }

    #[test]
    fn aiming_shoots_straighter() {
        let mut range = Range::new(&[]);
        range.click();
        range.go(AIM, 10);
        range.go(Command { fire: true, ..AIM }, 1);
        let spread: Vec<_> = range.shots.iter().map(|shot| shot.spread).collect();
        assert_eq!(spread, [300, 20]);
    }

    #[test]
    fn an_automatic_fires_while_it_is_held() {
        let mut range = Range::with([AUTOMATIC, PISTOL], &[]);
        range.go(FIRE, 9);
        assert_eq!(range.shots.len(), 3, "every fourth step");
        range.go(NOTHING, 20);
        assert_eq!(range.shots.len(), 3);
        range.go(FIRE, 100);
        assert_eq!(range.shots.len(), 5, "until it is empty");
        let dry = |range: &Range| {
            let dry = range.events.iter().filter(|e| **e == Event::DryFired);
            dry.count()
        };
        assert_eq!(dry(&range), 1, "it is said once, and not at every step");
        range.go(NOTHING, 1);
        range.go(FIRE, 1);
        assert_eq!(dry(&range), 2);
        assert_eq!(range.events.last(), Some(&REFUSED(Why::Empty)));
    }

    #[test]
    fn a_key_changes_how_it_fires() {
        let mut range = Range::with([AUTOMATIC, PISTOL], &[]);
        let mode = Command {
            mode: true,
            ..NOTHING
        };
        range.go(mode, 30);
        let single = Event::ModeChanged { mode: Mode::Semi };
        assert_eq!(range.events, [single], "once for each press");
        range.go(FIRE, 30);
        assert_eq!(range.shots.len(), 1);
        // The other weapon has a mode of its own, and only one.
        range.go(OTHER, 30);
        range.events.clear();
        range.go(
            Command {
                mode: true,
                ..OTHER
            },
            1,
        );
        assert_eq!(range.events, [single]);
        range.go(NOTHING, 30);
        range.go(FIRE, 30);
        assert_eq!(range.shots.len(), 2, "it is still in it");
        range.go(mode, 1);
        range.go(FIRE, 5);
        assert_eq!(range.shots.len(), 4);
    }

    const TURN: Command = Command {
        mode: true,
        ..NOTHING
    };

    fn turn(range: &mut Range) {
        range.go(TURN, 1);
        range.go(NOTHING, 1);
    }

    #[test]
    fn a_selector_begins_where_it_fires_and_goes_round_past_safe() {
        let all = [Mode::Safe, Mode::Semi, Mode::Burst(3), Mode::Auto];
        let gun = Weapon {
            selector: all.map(Some),
            ..PISTOL
        };
        let mut range = Range::with([gun, PISTOL], &[]);
        range.go(FIRE, 30);
        assert_eq!(range.shots.len(), 1, "it is on semi");
        range.go(NOTHING, 1);
        range.events.clear();
        for _ in 0..3 {
            turn(&mut range);
        }
        let turned = [Mode::Burst(3), Mode::Auto, Mode::Safe];
        let turned = turned.map(|mode| Event::ModeChanged { mode });
        assert_eq!(range.events, turned);
        range.events.clear();
        range.go(FIRE, 30);
        assert_eq!(range.shots.len(), 1, "nothing fires on safe");
        assert_eq!(range.events, [REFUSED(Why::OnSafe)], "it is said once");
        range.go(NOTHING, 1);
        turn(&mut range);
        range.go(FIRE, 1);
        assert_eq!(range.shots.len(), 2);
    }

    #[test]
    fn a_burst_fires_all_its_shots_from_one_pull() {
        let gun = Weapon {
            selector: [Some(Mode::Safe), Some(Mode::Burst(3)), None, None],
            ..AUTOMATIC
        };
        let mut range = Range::with([gun, PISTOL], &[]);
        range.go(FIRE, 1);
        range.go(NOTHING, 30);
        assert_eq!(range.shots.len(), 3, "though the trigger was let go");
        // Held on, no more come. What is left is less than a burst.
        range.go(FIRE, 60);
        assert_eq!(range.shots.len(), 5);
        assert!(range.shots[4].last);
        range.go(NOTHING, 30);
        assert_eq!(range.shots.len(), 5);

        // Turning the selector ends one, and so does putting the gun away.
        for stop in [TURN, OTHER] {
            let mut range = Range::with([gun, PISTOL], &[]);
            range.go(FIRE, 1);
            range.go(stop, 30);
            range.go(NOTHING, 40);
            assert_eq!(range.shots.len(), 1, "{stop:?}");
        }
        // A pull during one begins another after it.
        let mut range = Range::with([gun, PISTOL], &[]);
        range.go(FIRE, 1);
        range.go(NOTHING, 2);
        range.go(FIRE, 1);
        range.go(NOTHING, 40);
        assert_eq!(range.shots.len(), 5);
    }

    #[test]
    fn a_shotgun_on_semi_needs_no_pump() {
        let gun = Weapon {
            selector: [Some(Mode::Pump), Some(Mode::Semi), None, None],
            ..PUMP
        };
        let mut range = Range::with([gun, PISTOL], &[]);
        range.go(FIRE, 1);
        assert_eq!(range.inside(), (false, Some(2)));
        range.go(NOTHING, 40);
        assert_eq!(range.inside(), (true, Some(1)), "it was pumped");
        turn(&mut range);
        range.events.clear();
        range.click();
        assert_eq!(range.shots.len(), 2);
        assert_eq!(range.inside(), (true, Some(0)));
        assert_eq!(range.events, [Event::Ejected], "it did that by itself");
        // The first shell into an empty one still has to be pumped up.
        range.click();
        assert_eq!(range.inside(), (false, Some(0)));
        range.events.clear();
        range.tap();
        range.go(NOTHING, 100);
        let stage = Stage::Pump;
        assert!(range.events.contains(&Event::Handled { stage }));
        assert!(range.inside().0);
    }

    /// It takes longer to put in, to take out and to aim with, and goes where there is room for it.
    #[test]
    fn a_drum_is_slow_and_does_not_go_where_a_small_one_was() {
        let small = PISTOL.magazine;
        let drum = Magazine {
            holds: 50,
            rounds: 50,
            change: 200,
            raise: 150,
            id: Some(1),
            ..small
        };
        let mut hands = Hands::new(&Loadout {
            weapons: [Some(PISTOL), None],
            magazines: Magazines::new([drum]),
            ..Loadout::default()
        });
        let go = |hands: &mut Hands, reload, aiming, steps: u16| {
            for _ in 0..steps {
                let command = Command {
                    reload,
                    aiming,
                    ..NOTHING
                };
                hands.step(&command, &mut Vec::new());
            }
        };
        let place = |hands: &Hands| hands.magazines().iter().map(|m| m.id).collect::<Vec<_>>();
        go(&mut hands, false, false, 20);
        assert_eq!(PISTOL.by_hand([Some(small), Some(drum)]), [30, 80]);
        go(&mut hands, true, false, 3);
        go(&mut hands, false, false, 1 + 30 + 79);
        assert!(hands.doing().is_some(), "a small one would be in by now");
        go(&mut hands, false, false, 1);
        assert_eq!(hands.magazine(), Some(Magazine { id: None, ..drum }));
        assert_eq!(place(&hands), [None], "that is not where the drum was");
        go(&mut hands, false, false, 60);
        go(&mut hands, false, true, 14);
        assert!(hands.aimed() < 1.0);
        go(&mut hands, false, true, 1);
        assert_eq!(hands.aimed(), 1.0);
        // With a round fired it is not full, though it has more than the other can hold.
        assert_eq!(hands.next(&PISTOL), Err(Why::Full));
        hands.inside().magazine = Some(Magazine { rounds: 6, ..drum });
        assert_eq!(hands.next(&PISTOL), Ok(Stage::MagazineOut));
    }

    #[test]
    fn a_reload_swaps_magazines_and_keeps_what_is_left() {
        let mut range = Range::new(&[2, 5]);
        range.click();
        assert_eq!(range.inside(), (true, Some(3)));
        range.tap();
        range.go(NOTHING, 29);
        assert_eq!(
            range.inside(),
            (true, Some(3)),
            "not before the stage is over"
        );
        range.go(NOTHING, 1);
        assert_eq!(range.inside(), (true, None));
        let coming = range.hands.magazine().map(|m| m.rounds);
        assert_eq!(coming, Some(5), "in the hand");
        range.go(NOTHING, 40);
        assert_eq!(range.inside(), (true, Some(5)));
        assert_eq!(range.spares(), [2, 3]);
        assert_eq!(range.hands.doing(), None, "the slide was not back");
        range.tap();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::Full)));
    }

    #[test]
    fn an_empty_gun_needs_its_slide_let_forward() {
        let mut range = Range::new(&[5]);
        for _ in 0..5 {
            range.click();
        }
        range.tap();
        range.go(NOTHING, 70);
        assert_eq!(range.inside(), (false, Some(5)));
        range.go(FIRE, 1);
        assert_eq!(range.events.last(), Some(&REFUSED(Why::Reloading)));
        range.go(NOTHING, 11);
        assert_eq!(range.shots.len(), 5, "clicking does not break it off");
        range.go(NOTHING, 20);
        assert_eq!(range.inside(), (true, Some(4)));
        assert_eq!(range.spares(), [0]);
        range.tap();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::NoSpare)));
    }

    #[test]
    fn an_interrupted_reload_stays_where_it_was() {
        let mut range = Range::new(&[5]);
        range.click();
        range.tap();
        range.go(NOTHING, 50);
        assert_eq!(range.inside(), (true, None));
        // The round that is ready can still be fired, and breaks it off.
        range.click();
        assert_eq!((range.shots.len(), range.inside()), (2, (false, None)));
        assert_eq!(range.hands.doing(), None);
        range.go(NOTHING, 200);
        assert_eq!(range.inside(), (false, None));
        range.click();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::NoMagazine)));
        // The other weapon does too.
        range.tap();
        range.go(NOTHING, 41);
        assert_eq!(range.inside(), (false, Some(5)));
        range.go(OTHER, 60);
        range.go(NOTHING, 60);
        assert_eq!(range.inside(), (false, Some(5)));
        range.click();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::SlideBack)));
        range.tap();
        let stage = range.hands.doing().map(|doing| doing.stage);
        assert_eq!(stage, Some(Stage::SlideForward));
        range.go(NOTHING, 20);
        assert_eq!(range.inside(), (true, Some(4)));
    }

    #[test]
    fn holding_the_key_checks_and_does_not_reload() {
        let mut range = Range::new(&[5]);
        range.click();
        range.click();
        range.events.clear();
        range.go(RELOAD, 300);
        range.go(NOTHING, 100);
        let magazine = Some(Fullness::AboutHalf);
        let stage = Stage::Check;
        assert_eq!(
            range.events,
            [Event::Checked { magazine }, Event::Handled { stage }]
        );
        assert_eq!(range.inside(), (true, Some(2)));
    }

    const COUNT: Command = Command {
        count: true,
        ..NOTHING
    };
    const CHAMBER: Command = Command {
        chamber: true,
        ..NOTHING
    };

    #[test]
    fn rounds_can_be_counted() {
        let mut range = Range::new(&[5]);
        let inside = range.hands.magazine();
        range.go(COUNT, 300);
        range.go(NOTHING, 10);
        let (magazine, stage) = (inside, Stage::Count);
        assert_eq!(
            range.events,
            [Event::Counted { magazine }, Event::Handled { stage }]
        );
        assert_eq!(range.hands.magazine(), inside);
        // Only what is in the tube, for the chamber is looked into with the other key.
        let mut range = Range::with([PUMP, PISTOL], &[]);
        range.go(COUNT, 60);
        let tube = range.hands.magazine();
        assert_eq!(range.events[0], Event::Counted { magazine: tube });
    }

    #[test]
    fn the_chamber_tells_what_is_fired_next() {
        let seen = |range: &mut Range| {
            range.events.clear();
            range.go(CHAMBER, 5);
            range.go(NOTHING, 100);
            range.events[0]
        };
        let spent = false;
        let mut range = Range::new(&[]);
        let round = Some(0);
        assert_eq!(seen(&mut range), Event::ChamberSeen { round, spent });
        while range.inside().0 {
            range.click();
            range.go(NOTHING, 30);
        }
        let round = None;
        assert_eq!(seen(&mut range), Event::ChamberSeen { round, spent });
        // The last case stays in a pump until it is worked.
        let mut range = Range::with([PUMP, PISTOL], &[]);
        for _ in 0..12 {
            range.click();
            range.go(NOTHING, 40);
        }
        let spent = true;
        assert_eq!(seen(&mut range), Event::ChamberSeen { round, spent });
    }

    #[test]
    fn one_look_follows_another() {
        let mut range = Range::new(&[5]);
        let stage = |range: &Range| range.hands.doing().map(|doing| doing.stage);
        range.go(CHAMBER, 20);
        range.go(COUNT, 2);
        assert_eq!(stage(&range), Some(Stage::Count));
        let done = range.hands.doing().unwrap().done;
        range.go(NOTHING, 1);
        range.go(COUNT, 1);
        // Pressed again, it goes on.
        assert_eq!(range.hands.doing().unwrap().done, done + 2);
        range.click();
        range.go(NOTHING, 20);
        assert_eq!((stage(&range), range.shots.len()), (None, 1));
    }

    #[test]
    fn a_look_does_not_break_off_a_reload() {
        let mut range = Range::new(&[5]);
        range.click();
        range.tap();
        range.go(NOTHING, 3);
        let before = range.hands.doing().map(|doing| doing.stage);
        assert_eq!(before, Some(Stage::MagazineOut));
        range.go(CHAMBER, 2);
        assert_eq!(range.hands.doing().map(|doing| doing.stage), before);
    }

    /// Begin to check, or to look it over, and stop halfway.
    fn looking(over: bool) -> Range {
        let mut range = Range::new(&[5]);
        range.click();
        let look = Command {
            look_over: true,
            ..NOTHING
        };
        range.go(if over { look } else { RELOAD }, 20);
        range.go(NOTHING, 10);
        range.events.clear();
        let stage = range.hands.doing().map(|doing| doing.stage);
        let expected = if over { Stage::LookOver } else { Stage::Check };
        assert_eq!(stage, Some(expected));
        range
    }

    #[test]
    fn firing_breaks_off_a_look_once_the_gun_is_back_in_line() {
        for over in [false, true] {
            let mut range = looking(over);
            range.go(FIRE, 1);
            assert_eq!(range.hands.doing(), None);
            range.go(NOTHING, SETTLES - 1);
            assert_eq!(range.shots.len(), 1, "it still points aside");
            range.go(NOTHING, 1);
            assert_eq!(range.shots.len(), 2, "and the click is not lost");
            assert_eq!(range.events, [Event::Ejected], "no answer");
            assert_eq!(range.inside(), (true, Some(2)), "nothing else changed");
        }
    }

    #[test]
    fn aiming_reloading_and_changing_break_off_a_look_at_once() {
        for over in [false, true] {
            let mut range = looking(over);
            range.go(AIM, 1);
            assert_eq!(range.hands.doing(), None);
            range.go(AIM, 9);
            assert_eq!(range.hands.aimed(), 1.0, "as fast as ever");
            assert_eq!(range.inside(), (true, Some(3)));
            assert_eq!(range.events, [], "no answer");

            let mut range = looking(over);
            range.tap();
            let stage = range.hands.doing().map(|doing| doing.stage);
            assert_eq!(stage, Some(Stage::MagazineOut));

            let mut range = looking(over);
            range.go(OTHER, 1);
            assert_eq!(range.hands.doing(), None);
            assert_eq!(range.events, []);
        }
    }

    #[test]
    fn one_can_look_while_the_button_to_aim_stays_down() {
        let mut range = Range::new(&[]);
        range.go(AIM, 20);
        range.go(
            Command {
                reload: true,
                ..AIM
            },
            40,
        );
        assert_eq!(range.hands.aimed(), 0.0);
        assert!(range.hands.doing().is_some());
        range.go(AIM, 100);
        assert_eq!(range.hands.aimed(), 1.0);
    }

    #[test]
    fn it_cannot_be_aimed_while_it_is_reloaded() {
        let mut range = Range::new(&[5]);
        range.click();
        range.go(AIM, 20);
        range.tap();
        range.go(AIM, 20);
        assert_eq!(range.hands.aimed(), 0.0);
        range.go(AIM, 100);
        assert_eq!(range.hands.aimed(), 1.0);
        assert_eq!(range.inside(), (true, Some(5)));
    }

    #[test]
    fn a_pump_gun_is_pumped_after_every_shot() {
        let mut range = Range::with([PUMP, PISTOL], &[]);
        range.go(FIRE, 1);
        assert_eq!(range.shots.len(), 1);
        assert_eq!(range.shots[0].round.pellets, 9);
        assert_eq!(range.inside(), (false, Some(2)));
        assert_eq!(range.events, [], "the shell is still in it");
        // Still held, nothing more happens. Aiming goes on.
        range.go(Command { fire: true, ..AIM }, 24);
        assert_eq!((range.shots.len(), range.inside()), (1, (true, Some(1))));
        assert_eq!(range.hands.aimed(), 1.0);
        let stage = Stage::Pump;
        assert_eq!(range.events, [Event::Ejected, Event::Handled { stage }]);
        // A click during it is not lost.
        range.go(NOTHING, 1);
        range.go(FIRE, 1);
        range.go(NOTHING, 5);
        range.go(FIRE, 1);
        range.go(NOTHING, 40);
        assert_eq!((range.shots.len(), range.inside()), (3, (false, Some(0))));
        assert!(range.shots[2].last);
        range.click();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::Empty)));
    }

    #[test]
    fn a_bolt_is_worked_after_every_shot() {
        let mut range = Range::with([BOLT, PISTOL], &[]);
        range.go(FIRE, 1);
        assert_eq!(range.shots.len(), 1);
        assert_eq!(range.inside(), (false, Some(4)));
        assert_eq!(range.events, [], "the case is still in it");
        // The eye stays at the sights meanwhile, and a trigger that is held does nothing.
        range.go(Command { fire: true, ..AIM }, 20);
        assert_eq!((range.shots.len(), range.inside()), (1, (true, Some(3))));
        assert_eq!(range.hands.aimed(), 1.0);
        let stage = Stage::Pump;
        assert_eq!(range.events, [Event::Ejected, Event::Handled { stage }]);
    }

    #[test]
    fn an_empty_bolt_gun_keeps_its_case_until_the_bolt_is_worked_on_a_new_magazine() {
        let mut range = Range::with([BOLT, PISTOL], &[5]);
        for _ in 0..5 {
            range.go(FIRE, 1);
            range.go(NOTHING, 40);
        }
        assert_eq!((range.shots.len(), range.inside()), (5, (false, Some(0))));
        assert!(range.shots[4].last);
        assert!(range.hands.loaded(0).unwrap().spent);
        range.events.clear();
        range.tap();
        range.go(NOTHING, 100);
        let handled = |stage| Event::Handled { stage };
        assert_eq!(
            range.events,
            [
                handled(Stage::MagazineOut),
                handled(Stage::MagazineIn),
                Event::Ejected,
                handled(Stage::Pump),
            ]
        );
        assert_eq!(range.inside(), (true, Some(4)));
        // With one ready, only the magazine is changed.
        let mut range = Range::with([BOLT, PISTOL], &[5]);
        range.tap();
        range.go(NOTHING, 80);
        assert_eq!(range.inside(), (true, Some(5)));
        assert!(!range.events.contains(&handled(Stage::Pump)));
    }

    #[test]
    fn a_bolt_that_was_interrupted_is_worked_later() {
        let mut range = Range::with([BOLT, PISTOL], &[]);
        range.go(FIRE, 1);
        range.go(OTHER, 40);
        assert_eq!(range.inside(), (false, Some(4)));
        range.go(NOTHING, 60);
        assert_eq!((range.inside(), range.shots.len()), ((true, Some(3)), 1));
    }

    #[test]
    fn shells_go_in_one_by_one_until_it_is_full() {
        let mut range = Range::with([PUMP, PISTOL], &[]);
        range.tap();
        range.go(NOTHING, 15);
        assert_eq!(range.inside(), (true, Some(3)));
        assert_eq!((range.hands.shells(0), range.hands.doing()), (3, None));
        range.tap();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::Full)));
        for _ in 0..4 {
            range.click();
            range.go(NOTHING, 30);
        }
        assert_eq!(range.inside(), (false, Some(0)));
        // All that are left, and then the first is pumped up.
        range.tap();
        range.go(NOTHING, 45);
        assert_eq!(range.inside(), (false, Some(3)));
        range.events.clear();
        range.go(NOTHING, 24);
        assert_eq!(range.inside(), (true, Some(2)));
        let stage = Stage::Pump;
        // The last one that was fired was still in it.
        assert_eq!(range.events, [Event::Ejected, Event::Handled { stage }]);
        range.tap();
        assert_eq!(range.events.last(), Some(&REFUSED(Why::NoShells)));
    }

    #[test]
    fn firing_cuts_loading_short_and_what_is_in_stays_in() {
        let mut range = Range::with([PUMP, PISTOL], &[]);
        for _ in 0..3 {
            range.click();
            range.go(NOTHING, 30);
        }
        assert_eq!(range.inside(), (false, Some(0)));
        range.tap();
        range.go(FIRE, 1);
        assert_eq!(range.events.last(), Some(&REFUSED(Why::Reloading)));
        range.go(NOTHING, 14);
        assert_eq!(range.inside(), (false, Some(1)));
        // Now there is one: it is pumped up, and fired.
        range.go(FIRE, 1);
        range.go(NOTHING, 25);
        assert_eq!((range.shots.len(), range.inside()), (4, (false, Some(0))));
        assert_eq!(range.hands.shells(0), 3);
    }

    #[test]
    fn a_pump_that_was_interrupted_is_worked_later() {
        let mut range = Range::with([PUMP, PISTOL], &[]);
        range.go(FIRE, 1);
        range.go(OTHER, 40);
        assert_eq!(range.inside(), (false, Some(2)));
        range.go(NOTHING, 60);
        assert_eq!(range.inside(), (true, Some(1)));
        assert_eq!(range.shots.len(), 1);
    }

    #[test]
    fn a_tap_while_pumping_loads_afterwards() {
        let mut range = Range::with([PUMP, PISTOL], &[]);
        range.go(FIRE, 1);
        range.tap();
        range.go(NOTHING, 22);
        let stage = range.hands.doing().map(|doing| doing.stage);
        assert_eq!(stage, Some(Stage::Shell));
        // Checking counts the one in the chamber.
        let mut range = Range::with([PUMP, PISTOL], &[]);
        range.go(RELOAD, 60);
        let magazine = Some(Fullness::NearlyFull);
        assert_eq!(range.events[0], Event::Checked { magazine });
    }

    #[test]
    fn a_tube_fires_what_was_put_in_it_last_in_first_out() {
        let mut range = Range::with([PUMP, PISTOL], &[]);
        // The four shells of the usual kind are gone, and three slugs are found.
        range.hands.shells = std::array::from_fn(|kind| if kind == 1 { 3 } else { 0 });
        range.click();
        range.go(NOTHING, 30);
        range.tap();
        range.go(NOTHING, 20);
        for _ in 0..3 {
            range.click();
            range.go(NOTHING, 30);
        }
        let kinds: Vec<_> = range.shots.iter().map(|shot| shot.round.kind).collect();
        // The one in the chamber, the slug that went in on top, and the rest.
        assert_eq!(kinds, [0, 0, 1, 0]);
        assert!(range.shots[2].recoil.up > range.shots[1].recoil.up);
        assert_eq!(range.hands.shells(1), 2);
    }

    /// Two of one kind and one of the other, from the bottom up, and with ten in it.
    #[test]
    fn every_shot_is_the_round_that_was_in_the_chamber() {
        let kinds = [0, 0, 3].into_iter().cycle().take(10);
        let magazine = PISTOL.magazine.filled(kinds);
        let mut loaded = Loaded::with(magazine);
        let mut kinds = Vec::new();
        while loaded.chambered {
            kinds.push(loaded.round);
            loaded.chamber();
        }
        assert_eq!(kinds, [0, 3, 0, 0, 3, 0, 0, 3, 0, 0]);
    }

    /// The same gun with another tube under it.
    fn holding(holds: u8) -> Weapon {
        Weapon {
            magazine: Magazine {
                holds,
                ..PUMP.magazine
            },
            ..PUMP
        }
    }

    #[test]
    fn a_shorter_tube_gives_back_what_has_no_room_in_it() {
        let long = holding(8);
        let mut range = Range::with([long, PISTOL], &[]);
        range.hands.shells = std::array::from_fn(|kind| if kind == 1 { 9 } else { 0 });
        // Three usual ones are left in it, and four slugs go in on top.
        range.hands.loaded[0].magazine = Some(Magazine {
            holds: 8,
            ..PUMP.magazine
        });
        range.tap();
        range.go(NOTHING, 60);
        range.go(OTHER, 1);
        let loaded = range.hands.loaded(0).unwrap();
        assert_eq!(loaded.magazine.unwrap().rounds, 7);
        let (short, out) = loaded.in_tube_of(&holding(5));
        assert_eq!(out, [1, 1]);
        let tube = short.magazine.unwrap();
        assert_eq!((tube.holds, tube.rounds), (5, 5));
        let (shorter, out) = loaded.in_tube_of(&holding(2));
        assert_eq!(out, [1, 1, 1, 1, 0]);
        assert_eq!(shorter.magazine.unwrap().filled([0, 0]).kinds().count(), 2);
        // A longer one has room for more, and nothing in it yet.
        let (longer, out) = short.in_tube_of(&long);
        assert!(out.is_empty());
        let tube = longer.magazine.unwrap();
        assert_eq!((tube.holds, tube.rounds), (8, 5));
        // Whatever the hands are given, there is never more in it than it holds.
        range.hands.carry(0, Some((holding(5), loaded)), None);
        assert_eq!(range.hands.loaded(0), Some(short));
        // Guns with magazines are none of its business.
        let pistol = Loaded::with(PISTOL.magazine);
        assert_eq!(pistol.in_tube_of(&PISTOL), (pistol, Vec::new()));
    }

    #[test]
    fn a_gun_comes_loaded_with_what_most_is_carried_of() {
        let with = |slugs| {
            Hands::new(&Loadout {
                weapons: [Some(PUMP), None],
                shells: std::array::from_fn(|kind| if kind == 1 { slugs } else { 4 }),
                ..Loadout::default()
            })
        };
        assert_eq!(with(3).loaded(0).unwrap().round, 0);
        assert_eq!(with(4).loaded(0).unwrap().round, 0, "the usual one first");
        assert_eq!(with(5).loaded(0).unwrap().round, 1);
    }

    #[test]
    fn empty_hands_say_so() {
        let mut hands = Hands::new(&Default::default());
        let mut events = Vec::new();
        hands.step(&FIRE, &mut events);
        hands.step(&RELOAD, &mut events);
        hands.step(&NOTHING, &mut events);
        assert_eq!(events, [REFUSED(Why::NoWeapon); 2]);
    }

    /// No weapon the rules can be given makes them stop.
    #[test]
    fn odd_numbers_do_no_harm() {
        let odd = Weapon {
            magazine: Magazine {
                kind: 9,
                holds: 0,
                rounds: 0,
                round: 7,
                mixed: Mixed::NONE,
                change: 100,
                raise: 100,
                id: None,
            },
            aim_steps: 0,
            selector: [None; 4],
            ..PUMP
        };
        let mut range = Range::with([odd, odd], &[]);
        for command in [FIRE, RELOAD, AIM, OTHER, NOTHING] {
            range.go(command, 40);
        }
        assert_eq!(range.shots.len(), 0);
    }

    #[test]
    fn a_stock_folds_in_the_hands_and_a_folded_gun_kicks_more() {
        let fold = Fold {
            takes: 60,
            aim: 50,
            draw: 80,
            recoil: 200,
            spread: [110, 300],
        };
        let gun = Weapon {
            fold: Some(fold),
            ..PISTOL
        };
        let mut range = Range::with([gun, PISTOL], &[]);
        range.go(NOTHING, 90);
        let folds = Command {
            fold: true,
            ..NOTHING
        };
        // Broken off, nothing has changed. Held on, it is not opened again.
        range.go(folds, 30);
        let aims = Command {
            aiming: true,
            ..NOTHING
        };
        range.go(aims, 90);
        assert!(!range.hands.is_flipped());
        let open = range.hands.weapon(0).unwrap();
        range.go(folds, 200);
        assert!(range.hands.is_flipped());
        let folded = range.hands.weapon(0).unwrap();
        assert_eq!(folded.recoil.up, open.recoil.up * 2);
        assert_eq!(folded.spread[1], open.spread[1] * 3);
        assert!(folded.aim_steps < open.aim_steps);
        range.go(NOTHING, 5);
        range.go(folds, 90);
        assert_eq!(range.hands.weapon(0), Some(open));
        // One that does not fold says so.
        let mut range = Range::with([PISTOL; 2], &[]);
        range.go(NOTHING, 90);
        range.go(folds, 5);
        assert_eq!(range.events, [REFUSED(Why::NothingToFold)]);
    }

    fn turned_on(turned: u8, gun: Weapon, spares: &[u8]) -> Range {
        let mut range = Range::with([gun; 2], spares);
        for _ in 0..turned {
            turn(&mut range);
        }
        range.events.clear();
        range
    }

    #[test]
    fn a_trigger_that_is_pushed_forward_fires_again_while_it_is_held() {
        let after = |gun: Weapon, steps: u16| {
            let mut range = Range::with([gun, PISTOL], &[]);
            range.go(FIRE, steps);
            range.go(NOTHING, 40);
            range.shots.len()
        };
        let plain = Weapon {
            again: None,
            ..DOUBLE
        };
        for steps in 1..=24 {
            // Let go, not one more comes.
            assert_eq!(after(DOUBLE, steps), usize::from(steps.div_ceil(6)));
            assert_eq!(after(plain, steps), 1);
        }
        assert!(after(AUTOMATIC, 13) > after(DOUBLE, 13), "auto is faster");
    }

    #[test]
    fn what_is_fired_by_holding_on_kicks_more_and_strays_further() {
        let mut range = turned_on(0, DOUBLE, &[]);
        range.go(AIM, 20);
        range.go(Command { fire: true, ..AIM }, 7);
        range.go(AIM, 20);
        range.go(Command { fire: true, ..AIM }, 1);
        range.go(NOTHING, 20);
        range.go(FIRE, 7);
        let shots = range.shots.iter();
        let shots: Vec<_> = shots
            .map(|shot| (shot.recoil.up, shot.recoil.side, shot.spread))
            .collect();
        let (first, held) = ((200, 50, 20), (300, 75, 40));
        assert_eq!(
            shots,
            [first, held, first, (200, 50, 300), (300, 75, 360)],
            "a new pull is a first shot again"
        );
    }

    #[test]
    fn a_new_pull_is_as_quick_as_on_another_trigger() {
        for gun in [DOUBLE, AUTOMATIC] {
            let mut range = turned_on(u8::from(gun == AUTOMATIC), gun, &[]);
            range.go(FIRE, 1);
            range.go(NOTHING, 1);
            range.go(FIRE, 1);
            range.go(NOTHING, 1);
            assert_eq!(range.shots.len(), 1);
            range.go(NOTHING, 1);
            assert_eq!(range.shots.len(), 2);
        }
    }

    #[test]
    fn safe_auto_and_bursts_stay_as_they_are_with_any_trigger() {
        let plain = Weapon {
            again: None,
            ..DOUBLE
        };
        for turned in 1..4 {
            let [with, without] = [DOUBLE, plain].map(|gun| {
                let mut range = turned_on(turned, gun, &[]);
                for steps in [1, 9, 3, 40] {
                    range.go(FIRE, steps);
                    range.go(NOTHING, 7);
                }
                (range.shots, range.events)
            });
            assert_eq!(with, without);
        }
        // Nor does it work a pump.
        let pump = Weapon {
            again: DOUBLE.again,
            ..PUMP
        };
        let mut range = Range::with([pump, PISTOL], &[]);
        range.go(FIRE, 100);
        assert_eq!(range.shots.len(), 1);
    }

    #[test]
    fn a_trigger_held_on_an_empty_gun_clicks_once() {
        let mut range = Range::with([DOUBLE; 2], &[5]);
        range.go(FIRE, 200);
        assert_eq!(range.shots.len(), 5);
        assert!(range.shots[4].last);
        let more = [Event::DryFired, REFUSED(Why::Empty)];
        assert_eq!(range.events[5..], more, "after the five cases");
        assert_eq!(
            (range.inside(), range.spares()),
            ((false, Some(0)), vec![5])
        );
        // Let go with the last shot, it does not even click.
        let mut range = Range::with([DOUBLE; 2], &[]);
        range.go(FIRE, 25);
        range.go(NOTHING, 40);
        assert_eq!((range.shots.len(), range.events.len()), (5, 5));
    }

    #[test]
    fn turning_the_selector_ends_what_was_held() {
        let turns = Command { fire: true, ..TURN };
        // To auto, which fires for as long as it is held.
        let mut range = turned_on(0, DOUBLE, &[]);
        range.go(FIRE, 7);
        range.go(turns, 1);
        range.go(FIRE, 3);
        assert_eq!(range.shots.len(), 3, "at the pace of auto");
        assert_eq!(range.shots[2].recoil.up, DOUBLE.recoil.up);
        // On to a burst, to safe and to semi again: each takes a new pull.
        for turned in 1..4 {
            let mut range = turned_on(turned, DOUBLE, &[]);
            range.go(FIRE, 1);
            range.go(turns, 1);
            let before = range.shots.len();
            range.go(FIRE, 30);
            assert_eq!(range.shots.len(), before, "{turned}");
        }
        // Once around, back to semi.
        let mut range = turned_on(0, DOUBLE, &[]);
        range.go(FIRE, 1);
        range.go(NOTHING, 1);
        for _ in 0..4 {
            turn(&mut range);
        }
        range.go(FIRE, 7);
        assert_eq!(range.shots.len(), 3);
    }

    #[test]
    fn another_gun_does_not_fire_from_a_pull_that_was_for_the_first() {
        let other = Command {
            fire: true,
            ..OTHER
        };
        let mut range = turned_on(0, DOUBLE, &[]);
        range.go(FIRE, 7);
        range.go(other, 60);
        assert_eq!((range.hands.out(), range.shots.len()), (1, 2));
        range.go(OTHER, 1);
        range.go(other, 7);
        assert_eq!(range.shots.len(), 4);
        assert_eq!(range.shots[2].recoil.up, DOUBLE.recoil.up, "a first shot");
        // Back again before the other one was out.
        range.go(FIRE, 5);
        range.go(other, 60);
        assert_eq!(range.shots.len(), 4);
    }

    #[test]
    fn a_reload_or_a_look_ends_what_was_held() {
        let with = |command: Command| Command {
            fire: true,
            ..command
        };
        let magazine = Magazine {
            holds: 30,
            rounds: 30,
            ..DOUBLE.magazine
        };
        let gun = Weapon { magazine, ..DOUBLE };
        // A tap reloads, held on it checks, and the last looks into the chamber.
        for (command, steps, stage) in [
            (RELOAD, 3, Stage::MagazineOut),
            (RELOAD, 18, Stage::Check),
            (CHAMBER, 1, Stage::Chamber),
        ] {
            let mut range = turned_on(0, gun, &[5]);
            range.go(FIRE, 1);
            range.go(with(command), steps);
            range.go(FIRE, 1);
            let doing = range.hands.doing().map(|doing| doing.stage);
            assert_eq!(doing, Some(stage));
            let before = range.shots.len();
            range.go(FIRE, 200);
            assert_eq!(range.hands.doing(), None);
            assert_eq!(range.shots.len(), before, "{stage:?}: not once it is done");
            range.go(NOTHING, 1);
            range.go(FIRE, 7);
            assert_eq!(range.shots.len(), before + 2);
        }
    }

    #[test]
    fn a_strike_ends_what_was_held() {
        let strike = Command {
            strike: true,
            ..FIRE
        };
        // Right after a shot, and just before the next one.
        for held in 1..=6 {
            let mut range = turned_on(0, DOUBLE, &[]);
            range.go(FIRE, held);
            range.go(strike, 2);
            assert!(range.hands.is_striking(), "after {held} steps");
            let before = range.shots.len();
            range.go(FIRE, 200);
            assert!(!range.hands.is_striking());
            assert_eq!(range.shots.len(), before, "not once it is done");
            range.go(NOTHING, 1);
            range.go(FIRE, 7);
            assert_eq!(range.shots.len(), before + 2);
        }
    }

    #[test]
    fn a_muzzle_that_is_pushed_up_ends_what_was_held() {
        let mut range = turned_on(0, DOUBLE, &[]);
        range.go(FIRE, 1);
        range.hands.crowded = 5;
        range.go(FIRE, 20);
        range.hands.crowded = 0;
        range.go(FIRE, 20);
        assert_eq!((range.shots.len(), range.events.len()), (1, 1));
    }

    /// The mode that is remembered is a position of the selector, whatever trigger is behind it.
    #[test]
    fn a_remembered_mode_goes_with_any_trigger() {
        let fired = |turned, again| {
            let gun = Weapon { again, ..DOUBLE };
            let mut range = turned_on(0, gun, &[]);
            range.hands = Hands::new(&Loadout {
                weapons: [Some(gun), None],
                dials: [[turned, 0, 0], [0; 3]],
                ..Loadout::default()
            });
            range.go(NOTHING, 20);
            range.go(FIRE, 7);
            (range.hands.mode(), range.shots.len())
        };
        let (semi, auto) = (Some(Mode::Semi), Some(Mode::Auto));
        assert_eq!(fired(0, DOUBLE.again), (semi, 2));
        assert_eq!(fired(0, None), (semi, 1));
        assert_eq!(fired(1, DOUBLE.again), (auto, 2));
        assert_eq!(fired(1, None), (auto, 2));
        // Left on safe, it begins ready to fire.
        assert_eq!(fired(3, DOUBLE.again), (semi, 2));
    }
}
