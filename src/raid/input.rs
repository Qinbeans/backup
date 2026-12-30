use backup_sim::player::Posture;
use backup_sim::protocol::Command;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;
use beam::Manager;

use crate::config::bindings::{Action, Bindings};

/// Just short of straight up and down, where left and right lose their meaning.
const STEEPEST: f32 = 89.0;

/// Where the player looks, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// 0 is towards -z, and more is to the right.
    pub yaw: f32,
    /// More is up.
    pub pitch: f32,
}

impl Aim {
    pub fn new(yaw: f32, pitch: f32) -> Self {
        Self {
            yaw: yaw.rem_euclid(360.0),
            pitch: pitch.clamp(-STEEPEST, STEEPEST),
        }
    }

    /// That way, one long.
    pub fn ahead(self) -> Vec3 {
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        let (up, flat) = self.pitch.to_radians().sin_cos();
        Vec3::new(sin * flat, up, -cos * flat)
    }

    /// Where the breath carries it at this time, in seconds. `amount` is from 0 to 1.
    pub fn breathing(self, time: f32, amount: f32) -> Self {
        let (across, up) = ((time * 0.9).sin() * 0.22, (time * 1.7 + 1.0).sin() * 0.16);
        Self::new(self.yaw + across * amount, self.pitch + up * amount)
    }

    /// Follow the mouse, `x` pixels to the right and `y` towards you.
    pub fn turn(&mut self, x: f32, y: f32, sensitivity: f32) {
        *self = Self::new(self.yaw + x * sensitivity, self.pitch - y * sensitivity);
    }
}

/// Seconds for which the key to crouch is held if that is meant to last only as long.
const HOLDS: f32 = 0.3;
/// Seconds within which another key can still follow it.
const TAKES_BACK: f32 = 0.6;

/// The posture that the player wants. A short press changes it, and the next one changes it
/// back. Holding the key to crouch does so until it is let go.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stance {
    pub posture: Posture,
    /// Seconds for which the key to crouch has been held.
    held: f32,
    /// How it was before that key went down.
    before: Posture,
    /// It turned out to be meant for another key, so letting go of it does nothing.
    is_other: bool,
}

impl Stance {
    pub fn read(&mut self, keys: Keys, bindings: &Bindings, manager: &Manager, delta: f32) {
        let pressed =
            [Action::Crouch, Action::Prone].map(|action| bindings.is_pressed(action, manager));
        let held = bindings.is_down(Action::Crouch, manager);
        self.change(keys, pressed, held, delta);
        if bindings.is_meant_for_another(Action::Crouch, manager) {
            self.take_back();
        }
    }

    /// The key to crouch was only pressed for what it does together with another one. Whoever
    /// has held it for longer does crouch.
    fn take_back(&mut self) {
        if self.held <= TAKES_BACK && !self.is_other {
            self.posture = self.before;
            self.is_other = true;
        }
    }

    /// `pressed` is about the keys to crouch and to lie down, and `held` about the first.
    fn change(&mut self, keys: Keys, pressed: [bool; 2], held: bool, delta: f32) {
        let to = |posture| match self.posture == posture {
            true => Posture::Standing,
            false => posture,
        };
        if pressed[0] {
            (self.before, self.is_other) = (self.posture, false);
        }
        self.posture = match pressed {
            // Whoever wants to sprint or to jump gets up first.
            _ if keys.jump || (keys.sprint && keys.forward) => Posture::Standing,
            [true, _] => to(Posture::Crouching),
            [_, true] => to(Posture::Prone),
            _ if !held
                && self.held > HOLDS
                && !self.is_other
                && self.posture == Posture::Crouching =>
            {
                Posture::Standing
            }
            _ => self.posture,
        };
        self.held = if held { self.held + delta } else { 0.0 };
    }
}

/// The keys that are held down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    lean_left: bool,
    lean_right: bool,
    sprint: bool,
    jump: bool,
}

