# Backup

A small first-person extraction shooter: Tarkov's tension at a fraction of its size, built
from voxels and drawn like a PS1 game.

You go down into a dead factory, out into the forest beside it, onto the dam above, or over the moor, with what you chose to bring, and
hold out against what lives there, wave after wave. After each one the lift has power for a moment. Leave with
what you found, or stay for one more? If you die, what you carried is gone. The radio says
backup is on its way.

**Status:** a first demo. There are menus, a stash to pack, five guns, and four places to go:
the Factory, the Forest, a valley at night that is 92 metres across, the Dam, a road full of cars with
galleries and a turbine hall below, and the Moor, a kilometre of hills where snipers and hunters look for you. Bandits and raiders come in
waves. After each a way out opens. Take it, or see who comes when you stay.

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
cargo run -- --start 11,63,70,0 --map forest --frames 60 --shot forest.png   # look at it without playing
```

The menus work with the arrow keys, Enter and Escape, or with the mouse. **Play** asks what kind of
raid, then where: on the map of the region the arrows go from place to place, and what has a lock
cannot be played yet. The place you went to last is chosen already. In a raid,
unless you put things on other keys:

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
| V | melee: strike whoever is right in front of you with the gun in your hands. It works with an empty one, too, and costs breath. The Breaker's hammer is swung with the fire key as well |
| X | set the sight: the next zoom of a scope, or how bright its dot is or whether it has its ring |
| Wheel | while aiming: up for a closer zoom or a brighter dot, down for the opposite |
| G | while aiming: go to the canted sight, if there is one on the gun, or back to the main one |
| H | swing the magnifier aside, if there is one on the gun, or back behind the sight |
| Page Up, Page Down | while looking through a scope: set it for 50 metres further or nearer. The distance stands in the glass |
| T | look the gun over |
| Control and R | count what is in the magazine or the tube. It takes longer than holding R |
| Control and T | open the gun a little and see which kind of round is in the chamber |
| Control and F | fold the stock of the gun in your hands, or open it. Folded, it kicks much more and is quicker to raise. In the stash and the backpack, right click the gun |
| C | switch the torch or the laser on the gun on and off, if it has one. Their beams are seen in dust and fog. Enemies see you from further off while it is on |
| F | search a body, and stop searching |
| F, on a thing | in the stash and what you carry: show its details at the side, and hide them again. They change with what you point at, and a click on them shows it large. On a gun: open its window, and close it again |
| 1, 2 | take out the weapons you wear |
| 3 | a grenade: hold the key, and let go to throw it. Held only shortly, it is tossed a few metres. With the pin out, the left mouse button lets the lever go, so that it lies there for less time, and the right one puts the pin back |
| 4 | the next kind of grenade that you carry |
| 5 | the launcher under your rifle, and back to the rifle |
| Tab | open what you carry, and close it |
| Shift and click | on a thing: moves it to the other side, also in the stash |
| Wheel, W and S, Page Up and Page Down | in a stash that is larger than the screen: scroll. The bar beside it can be dragged, and so can a thing over its edge |
| Wheel, W and S, Page Up and Page Down, Home and End | on the computer: go along a long list. W and S, or the arrows, go on while they are held. The bar beside it can be dragged, too |
| Click, or right click | on an empty place on a gun: what you have for it, and what the traders sell |
| Click | on what a trader offers: chooses it. Another click there, its button or Enter buys or sells it, and Shift with Enter sells all that is the same |
| Q and E, Tab, A and D, G | on the computer: the next tab, from buying to selling, the next type of things, and only what goes on the gun you wear |
| A and D, F, G | about your character, on the computer: the next part, your figure large, and its gear off and on |
| F, or a right click | on what a trader offers: its details, beside what you wear in its place or have on your gun |
| Right click | on a thing: a list of what can be done with it, such as reading its details, with a diagram for guns, rounds and armour, and for parts which guns they fit, looking at it closely, using a medkit, loading or unloading a magazine, or throwing it away |
| Click | twice on a gun: its window. There, on a part or on a +: what goes to that place. "Take it off" below the list does that, and so does dragging the part out |
| Drag, right drag, wheel | while looking at something closely, or on your own figure: turn it, move it, and get closer |
| Escape | menu |

Aiming, firing, striking, reloading or changing weapons breaks off a look or a check. When a gun does
nothing, the corner of the screen says why. The view tilts when you lean, which **Lean tilt**
in the settings turns off.

**Keys**, in the settings, changes the keys and mouse buttons of a raid. Choose something and press the new
one, alone or with Control. If something else had it, the two change places. Delete brings the usual key
back, and **Usual keys** all of them. Settings from before there was melee get V for it and X for the
sight, unless you had put something else there: what you chose stays where it is. Menus keep theirs, and Escape always opens the menu.

The game draws at most 240 pictures a second. **FPS limit**, under Settings and Interface, changes that:
60, 120, 144, 165, 240 or none. **Screen**, beside it, is the screen the game is on. Automatic is the one
your mouse is on when it starts, and on Windows the primary one. **Compass**, there too, is the strip at the top
of a raid with your heading in degrees: north is 0, east is 90. **Compass panel** is how solid the dark panel
behind it is, down to none at all.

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
backpack, and drag that back onto the tiles to take it off. A bag that you take off or put down keeps
what is in it: click it to look inside, and drag things in and out. Sell it empty. Vests that have pockets show them
under the vest. Click a plate carrier to see its plates, front and back, and drag others onto it. The
number on armour is how many points it has left: a hit that would do 60 damage takes 6.

**Traders** are on the computer: choose **Terminal** in the main menu, then somebody. You see what they
sell, and Tab goes to what they take. You begin with a G9, two magazines, a small vest and 500 CR. If you die or give up, what you had with you is gone. What you buy goes into the stash, and what
you sell comes out of its tiles, never from what you wear or have in the backpack. A gun, or a thing with
something on it, is chosen a second time before it is sold. The types beside the list show only one kind
of thing, such as AMMO or SIGHTS: change it with A and D, or click it. What is dim and has a lock with a 7 takes 7 points in
Charisma, and is closed until then. A full mark is beside what goes on
something you wear, and **G** lists only what goes on your gun.

**Character**, also on the computer, has your stats and what you look like. Every level gives a point for one of them. Choose FACE, HAIR, SHIRT or PANTS, and a
click on one shows it on your figure. A second click, Enter or **WEAR** puts it on. Looks are free and never lost.

The stash can be made larger: choose **Workshop** in the main menu, then **Workbench**. Each upgrade
uses up materials that are found on bodies, such as scrap, nuts and bolts and welding rods, comes after
the one before, and needs more points in Intelligence. The page shows what is still missing. What
is in the stash, the backpack and the pockets counts. Choose an upgrade twice to make it.

**The gunbench**, also in the **Workshop**, is closed until you have built it at the workbench. There you put a gun together: click a part or a +, and then
what you want there. You see the numbers and the price at once, and nothing is bought or changed until you click **Build**. It uses the parts that lie loose
in your stash first and buys the rest. **Save this gun** keeps it under a name, to build it again with one click.

**The market** in the **Terminal**, where players sell to each other, opens once you have built a radio at the workbench. It takes 6 points
in Intelligence, and a car battery and an antenna, which are found in vans and lorries and on machines. Until then you can only
take back what you have on sale.

**The range**, also in the **Workshop**, is closed until you have built it at the workbench. There you try out the guns
you own, alone and also without a connection. It works on a copy: nothing there is used up, lost, learned or saved, and rounds are free. Boards stand from 10
to 300 metres away, and targets shaped like people wear armour of every level. Some of them move, and none shoots back.
The corner says what each hit did, and how many shots and how long it took until one was down. The keys are those of a raid, except for:

| Key | On the range |
| --- | --- |
| F | set the targets up again |
| Tab | open your guns and parts, and close them. A gun is put in your hands there, and right click changes its parts. Nothing is for sale |
| Escape | menu: **Rounds** is which kind is in your gun, **Compare guns** is how each did, and **Leave** goes back to the Workshop |

`cargo run -- --help` lists the options, such as `--screen stash`, `--screen workbench`, `--screen gunbench` or `--screen range` to start at a screen (`--screen title` leaves out the splash), `--map forest` to say where, `--start X,Z,YAW,PITCH`
to stand somewhere at once, `--aim` to look at the sights, `--act 20:fire,40:left*60` to let it play by itself for a picture, where every
frame is one step and the last number is how many steps a key is held, `--stash new` to start
with what a new player has, without touching what is saved, `--windowed`, and `--wobble 0 --swim 0` if the picture makes you ill. Settings are kept in
`~/.config/backup/`, and the stash and the character
in `~/.local/share/backup/`; on Windows in `%APPDATA%\insat.io\Backup` and `%LOCALAPPDATA%\insat.io\Backup`. `--experience 700` starts as somebody with that much, who is not saved.

### A build for Windows

On Windows, with Python installed too. This tests, builds and packs the game and its launcher, and says at the end how
that went ([more](docs/RELEASES.md)). The game is then in `target\packages`:

```powershell
powershell -ExecutionPolicy Bypass -File tools\check-windows.ps1
```

## Plans

Start with the [roadmap](docs/ROADMAP.md). It links to the plans for the
[game](docs/GAME.md), [content packs](docs/CONTENT.md), [engine](docs/ENGINE.md), [voxel editor](docs/EDITOR.md),
[logging](docs/LOGGING.md) and [launcher](docs/LAUNCHER.md).

## Licence

Copyright (C) 2026 Qinbeans and the contributors to Backup.

- **The code**, with the numbers and texts in `packs/`, is under the GNU General Public License, version 3 only: see
  [LICENSE](LICENSE). Use it, change it and pass it on. Whoever passes on a version of it passes on its source as well.
- **Models, pictures, sounds and music**, in `packs/` and `art/`, are under Creative Commons
  Attribution-ShareAlike 4.0: see [LICENSE-ART](LICENSE-ART).
- **The sad bun** on the first page is the sign of Qinbeans and under neither of them, as is the name Backup. A
  version by somebody else needs its own.

What you send in to be added comes under the same licences.
