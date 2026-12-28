//! What each key does in menus, in raylib's codes. Those of a raid can be changed, and are in
//! [`super::bindings`].

/// Opens the menu in a raid, and goes back in one.
pub const ESCAPE: i32 = 256;

pub const UP: [i32; 2] = [265, 87]; // The arrow and W
pub const DOWN: [i32; 2] = [264, 83]; // The arrow and S
pub const LEFT: [i32; 2] = [263, 65]; // The arrow and A
pub const RIGHT: [i32; 2] = [262, 68]; // The arrow and D
pub const PAGE_UP: i32 = 266;
pub const PAGE_DOWN: i32 = 267;
/// The first and the last of a long list.
pub const HOME: i32 = 268;
pub const END: i32 = 269;
pub const CHOOSE: [i32; 2] = [257, 32]; // Enter and Space

/// In the dialogue of messages, where letters are typed: the arrows, Enter and Backspace.
pub const ARROW_UP: i32 = UP[0];
pub const ARROW_DOWN: i32 = DOWN[0];
pub const ENTER: i32 = CHOOSE[0];
pub const ERASE: i32 = USUAL[1];

/// To the next tab on that side.
pub const TAB_LEFT: i32 = 81; // Q
pub const TAB_RIGHT: i32 = 69; // E

/// All that there is to know about what a trader offers.
pub const DETAILS: i32 = 70; // F

/// From what a trader sells to what they take, and back.
pub const ACROSS: i32 = 258; // Tab
/// Only what goes on the player's own gun, or everything again.
pub const OWN: i32 = 71; // G

/// Turns a thing on its side in the stash.
pub const TURN: i32 = 82; // R

/// Held down while clicking: a thing goes to the other side at once.
pub const QUICK: [i32; 2] = [340, 344]; // Shift

/// Puts something back on its usual key.
pub const USUAL: [i32; 2] = [261, 259]; // Delete and Backspace

pub const LEFT_BUTTON: i32 = 0;
/// Asks what can be done with something.
pub const RIGHT_BUTTON: i32 = 1;
/// Either moves what is looked at closely.
pub const SHOVING: [i32; 2] = [RIGHT_BUTTON, 2];