/// A key or button of which no press is lost, however short, and none is taken over from a
/// menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Press {
    held: bool,
    /// Pressed since the last step.
    new: bool,
}

impl Press {
    fn read(&mut self, pressed: bool, down: bool) {
        self.held = down && (self.held || pressed);
        self.new |= pressed;
    }

    fn is_on(self) -> bool {
        self.held || self.new
    }
}

/// What is done with the weapons.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weapons {
    pub aiming: bool,
    /// Torches and lasers are switched on, on whichever gun they are.
    pub light: bool,
    /// What is worn before the eyes is down.
    pub goggles: bool,
    fire: Press,
    mode: Press,
    reload: Press,
    look_over: Press,
    count: Press,
    chamber: Press,
    adjust: Press,
    canted: Press,
    magnifier: Press,
    fold: Press,
    strike: Press,
    /// To throw a grenade, for another kind of them, and for the launcher under the gun.
    throw: Press,
    choose: Press,
    under: Press,
    further: Press,
    nearer: Press,
    /// How many notches the wheel was turned up while aiming that no step has seen yet.
    wheel: f32,
    /// The one to have out.
    pub out: u8,
}

impl Weapons {
    /// With this one out.
    pub fn with(out: u8) -> Self {
        Self {
            out,
            ..Self::default()
        }
    }

    pub fn read(&mut self, bindings: &Bindings, manager: &Manager, aim_stays: bool) {
        let pressed = |action| bindings.is_pressed(action, manager);
        let down = |action| bindings.is_down(action, manager);
        self.aim(pressed(Action::Aim), down(Action::Aim), aim_stays);
        for (press, action) in [
            (&mut self.fire, Action::Fire),
            (&mut self.mode, Action::FireMode),
            (&mut self.reload, Action::Reload),
            (&mut self.count, Action::Count),
            (&mut self.look_over, Action::LookOver),
            (&mut self.chamber, Action::Chamber),
            (&mut self.adjust, Action::Sight),
            (&mut self.canted, Action::Canted),
            (&mut self.magnifier, Action::Magnifier),
            (&mut self.fold, Action::Fold),
            (&mut self.strike, Action::Melee),
            (&mut self.throw, Action::Throw),
            (&mut self.choose, Action::NextGrenade),
            (&mut self.under, Action::Launcher),
            (&mut self.further, Action::Further),
            (&mut self.nearer, Action::Nearer),
        ] {
            press.read(pressed(action), down(action));
        }
        self.turn(manager.get_mouse_wheel());
        for (weapon, action) in (0..).zip([Action::FirstGun, Action::SecondGun]) {
            if pressed(action) {
                self.out = weapon;
            }
        }
    }

    /// To be called after a step, which has seen every press until now.
    pub fn seen(&mut self) {
        self.presses()
            .into_iter()
            .for_each(|press| press.new = false);
        self.wheel -= f32::from(self.notch());
    }

    /// Take in how far the wheel was turned. It does nothing unless one aims.
    fn turn(&mut self, wheel: f32) {
        self.wheel = if self.aiming { self.wheel + wheel } else { 0.0 };
    }

    /// The next one: 1 up, -1 down.
    fn notch(&self) -> i8 {
        i8::from(self.wheel >= 1.0) - i8::from(self.wheel <= -1.0)
    }

    fn presses(&mut self) -> [&mut Press; 16] {
        let Self {
            fire,
            mode,
            reload,
            look_over,
            count,
            chamber,
            adjust,
            canted,
            magnifier,
            fold,
            strike,
            throw,
            choose,
            under,
            further,
            nearer,
            wheel: _,
            aiming: _,
            light: _,
            goggles: _,
            out: _,
        } = self;
        [
            fire, mode, reload, look_over, count, chamber, adjust, canted, magnifier, fold, strike,
            throw, choose, under, further, nearer,
        ]
    }

    /// Let go of everything, because a menu is opened.
    pub fn let_go(&mut self) {
        self.presses()
            .into_iter()
            .for_each(|press| *press = Press::default());
        self.wheel = 0.0;
    }

