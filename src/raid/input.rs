use backup_sim::player::Posture;
use backup_sim::protocol::Command;
use backup_sim::utils::angle::Turn;
use beam::Manager;

use crate::config::keys;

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
    pub fn read(&mut self, keys: Keys, manager: &Manager, delta: f32) {
        let pressed = [keys::CROUCH, keys::PRONE].map(|key| manager.is_key_pressed(key));
        let held = manager.is_key_down(keys::CROUCH);
        self.change(keys, pressed, held, delta);
        let looks = [keys::RELOAD, keys::LOOK_OVER];
        if held && looks.into_iter().any(|key| manager.is_key_pressed(key)) {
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Weapons {
    pub aiming: bool,
    /// Torches and lasers are switched on, on whichever gun they are.
    pub light: bool,
    fire: Press,
    mode: Press,
    reload: Press,
    look_over: Press,
    count: Press,
    chamber: Press,
    adjust: Press,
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

    pub fn read(&mut self, manager: &Manager, aim_stays: bool) {
        let button = keys::RIGHT_BUTTON;
        let pressed = manager.is_mouse_button_pressed(button);
        self.aim(pressed, manager.is_mouse_button_down(button), aim_stays);
        let button = keys::LEFT_BUTTON;
        let pressed = manager.is_mouse_button_pressed(button);
        self.fire
            .read(pressed, manager.is_mouse_button_down(button));
        let closely = keys::CLOSELY
            .into_iter()
            .any(|key| manager.is_key_down(key));
        for (press, key, is_meant) in [
            (&mut self.mode, keys::FIRE_MODE, true),
            (&mut self.reload, keys::RELOAD, !closely),
            (&mut self.count, keys::RELOAD, closely),
            (&mut self.look_over, keys::LOOK_OVER, !closely),
            (&mut self.chamber, keys::LOOK_OVER, closely),
            (&mut self.adjust, keys::SIGHT, true),
        ] {
            let pressed = manager.is_key_pressed(key) && is_meant;
            press.read(pressed, manager.is_key_down(key));
        }
        for (weapon, key) in (0..).zip(keys::WEAPONS) {
            if manager.is_key_pressed(key) {
                self.out = weapon;
            }
        }
    }

    /// To be called after a step, which has seen every press until now.
    pub fn seen(&mut self) {
        self.presses()
            .into_iter()
            .for_each(|press| press.new = false);
    }

    fn presses(&mut self) -> [&mut Press; 7] {
        let Self {
            fire,
            mode,
            reload,
            look_over,
            count,
            chamber,
            adjust,
            aiming: _,
            light: _,
            out: _,
        } = self;
        [fire, mode, reload, look_over, count, chamber, adjust]
    }

    /// Let go of everything, because a menu is opened.
    pub fn let_go(&mut self) {
        self.presses()
            .into_iter()
            .for_each(|press| *press = Press::default());
    }

    fn aim(&mut self, pressed: bool, down: bool, stays: bool) {
        self.aiming = if stays { self.aiming ^ pressed } else { down };
    }
}

impl Keys {
    pub fn read(manager: &Manager) -> Self {
        Self {
            forward: manager.is_key_down(keys::FORWARD),
            back: manager.is_key_down(keys::BACK),
            left: manager.is_key_down(keys::LEFT),
            right: manager.is_key_down(keys::RIGHT),
            lean_left: manager.is_key_down(keys::LEANING[0]),
            lean_right: manager.is_key_down(keys::LEANING[1]),
            sprint: manager.is_key_down(keys::SPRINT),
            // However short it is.
            jump: manager.is_key_down(keys::JUMP) || manager.is_key_pressed(keys::JUMP),
        }
    }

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
            fire: weapons.fire.is_on(),
            mode: weapons.mode.is_on(),
            reload: weapons.reload.is_on(),
            look_over: weapons.look_over.is_on(),
            count: weapons.count.is_on(),
            chamber: weapons.chamber.is_on(),
            adjust: weapons.adjust.is_on(),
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
