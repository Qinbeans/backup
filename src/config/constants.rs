pub const TITLE: &str = "Backup";

/// The window's size when it does not cover the screen.
pub const WINDOW_SIZE: (i32, i32) = (1280, 720);

/// Lines in the small picture everything is drawn at.
pub const PICTURE_HEIGHT: i32 = 240;
/// Lines of the world in a raid, which is behind all of that in a finer picture of its own.
pub const WORLD_HEIGHT: i32 = 480;

/// Frames a second at most that the player can choose, besides no limit. The rules run at their
/// own pace.
pub const FRAME_LIMITS: [u32; 5] = [60, 120, 144, 165, 240];
