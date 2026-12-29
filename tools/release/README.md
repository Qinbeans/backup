# Backup

A small first-person extraction shooter, built from voxels and drawn like a PS1 game.

**Alone or together:** started by itself, it is played alone, and needs no account and no internet. With the **Backup
Launcher**, which is on the page of the same release, you sign in and can also go with up to three friends. If there is no
launcher on that page, this version is only played alone.

**Start it** with `./backup` in this folder, on Windows with `backup.exe`, or with **Backup** in the menu of your
desktop if you installed the RPM. The folder can be anywhere, but everything in it has to stay together.

**It needs** a graphics card with OpenGL 3.3, and 64-bit Linux from 2022 or later (glibc 2.34) with X11 or Wayland, or
64-bit Windows 10 or 11.

**The keys** are in `NOTES.md`, and in the game under Settings, Keys. `--help` lists what can be said when it is
started, such as `--windowed`.

**Your files** are not in this folder, so a new version finds them again:

| What | On Linux | On Windows |
| --- | --- | --- |
| What you own, and your character | `~/.local/share/backup/` | `%LOCALAPPDATA%\Qinbeans\Backup\` |
| Settings | `~/.config/backup/` | `%APPDATA%\Qinbeans\Backup\` |
| Logs and crash reports | `~/.local/state/backup/` | `%LOCALAPPDATA%\Qinbeans\Backup\` |

Delete `stash.json` and `character.json` to begin again. The logs stay on your computer. If the game crashes,
the newest folder in `crashes` says why. Have a look at it before you send it to anybody: it names
your graphics card and may have paths of your computer in it.

## Licence

Copyright (C) 2026 Qinbeans and the contributors to Backup. There is no warranty.

- **The code**, with the numbers and texts in `packs`, is under the GNU General Public License, version 3 only: see
  `LICENSE`.
- **Models, pictures, sounds and music** are under Creative Commons Attribution-ShareAlike 4.0: see `LICENSE-ART`.
- **The sad bun** on the first page and the name Backup are under neither of them.
- **What the game is built from** has its licences in `LICENCES.txt` and `LICENCES-rust.html`.

**The source** is at https://github.com/Qinbeans/backup, at the tag with the number of this version, such as `v0.5.0`.
