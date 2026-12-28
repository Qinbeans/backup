//! What each key does, in raylib's codes.

pub const FORWARD: i32 = 87; // W
pub const LEFT: i32 = 65; // A
pub const BACK: i32 = 83; // S
pub const RIGHT: i32 = 68; // D

/// Held down to sprint.
pub const SPRINT: i32 = 340; // Shift on the left
pub const JUMP: i32 = 32; // Space

/// Crouch, and lie down. The same key gets one up again.
pub const CROUCH: i32 = 341; // Control on the left
pub const PRONE: i32 = 90; // Z

/// Take out the first and the second weapon.
pub const WEAPONS: [i32; 2] = [49, 50]; // 1 and 2

/// Opens the menu in a raid, and goes back in one.
pub const ESCAPE: i32 = 256;

/// For menus, beside the ones for walking.
pub const UP_ARROW: i32 = 265;
pub const DOWN_ARROW: i32 = 264;
pub const LEFT_ARROW: i32 = 263;
pub const RIGHT_ARROW: i32 = 262;
pub const PAGE_UP: i32 = 266;
pub const PAGE_DOWN: i32 = 267;
pub const ENTER: i32 = 257;
pub const SPACE: i32 = 32;

/// To the next tab on that side.
pub const TAB_LEFT: i32 = 81; // Q
pub const TAB_RIGHT: i32 = 69; // E

/// All that there is to know about what a trader offers.
pub const DETAILS: i32 = 70; // F

/// Turns a thing on its side in the stash.
pub const TURN: i32 = 82; // R

/// Held down while clicking: a thing goes to the other side at once.
pub const QUICK: [i32; 2] = [340, 344]; // Shift
/// Opens the backpack in a raid and the stash in the lounge, and closes them.
pub const INVENTORY: i32 = 258; // Tab

/// Reloads, or checks what is loaded when it is held.
pub const RELOAD: i32 = 82; // R
/// Held down while reloading or looking the gun over is pressed: counts what is in the magazine,
/// or shows what is in the chamber.
pub const CLOSELY: [i32; 2] = [341, 345]; // Control
/// The next way to fire, for guns that have several.
pub const FIRE_MODE: i32 = 66; // B
/// Sets the sight on the gun in the next way: its ring, how bright it is, or its zoom.
pub const SIGHT: i32 = 86; // V
/// Switches a torch or a laser on the gun on and off.
pub const LIGHT: i32 = 67; // C
/// Looks the gun over from both sides.
pub const LOOK_OVER: i32 = 84; // T
/// Searches a body, and stops doing so.
pub const SEARCH: i32 = 70; // F
/// Lean to the left and to the right, in a raid.
pub const LEANING: [i32; 2] = [81, 69]; // Q and E

/// Fires.
pub const LEFT_BUTTON: i32 = 0;
/// Aims.
pub const RIGHT_BUTTON: i32 = 1;
/// Either moves what is looked at closely.
pub const SHOVING: [i32; 2] = [RIGHT_BUTTON, 2];
