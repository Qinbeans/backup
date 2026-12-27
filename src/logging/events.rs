//! The name of every event there is. Searches depend on them: renaming one is a breaking
//! change.

pub const GAME_STARTED: &str = "game_started";
pub const GAME_CLOSED: &str = "game_closed";
pub const GAME_FAILED: &str = "game_failed";
pub const PANICKED: &str = "panicked";
/// Lines were lost because too many were waiting: `count` of them.
pub const MESSAGES_DROPPED: &str = "messages_dropped";
/// A summary of the last ten seconds.
pub const FRAME_TIMES: &str = "frame_times";
pub const SHOT_SAVED: &str = "shot_saved";
pub const SCREEN_OPENED: &str = "screen_opened";
pub const SETTINGS_SAVED: &str = "settings_saved";
/// A file of ours could not be read or written.
pub const STORAGE_FAILED: &str = "storage_failed";
pub const NO_ROOM: &str = "no_room_in_stash";

pub const RAID_STARTED: &str = "raid_started";
pub const RAID_ENDED: &str = "raid_ended";
pub const PLAYER_BUMPED: &str = "player_bumped";
pub const FOOTSTEP: &str = "footstep";
pub const SHOT_FIRED: &str = "shot_fired";
pub const DRY_FIRED: &str = "dry_fired";
/// A stage of a reload is finished, or a look at the magazine.
pub const GUN_HANDLED: &str = "gun_handled";
pub const MAGAZINE_CHECKED: &str = "magazine_checked";
pub const NO_MAGAZINE: &str = "no_magazine";
