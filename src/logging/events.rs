//! The name of every event there is. Searches depend on them: renaming one is a breaking
//! change.

pub const GAME_STARTED: &str = "game_started";
/// What it is drawn with: the graphics card, its vendor and the OpenGL version.
pub const WINDOW_OPENED: &str = "window_opened";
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
/// `count` files of ours were moved to where they are kept now.
pub const FILES_MOVED: &str = "files_moved";
/// There is nothing to play sound on. The game goes on without.
pub const NO_SOUND: &str = "no_sound";
pub const SONG_STARTED: &str = "song_started";
/// Something is not drawn that should be.
pub const BOXES_RAN_OUT: &str = "boxes_ran_out";
pub const NO_ROOM: &str = "no_room_in_stash";
/// The free kit, to a player who has no gun and cannot pay for one.
pub const KIT_GIVEN: &str = "kit_given";
/// Some ground near by is still drawn as it is from afar.
pub const GROUND_MISSING: &str = "ground_missing";

pub const RAID_LOADED: &str = "raid_loaded";
pub const RAID_STARTED: &str = "raid_started";
pub const RAID_ENDED: &str = "raid_ended";
/// The player goes to the range in the Workshop, and leaves it after so many `shots` with so many
/// `guns`. It is no raid, and nothing of it is kept.
pub const RANGE_OPENED: &str = "range_opened";
pub const RANGE_CLOSED: &str = "range_closed";
/// Its targets stand again.
pub const TARGETS_SET_UP: &str = "targets_set_up";
/// Another kind of `round` is fired there.
pub const ROUND_CHOSEN: &str = "round_chosen";
pub const PLAYER_BUMPED: &str = "player_bumped";
/// Any sound of a raid. There are many.
pub const SOUND_PLAYED: &str = "sound_played";
pub const FOOTSTEP: &str = "footstep";
pub const PLAYER_JUMPED: &str = "player_jumped";
pub const PLAYER_LANDED: &str = "player_landed";
pub const SHOT_FIRED: &str = "shot_fired";
/// Where a bullet or a pellet ended up.
pub const SHOT_STRUCK: &str = "shot_struck";
pub const DRY_FIRED: &str = "dry_fired";
/// The gun comes down in a strike, and meets a wall.
pub const STRIKE_SWUNG: &str = "strike_swung";
pub const STRIKE_KNOCKED: &str = "strike_knocked";
/// Something that hands do with a gun is finished, such as a stage of a reload.
pub const GUN_HANDLED: &str = "gun_handled";
/// A torch or a laser goes on or off.
pub const LIGHT_SWITCHED: &str = "light_switched";
pub const GOGGLES_TURNED: &str = "goggles_turned";
pub const SWAP_BEGAN: &str = "magazine_swap_began";
pub const SWAP_DONE: &str = "magazine_swap_done";
pub const MAGAZINE_CHECKED: &str = "magazine_checked";
pub const MAGAZINE_COUNTED: &str = "magazine_counted";
/// The player looks into the chamber: the number of the `round` in it, and whether it is `spent`.
pub const CHAMBER_SEEN: &str = "chamber_seen";
pub const SIGHT_SET: &str = "sight_set";
pub const SCOPE_RANGED: &str = "scope_ranged";
pub const FIRE_MODE_CHANGED: &str = "fire_mode_changed";
/// Something went off: `what`, and where.
pub const BLAST: &str = "blast";
/// What the player does with a grenade: `what`.
pub const GRENADE_HANDLED: &str = "grenade_handled";
/// The trigger is that of the launcher under the gun from now on, or no longer: `is_under`.
pub const LAUNCHER_CHOSEN: &str = "launcher_chosen";
/// What an enemy does: `did`.
pub const ENEMY_ACTED: &str = "enemy_acted";
pub const ENEMY_WOUNDED: &str = "enemy_wounded";
/// An enemy hit another one: `who` was hit, and `by` whom.
pub const CROSSFIRE: &str = "crossfire";
pub const PLAYER_HURT: &str = "player_hurt";
pub const PLAYER_DIED: &str = "player_died";
pub const PORTAL_OPENED: &str = "portal_opened";
/// Nobody took it.
pub const PORTAL_CLOSED: &str = "portal_closed";
/// The next enemies: `number`.
pub const WAVE_CAME: &str = "wave_came";
/// The boss: `who`, and whether it is `again`.
pub const BOSS_CAME: &str = "boss_came";
/// After all waves, enemies without end.
pub const FLOOD_CAME: &str = "flood_came";
/// The player began to use something to get better, and it helped.
pub const PLAYER_TREATS: &str = "player_treats";
pub const PLAYER_TREATED: &str = "player_treated";
/// The player went through the portal.
pub const PLAYER_ESCAPED: &str = "player_escaped";
pub const FRIEND_HURT: &str = "friend_hurt";
pub const FRIEND_DIED: &str = "friend_died";
pub const FRIEND_ESCAPED: &str = "friend_escaped";
/// For a kill: `experience`.
pub const EXPERIENCE_EARNED: &str = "experience_earned";
/// A point was put into a stat.
pub const POINT_SPENT: &str = "point_spent";
/// The player looks different from now on.
pub const LOOK_WORN: &str = "look_worn";
/// On a body.
pub const CONTAINER_OPENED: &str = "container_opened";
pub const THING_FOUND: &str = "thing_found";
/// The player was away from what they had put down for too long: `count` things.
pub const THINGS_LEFT_BEHIND: &str = "things_left_behind";
pub const THING_THROWN_AWAY: &str = "thing_thrown_away";
/// What there is to know about something could not be read.
pub const DETAILS_MISSING: &str = "details_missing";
/// From a trader, and to one: `kind`, `price`, how many were `sold`, and the `money` that is left.
pub const THING_BOUGHT: &str = "thing_bought";
pub const THING_SOLD: &str = "thing_sold";
/// Something was made at the workbench: the `recipe`, and the `rows` that the stash has now.
pub const RECIPE_MADE: &str = "recipe_made";
/// A gun was changed at the gunbench, and the `money` that is left.
pub const GUN_BUILT: &str = "gun_built";
pub const WEAPON_CARRIED: &str = "weapon_carried";
/// Firing or reloading did nothing, and `why`.
pub const GUN_REFUSED: &str = "gun_refused";

