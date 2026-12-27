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
/// There is nothing to play sound on. The game goes on without.
pub const NO_SOUND: &str = "no_sound";
pub const SONG_STARTED: &str = "song_started";
pub const NO_ROOM: &str = "no_room_in_stash";

pub const RAID_STARTED: &str = "raid_started";
pub const RAID_ENDED: &str = "raid_ended";
pub const PLAYER_BUMPED: &str = "player_bumped";
/// Any sound of a raid. There are many.
pub const SOUND_PLAYED: &str = "sound_played";
pub const FOOTSTEP: &str = "footstep";
pub const SHOT_FIRED: &str = "shot_fired";
/// Where a bullet or a pellet ended up.
pub const SHOT_STRUCK: &str = "shot_struck";
pub const DRY_FIRED: &str = "dry_fired";
/// Something that hands do with a gun is finished, such as a stage of a reload.
pub const GUN_HANDLED: &str = "gun_handled";
pub const MAGAZINE_CHECKED: &str = "magazine_checked";
pub const FIRE_MODE_CHANGED: &str = "fire_mode_changed";
/// Firing or reloading did nothing, and `why`.
pub const GUN_REFUSED: &str = "gun_refused";
