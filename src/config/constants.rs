pub const TITLE: &str = "Backup";

/// The window's size when it does not cover the screen.
pub const WINDOW_SIZE: (i32, i32) = (1280, 720);

/// Lines in the small picture everything is drawn at.
pub const PICTURE_HEIGHT: i32 = 240;

/// Frames a second at most. The rules run at their own pace.
pub const FRAME_LIMIT: i32 = 120;

/// Near-black with a sick green.
pub const FOG_COLOR: [u8; 3] = [9, 15, 11];
/// Where fog starts and where it hides everything, in metres.
pub const FOG_RANGE: [f32; 2] = [2.0, 13.0];
