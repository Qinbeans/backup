//! What each key does, in raylib's codes.

pub const FORWARD: i32 = 87; // W
pub const LEFT: i32 = 65; // A
pub const BACK: i32 = 83; // S
pub const RIGHT: i32 = 68; // D

/// Take out the first and the second weapon.
pub const WEAPONS: [i32; 2] = [49, 50]; // 1 and 2

/// Opens the menu in a raid, and goes back in one.
pub const ESCAPE: i32 = 256;

/// For menus, beside the ones for walking.
pub const UP_ARROW: i32 = 265;
pub const DOWN_ARROW: i32 = 264;
pub const LEFT_ARROW: i32 = 263;
pub const RIGHT_ARROW: i32 = 262;
pub const ENTER: i32 = 257;
pub const SPACE: i32 = 32;

/// To the next tab on that side.
pub const TAB_LEFT: i32 = 81; // Q
pub const TAB_RIGHT: i32 = 69; // E

/// Turns a thing on its side in the stash.
pub const TURN: i32 = 82; // R

/// Reloads, or checks the magazine when it is held.
pub const RELOAD: i32 = 82; // R

/// Fires.
pub const LEFT_BUTTON: i32 = 0;
/// Aims.
pub const RIGHT_BUTTON: i32 = 1;
