# Logging

Decided: whatever wants to log puts the message in a channel and carries on. A thread of
its own takes messages out and writes them. The game never waits for the logger.

Its purpose, also decided: **finding out what happened** after a bug or a crash.

```mermaid
flowchart LR
  loop["Game loop"] --> send
  net["Network"] --> send
  audio["Audio"] --> send
  send{"Room in<br/>the channel?"}
  send -- "yes" --> ch["Bounded channel"]
  send -- "no" --> drop["Drop and count"]
  ch --> log["Logger thread"]
  log --> file["JSON file"]
  log --> term["Terminal"]
```

## Rules

- **Sending never blocks.** The channel has a fixed size. If it is full, for example
  because the disk hangs, the message is dropped and counted, and the logger writes
  "214 messages dropped" once it catches up. An endless channel would eat memory instead,
  and a blocking one would freeze the game.
- **Only the logger thread touches files**, including starting a new one and deleting old
  ones.
- **Nothing per frame above `trace`**, which release builds leave out completely. Things
  that happen all the time are summed up, such as frame times once every 10 seconds.
- **The rules crate does not log.** `backup-sim` returns events, and the game
  logs those. That keeps raids repeatable.
- **The end is not lost**, because the last lines before a crash matter most. See below.

## Structured logs

Decided: every message is an event with named fields, not a sentence with values baked in.
It is written as JSON, one event per line.

```rust
info!(event = "raid_ended", raid_id = %id, mode = "tunnels", wave = 7, outcome = "died");
```

```json
{"ts":"2027-01-31T19:04:11.218Z","level":"info","service":"game","version":"0.4.0","session_id":"7c1f...","event":"raid_ended","raid_id":"b52e...","mode":"tunnels","wave":7,"outcome":"died"}
```

- **`event` is a fixed name** in `snake_case`, listed in one place in the code. Searches and
  dashboards depend on it, so renaming one is a breaking change.
- **What enemies do** is `enemy_acted`, with `who` and `did`: `Sprayed`, `Braced`, `Charged` and `Crashed` are the
  welder's fire and a boss who runs somebody down. `Noticed`, `WoundUp` and `Fired` are also how one follows a hunt: when a
  sniper was sure, aimed and shot. `Signalled` is a UGV Mast that is about
  to call others, and `Called` that it has. `Fumbled` is somebody clumsy who lost a moment. `enemy_wounded` has `weak`, whether it was in a weak part, and
  like `player_hurt` it has `how`: `Shot` or, for a strike with a gun, `Blow`. `Walking` is what a step on two
  broken legs does, to an enemy or, without a `who`, to the player. If another player's shot did it, `player_hurt` has `player`
  instead of `who`. The `limb` in `wound` has its side, such as `LeftArm`. `crossfire` says that another
  enemy, `by`, hit `who`: a friend in the way, or somebody of another faction. All of them are `debug`.
- **A strike** is `strike_swung` when the gun goes ahead, and then `enemy_wounded`, or `strike_knocked` with the
  `block` if a wall was in the way, or nothing if there was only air. Both are `debug`.
- **What is made at the workbench** is `recipe_made`, with the `recipe` and the `rows` of the stash.
- **The range** is `range_opened` and `range_closed`, with how many `shots` were fired and with how many `guns`.
  `targets_set_up` and `round_chosen` are what is done there. None of the events of a raid's beginning or end come from it, except `raid_loaded`.
- **Whatever goes off** is `blast`, with `what` and where. `grenade_handled` is each thing done with one in the hand, and `launcher_chosen` the change to the launcher under a gun or back.
- **The free kit** is `kit_given`, when the lounge opens for somebody without a gun who cannot pay for one.
- **A large level** is drawn in parts that are made on the way. If one cannot be, that is `ground_missing`, a `warn` with the
  `error`, and the simple one that is seen from afar stays.
