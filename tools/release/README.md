# Backup

A small first-person extraction shooter, built from voxels and drawn like a PS1 game. This is a
demo that you play alone.

**Start it** with `./backup` in this folder, or with **Backup** in the menu of your desktop if you installed the
RPM. The folder can be anywhere, but `packs` has to stay beside `backup`.

**It needs** 64-bit Linux from 2022 or later (glibc 2.34), a graphics card with OpenGL 3.3, and X11 or
Wayland.

**The keys** are in `NOTES.md`, and in the game under Settings, Keys. `./backup --help` lists what can be said when it is started,
such as `--windowed`.

**Your files** are not in this folder, so a new version finds them again:

| What | Where |
| --- | --- |
| What you own, and your character | `~/.local/share/backup/` |
| Settings | `~/.config/backup/` |
| Logs and crash reports | `~/.local/state/backup/` |

Delete the first folder to begin again. The logs stay on your computer. If the game crashes, the newest
folder in `~/.local/state/backup/crashes/` says why. Have a look at it before you send it to anybody: it names
your graphics card and may have paths of your computer in it.

**Licences** of what the game is built from are in `LICENCES.txt` and `LICENCES-rust.html`.