    fn aim(&mut self, pressed: bool, down: bool, stays: bool) {
        self.aiming = if stays { self.aiming ^ pressed } else { down };
    }
}

impl Keys {
    pub fn read(bindings: &Bindings, manager: &Manager) -> Self {
        let down = |action| bindings.is_down(action, manager);
        Self {
            forward: down(Action::Forward),
            back: down(Action::Back),
            left: down(Action::Left),
            right: down(Action::Right),
            lean_left: down(Action::LeanLeft),
            lean_right: down(Action::LeanRight),
            sprint: down(Action::Sprint),
            // However short it is.
            jump: down(Action::Jump) || bindings.is_pressed(Action::Jump, manager),
        }
    }

    /// The wheel turns a sight up with 1, whichever way its settings go.
    pub fn command(self, aim: &Aim, weapons: Weapons) -> Command {
        Command {
            forward: i8::from(self.forward) - i8::from(self.back),
            right: i8::from(self.right) - i8::from(self.left),
            yaw: Turn::from_degrees(aim.yaw),
            pitch: Turn::from_degrees(aim.pitch),
            lean: i8::from(self.lean_right) - i8::from(self.lean_left),
            posture: Posture::default(),
            sprint: self.sprint,
            jump: self.jump,
            aiming: weapons.aiming,
            light: weapons.light,
            goggles: weapons.goggles,
            fire: weapons.fire.is_on(),
            mode: weapons.mode.is_on(),
            reload: weapons.reload.is_on(),
            look_over: weapons.look_over.is_on(),
            count: weapons.count.is_on(),
            chamber: weapons.chamber.is_on(),
            adjust: weapons.adjust.is_on(),
            canted: weapons.canted.is_on(),
            magnifier: weapons.magnifier.is_on(),
            turn: weapons.notch(),
            // Once for each press.
            elevate: i8::from(weapons.further.new) - i8::from(weapons.nearer.new),
            fold: weapons.fold.is_on(),
            strike: weapons.strike.is_on(),
            throw: weapons.throw.is_on(),
            choose: weapons.choose.is_on(),
            under: weapons.under.is_on(),
            weapon: weapons.out,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouse_turns_the_way_it_moves() {
        let mut aim = Aim::new(0.0, 0.0);
        aim.turn(10.0, -20.0, 0.5);
        assert_eq!((aim.yaw, aim.pitch), (5.0, 10.0));
        aim.turn(-20.0, 0.0, 0.5);
        assert_eq!(aim.yaw, 355.0);
        aim.turn(0.0, 1e6, 0.5);
        assert_eq!(aim.pitch, -STEEPEST);
    }

    #[test]
    fn opposite_keys_cancel_out() {
        let keys = Keys {
            forward: true,
            back: true,
            right: true,
            lean_left: true,
            ..Keys::default()
        };
        let command = keys.command(&Aim::new(90.0, 45.0), Weapons::default());
        assert_eq!((command.forward, command.right, command.lean), (0, 1, -1));
        assert_eq!(command.yaw, Turn::from_degrees(90.0));
        assert_eq!(command.pitch, Turn::from_degrees(45.0));
    }

    #[test]
    fn the_same_key_gets_one_up_again() {
        use Posture::{Crouching, Prone, Standing};
        let still = Keys::default();
        let mut stance = Stance::default();
        // A press, and letting go of it at once.
        let mut press = |keys, crouch, lie| {
            stance.change(keys, [crouch, lie], crouch, 0.01);
            stance.change(keys, [false, false], false, 0.01);
            stance.posture
        };
        assert_eq!(press(still, true, false), Crouching);
        assert_eq!(press(still, true, false), Standing);
        assert_eq!(press(still, true, false), Crouching);
        assert_eq!(press(still, false, true), Prone);
        assert_eq!(press(still, true, false), Crouching);
        assert_eq!(press(still, false, true), Prone);
        assert_eq!(press(still, false, false), Prone);
        let (sprint, forward, jump) = (true, true, true);
        let sprints = Keys {
            sprint,
            forward,
            ..still
        };
        assert_eq!(press(sprints, false, false), Standing);
        assert_eq!(press(still, false, true), Prone);
        assert_eq!(press(Keys { jump, ..still }, false, false), Standing);
    }

    #[test]
    fn one_can_crouch_for_as_long_as_the_key_is_held() {
        let mut stance = Stance::default();
        stance.change(Keys::default(), [true, false], true, 0.1);
        for _ in 0..10 {
            stance.change(Keys::default(), [false, false], true, 0.1);
            assert_eq!(stance.posture, Posture::Crouching);
        }
        stance.change(Keys::default(), [false, false], false, 0.1);
        assert_eq!(stance.posture, Posture::Standing);
    }

    #[test]
    fn a_key_pressed_together_with_control_does_not_make_one_crouch() {
        use Posture::{Crouching, Prone, Standing};
        let still = Keys::default();
        for before in [Standing, Crouching, Prone] {
            let mut stance = Stance {
                posture: before,
                ..Stance::default()
            };
            stance.change(still, [true, false], true, 0.1);
            assert_ne!(stance.posture, before);
            stance.take_back();
            for held in [true, true, true, true, true, false] {
                stance.change(still, [false, false], held, 0.1);
                assert_eq!(stance.posture, before);
            }
            // The next press is one again.
            stance.change(still, [true, false], true, 0.1);
            assert_ne!(stance.posture, before);
        }
        // Whoever crouches by holding it goes on doing so.
        let mut stance = Stance::default();
        stance.change(still, [true, false], true, 0.1);
        stance.change(still, [false, false], true, 1.0);
        stance.take_back();
        assert_eq!(stance.posture, Crouching);
        stance.change(still, [false, false], false, 0.1);
        assert_eq!(stance.posture, Standing);
    }

    #[test]
    fn a_press_between_two_steps_still_counts() {
        let mut press = Press::default();
        press.read(true, false);
        assert!(press.is_on());
        press.new = false;
        press.read(false, false);
        assert!(!press.is_on());
        // Held since before, such as on a button of the menu.
        press.read(false, true);
        assert!(!press.is_on());
    }

    #[test]
    fn every_notch_of_the_wheel_gets_a_step_but_only_while_aiming() {
        let mut weapons = Weapons::default();
        weapons.turn(3.0);
        assert_eq!(weapons.notch(), 0);
        weapons.aiming = true;
        weapons.turn(2.0);
        weapons.turn(0.4);
        let mut steps = Vec::new();
        for _ in 0..3 {
            steps.push(weapons.notch());
            weapons.seen();
        }
        assert_eq!(steps, [1, 1, 0]);
        weapons.turn(-1.6);
        assert_eq!(weapons.notch(), -1);
        weapons.let_go();
        assert_eq!(weapons.notch(), 0);
    }

    #[test]
    fn a_scope_is_set_one_step_further_for_each_press() {
        let mut weapons = Weapons::default();
        let mut after = |pressed, down| {
            weapons.further.read(pressed, down);
            let command = Keys::default().command(&Aim::new(0.0, 0.0), weapons);
            weapons.seen();
            command.elevate
        };
        assert_eq!([after(true, true), after(false, true)], [1, 0]);
        assert_eq!([after(false, false), after(true, false)], [0, 1]);
    }

    #[test]
    fn aiming_by_holding_or_by_pressing_once() {
        let mut weapons = Weapons::default();
        let mut after = |pressed, down, stays| {
            weapons.aim(pressed, down, stays);
            weapons.aiming
        };
        assert!(after(true, true, false) && after(false, true, false));
        assert!(!after(false, false, false));
        assert!(after(true, true, true) && after(false, false, true));
        assert!(!after(true, true, true));
    }
}