- **The lasting connection** to the server is `connection_up` and `connection_lost`, with `why`. That it cannot be opened again
  is only `debug`. `people_unanswered` is something about friends or the party that was asked in vain.
- **What is done at home** is asked for at the server. `deal_refused` says that it was not done, with `why`, and `data_differs` that
  what one has was put right after that, or because something else was there.
- **A raid with others** has the `mode` `together` and the `raid_id` that everybody in it has, also at the server. `raid_not_joined`
  says that somebody could not go with their party, `came_home` that the game has taken over what they have after it, and
  `party_changed` that they were told of another map or of a raid that does not begin.
- **On every line:** `ts` (UTC), `level`, `service`, `version` and `session_id`. During a
  raid also `raid_id` and `step`, which lead straight to the moment in its recording.
- **Units are in the name**, such as `frame_ms`, and numbers stay numbers.
- **The terminal shows readable text** in development. The files are always JSON.

**Loki and Grafana** can then be added without touching the code. Players' logs stay on their
machines.

## When it crashes

A crash is the one time waiting is fine: there is no game left to hold up.

| What happened | What still gets written |
| --- | --- |
| Normal exit | The logger empties the channel, for at most a second |
| Panic in Rust | The panic hook writes the message and backtrace to a crash report itself, then lets the logger empty the channel |
| Crash in C++ or the graphics driver | No panic hook runs. A small second process, started with the game, notices, and saves a minidump next to the log |
| Killed, or power lost | What the logger had written. It writes out at least once a second, and at once for errors |

```mermaid
flowchart LR
  rust["Panic in Rust"] --> hook["Panic hook"]
  native["Crash in C++<br/>or the driver"] --> helper["Helper process<br/>saves a minidump"]
  hook --> report["Crash report folder"]
  helper --> report
  logs["Last logs"] --> report
  rec["Raid recording"] --> report
  report -- "next start" --> offer["Game offers to open it"]
```

A **crash report** is a folder: the crash itself, the last logs, the version, graphics
card and settings, and the raid's recording. On the next start the game says that it
crashed and offers to open that folder. **Nothing is sent anywhere** unless the player
does it.

- **Flight recorder:** the last few thousand `debug` messages are kept in memory and only
  written into a crash report. Detail when it is needed, small logs when it is not.
- **Release builds keep their debug symbols** as a separate file with each release, or the
  backtraces would be bare addresses.

## Playing a bug back

Raids are repeatable (GAME.md), so a seed and the recorded inputs are the raid. The
recording is written during it by the logger's thread, through a channel of its own that
is large enough never to fill, and if it ever does the recording is marked incomplete.

`backup replay <recording>` then runs the same raid again, with or without a window, up to
the step that went wrong. A bug in the rules can be watched instead of guessed at, and the
recording can become a test. It has to be the same game version, so that is in the file.

## With what

`tracing` for the calls and `tracing-appender` for the channel and thread. Its
`non_blocking` writer is bounded, drops when full, and counts what it dropped. `tracing-subscriber` writes the JSON. Keep its
guard alive in `main`, or the last lines go missing. `crash-handler` and `minidumper` are
candidates for the second process. The text is still put together by
the caller; if that ever shows up in a profile, send the raw values and format them on the
logger thread.

beam and raylib print straight to the terminal by themselves. That is fine while loading,
but nothing should call beam's `log_*` functions during a raid.

## What is logged

| Where | What |
| --- | --- |
| Game | Version, graphics card, settings, screens opened, raid start and end with its seed, how long each took to load, connection changes, slow frames, errors |

- **Game:** `~/.local/state/backup/logs/`, on Windows `%LOCALAPPDATA%\insat.io\Backup\logs\`, a file a day, the last 7 kept. The settings
  screen has a button that opens the folder, for bug reports.
- **Never:** passwords, tokens, or addresses of players.

## Not everything is a log

A log line may be dropped, so nothing may depend on one. A raid's **recorded inputs**
have their own channel, and an incomplete recording says so.
