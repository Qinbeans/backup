# Backup

A small first-person extraction shooter: Tarkov's tension at a fraction of its size, built
from voxels and drawn like a PS1 game.

You go down into a dead factory with what you chose to bring, and hold out against what
lives there, wave after wave. After each one the lift has power for a moment. Leave with
what you found, or stay for one more? If you die, what you carried is gone. The radio says
backup is on its way.

**Status:** a first demo. There are menus, a stash to pack, five guns, and one room with two
bandits in it. Kill both and a way out opens. Take it, or see who comes when you stay.

## Development

On Linux or Windows. You need:

- Rust 1.85 or newer
- for the engine, on Linux: CMake, a C++17 compiler, and the X11 or Wayland development packages
- for the engine, on Windows: Git, and Visual Studio or its Build Tools, with "Desktop
  development with C++"

Cargo fetches the engine, [beam](https://github.com/Qinbeans/beam), by itself.

```sh
cargo run                                  # start the game
cargo test                                 # run the tests
cargo test --test window --test scenes -- --ignored   # and those that open windows
cargo run -- --screen room --frames 60 --shot room.png   # look at it without playing
```

The menus work with the arrow keys, Enter and Escape, or with the mouse. In the room:

| Key | What it does |
| --- | --- |
| W, A, S, D and the mouse | walk and look around |
| Shift | hold to sprint, for as long as your breath lasts |
| Space | jump; onto something waist-high, keep going towards it |
| Control | crouch: slower, quieter and steadier; press it again to get up, or hold it to crouch only that long |
| Z | lie down, and get up again |
| Q, E | hold to lean to the left or right |
| Left mouse button | fire; hold it down on auto |
| Right mouse button | hold to aim |
| R | tap to reload, hold to check how much is loaded |
| B | turn the fire selector to its next position: safe, semi, pump, auto or a burst, whatever the gun has |
| T | look the gun over |
| C | switch the torch or the laser on the gun on and off, if it has one. Enemies see you from further off while it is on |
| F | search a body, and stop searching |
| 1, 2 | take out the weapons you wear |
| Tab | open what you carry, and close it |
| Shift and click | on a thing: moves it to the other side, also in the stash |
| Rest the pointer | on a thing for a second: its details, with a diagram for guns, rounds and armour |
| F, or a right click | on what a trader offers: its details, compared with what you are wearing |
| Right click | on a thing: a list of what can be done with it, such as reading its details, looking at it closely, using a medkit, loading or unloading a magazine, or throwing it away |
| Drag, right drag, wheel | while looking at something closely: turn it, move it, and get closer |
| Escape | menu |

Aiming, firing, reloading or changing weapons breaks off a look or a check. When a gun does
nothing, the corner of the screen says why. The view tilts when you lean, which **Lean tilt**
in the settings turns off.

You begin with a G9 and the magazine in it. What you find on bodies is yours once you leave
through the portal, and all of it already helps in the raid you find it in, as soon as you stop
searching. A gun has to be on a weapon's place, and the magazine in it is as full as its owner left
it. You can also change what is fitted to your guns, and swap their magazines by hand.

To take something else, open **Stash** in the lounge. Drag a gun onto a weapon's place, a backpack onto its
own, and into the backpack what the gun is loaded with: G9 magazines, SMG9 magazines, or 00 buck
for the Bernard and the ADD. The magazine in a gun is the first of its places: drag another onto the
gun to swap it. A raid begins with what is in there. Turn things with R while you drag them. Then choose **Ready**.

Attachments are fitted there too. Drag a red dot, a shell holder or the folding irons onto a
gun: the guns that take it have a green frame. Click a gun to see what is on it, below the
backpack, and drag that back onto the tiles to take it off.

**Traders** are on the computer: choose **Terminal** in the main menu, then somebody, then **Buy**
or **Sell**. You begin with 500 CR. What you buy goes into the stash, and what you sell comes out
of its tiles, never from what you wear or have in the backpack. A gun, or a thing with something
on it, is chosen a second time before it is sold. Long lists go on: walk on with the arrows, or
click where it says more.

`cargo run -- --help` lists the options, such as `--screen stash` to start at a screen, `--aim` to
look at the sights, `--act 20:fire,40:left*60` to let it play by itself for a picture, where every
frame is one step and the last number is how many steps a key is held, `--stash new` to start
with what a new player has, without touching what is saved, `--windowed`, and `--wobble 0 --swim 0` if the picture makes you ill. Settings are kept in
`~/.config/backup/`, and the stash and the character
in `~/.local/share/backup/`; on Windows in `%APPDATA%\backup` and `%LOCALAPPDATA%\backup`. `--experience 700` starts as somebody with that much, who is not saved.

### A build for Windows

On GitHub, choose **Actions**, **Windows**, then **Run workflow**. The game is then at the bottom of
the page of that run, under **Artifacts**: unpack it and start `backup.exe`. Pull requests that
change how the game is built do this by themselves. To make the same yourself, on Windows and in
PowerShell:

```powershell
$env:CARGO_PROFILE_RELEASE_DEBUG = 'line-tables-only'   # for the backtraces in crash reports
cargo build --release
./tools/package-windows.ps1   # makes target/backup-windows-x86_64.zip
```

## Plans

Start with the [roadmap](docs/ROADMAP.md). It links to the plans for the
[game](docs/GAME.md), [content packs](docs/CONTENT.md), [engine](docs/ENGINE.md), [voxel editor](docs/EDITOR.md),
[logging](docs/LOGGING.md) and [launcher](docs/LAUNCHER.md).