/// The server answers, or no longer does.
pub const SERVER_REACHED: &str = "server_reached";
pub const SERVER_LOST: &str = "server_lost";
/// It is of another minor version, `server`, so there are no raids.
pub const SERVER_APART: &str = "server_apart";
/// The lasting connection to it is open, or was cut or cannot be opened, and `why`.
pub const CONNECTION_UP: &str = "connection_up";
pub const CONNECTION_LOST: &str = "connection_lost";
/// It said something that this game does not understand.
pub const CONNECTION_NONSENSE: &str = "connection_nonsense";
/// Something about other people was asked in vain.
pub const PEOPLE_UNANSWERED: &str = "people_unanswered";
/// The server does not let the player into the raid that their party was called to.
pub const RAID_NOT_JOINED: &str = "raid_not_joined";
/// Others have changed something about the party that the player is told: the map, or that the raid
/// does not begin.
pub const PARTY_CHANGED: &str = "party_changed";
/// The server has said what the player has after a raid with others.
pub const CAME_HOME: &str = "came_home";
/// Messages were opened over the menu.
pub const MESSAGES_OPENED: &str = "messages_opened";
/// A raid that is over was written to a file, to be sent.
pub const RAID_KEPT: &str = "raid_kept";
/// What became of it: `state`.
pub const RAID_ANSWERED: &str = "raid_answered";
/// It cannot be sent, and `why`. Its file is still there.
pub const RAID_SET_ASIDE: &str = "raid_set_aside";
/// The server did not do what was done here.
pub const DEAL_REFUSED: &str = "deal_refused";
/// What is seen here is not what the server knows, and is put right.
pub const DATA_DIFFERS: &str = "data_differs";
