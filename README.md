# Backup

A small first-person extraction shooter: Tarkov's tension at a fraction of its size, built
from voxels and drawn like a PS1 game.

You go down into a dead factory with what you chose to bring, and hold out against what
lives there, wave after wave. After each one the lift has power for a moment. Leave with
what you found, or stay for one more? If you die, what you carried is gone. The radio says
backup is on its way.

**Status:** not a game yet. There are menus, a stash to pack, and one test room to walk
around and shoot in, with the G9.

## Development

Linux only. You need:

- Rust 1.85 or newer
- CMake, a C++17 compiler, and the X11 or Wayland development packages, for the engine

Cargo fetches the engine, [beam](https://github.com/Qinbeans/beam), by itself.

```sh
cargo run                                  # start the game
cargo test                                 # run the tests
cargo test --test window --test scenes -- --ignored   # and those that open windows
cargo run -- --screen room --frames 60 --shot room.png   # look at it without playing
```

The menus work with the arrow keys, Enter and Escape, or with the mouse. In the stash, drag
things with the mouse and turn them with R. In the room: W, A, S, D and the mouse, and Escape
for the menu there. 1 and 2 take out the weapons you wear. Hold the right
mouse button to aim, and click the left one to fire. Tap R to reload, and hold it to check
how full the magazine is. Only the G9 can be fired so far.

To shoot, open **Stash** in the lounge. Drag the G9 onto a weapon's place, a backpack onto its
own, and G9 magazines into the backpack: those are the ones you can reload with. Then choose
**Ready**.

`cargo run -- --help` lists the options, such as `--screen stash` to start at a screen, `--aim` and
`--red-dot` to look at the sights,
`--act 20:fire,40:reload` to let it play by itself for a picture, where every frame is one step,
`--windowed`, and `--wobble 0 --swim 0` if the picture makes you ill. Settings are kept in
`~/.config/backup/`, and the stash in `~/.local/share/backup/`.

## Plans

Start with the [roadmap](docs/ROADMAP.md). It links to the plans for the
[game](docs/GAME.md), [content packs](docs/CONTENT.md), [engine](docs/ENGINE.md), [voxel editor](docs/EDITOR.md),
[logging](docs/LOGGING.md) and [launcher](docs/LAUNCHER.md).
