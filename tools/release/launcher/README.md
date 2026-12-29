# Backup Launcher

A small window with one button. It signs in, installs the game Backup, keeps it up to date and starts it.

**Start it** with **Backup Launcher** in the menu of your desktop if you installed a package, or with `backup-launcher` in
this folder, on Windows `backup-launcher.exe`. The folder can be anywhere.

**It needs** 64-bit Linux with WebKitGTK 4.1, which systems from 2022 or later have or offer, or 64-bit Windows 10 or 11.
Windows may say that it does not know who made it: we have not paid for that.

| What | On Linux | On Windows |
| --- | --- | --- |
| The game | `~/.local/share/backup-launcher/` | `%LOCALAPPDATA%\backup-launcher\` |
| Its log | `~/.local/state/backup/logs/` | `%LOCALAPPDATA%\insat.io\Backup\logs\` |

Removing the launcher leaves both, and also what you own in the game, which is in a folder of its own. That you have
signed in is kept with your system's passwords. **Sign out** removes it.

**A newer launcher** does not install itself. This one says when there is one, and opens the page that it is on.

## Licence

Copyright (C) 2026 Qinbeans and the contributors to Backup. There is no warranty. The code is under the GNU General
Public License, version 3 only: see `LICENSE`. The pictures are under Creative Commons Attribution-ShareAlike 4.0: see
`LICENSE-ART`. What it is built from has its licences in `LICENCES.txt` and `LICENCES-rust.html`.

**The source** is at https://github.com/Qinbeans/backup, in `launcher`, at the tag of the release that this came with.
