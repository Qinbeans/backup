# Making a release

What others install: for Linux an archive to unpack and an RPM, both with the same program in them, and for
Windows an archive. Everything takes the number from the root `Cargo.toml`. The name of the release is in `src/config/release.rs`, and the title
page and `backup --version` show both. `None` there shows only the number.

## Try it here

```sh
CPUS=4 tools/release/build.sh test    # the fast tests, in the same container
CPUS=4 tools/release/build.sh         # both packages and SHA256SUMS, into target/packages
CPUS=4 tools/release/build.sh launcher # the launcher, into target/packages-launcher
```

It needs podman or docker, and about 1.5 GB for the image. It packs what is **committed**, not what is lying in the
folder. The first time takes long, as it fetches and builds everything; after that only the game is built
again. `podman rmi localhost/backup-release` and removing `target/release-build` free the space.

It is built in AlmaLinux 9, so that the program needs no newer C library than 2.34 and runs on any Linux
from 2022 on. The build stops if that is ever no longer so, if somebody's home folder is named in the
program, or if something in it has no licence.

## Try it on Windows

Somebody does it on a real computer before a release, with one command in the
folder of the game:

```powershell
powershell -ExecutionPolicy Bypass -File tools\check-windows.ps1
```

It tests, builds and packs the game and the launcher, opens both from their archives, and says at the end what has passed
and what has failed. The first time takes about an hour. Windows open and close by themselves meanwhile, so leave the mouse
alone. It needs Rust, Git, Visual Studio or its Build Tools with "Desktop development with C++", and Python for the
licences. If something is missing, it says what, and does nothing else. Your stash and settings are left alone.

The archives are then in `target\packages` and `target\packages-launcher`. They have no addresses in them, so they are for
trying things and not for a release.

## What GitHub has to know

All of this is set once, under Settings, Secrets and variables, Actions, or with `gh`. The addresses are nowhere in this
repository, and as secrets they are blotted out in what a run prints. `gh secret set` asks for the value, so that it does
not stay in the history of the shell.

| Name | Kind | What | Without it |
| --- | --- | --- | --- |
| `BACKUP_SERVER` | secret | the game's server, `https://...` with no slash at the end | the game is only played alone |
| `BACKUP_ISSUER` | secret | where players sign in, exactly as the provider calls itself | no launcher |
| `BACKUP_CLIENT_ID` | secret | what the launcher is called there | no launcher |
| `BACKUP_RELEASE_KEY` | variable | the public key, below | no launcher |
| `BACKUP_RELEASE_SECRET_KEY` | secret | the secret key, below | no manifest: the launcher cannot install the release |
| `BACKUP_RELEASE_PASSWORD` | secret | its password, if it has one | |

```sh
gh secret set BACKUP_SERVER
gh secret set BACKUP_ISSUER
gh secret set BACKUP_CLIENT_ID
```

Whatever is missing, the run warns of it and makes the rest.

### The key for the launcher

The launcher only installs releases whose manifest is signed ([LAUNCHER.md](LAUNCHER.md)). This is needed once, on a
computer that is trusted:

```sh
minisign -G -E -p backup.pub -s backup.key
gh secret set BACKUP_RELEASE_SECRET_KEY < backup.key
gh secret set BACKUP_RELEASE_PASSWORD
gh variable set BACKUP_RELEASE_KEY --body "$(sed -n 2p backup.pub)"
```

Keep `backup.key` and its password in a second place too, and nowhere in this folder: launchers that are out there believe
no other key.

## Make one

1. Raise the version in `Cargo.toml`, and that in `launcher/Cargo.toml` if anything in `launcher` has changed since the
   last release. Set the name, and write `docs/releases/VERSION.md`. The notes go into both packages and onto the page of
   the release. Take out everything marked `TO BE CHECKED`.
2. **Run all tests** on exactly what is to be released, as **no workflow runs any**: `cargo test --workspace` and
   `cargo test --test window --test scenes -- --ignored`, then `cargo test` in `launcher`, and
   `tools/check-windows.ps1` on a Windows computer, as above. If one fails, there is no release.
3. Merge it, then on GitHub: **Actions, Release, Run workflow**, or `gh workflow run release.yml`. It only runs when it is
   started by hand. It refuses a version that has a tag, a draft or no notes.
4. The game and the launcher are built for Linux and Windows side by side, and leave a **draft**, which only we see. If
   the game for Linux fails, there is none. If anything else fails, the run is red, but the draft is there with
   the rest, and says what is missing. To try again, delete the draft and run the failed jobs once more.
5. **Try it:** download the packages from the draft, and play a raid on a computer that has never had the game.
6. **Publish** the draft. That makes the tag. To do it again instead, delete the draft first.

The archives for Windows are made by `tools/package-windows.ps1` and `tools/release/launcher/package.ps1`. The jobs for
Windows start each program once from its archive, with `tools/try-windows.ps1` and
`tools/release/launcher/try.ps1`. They have no graphics card, so there the game opens no window.

The licences ask that whoever gets the packages can also get the source, so the tag has to stay, and whoever
passes the packages on has to pass on the source too.

Only what is in `packs/core` goes along, never the sources of the art, the documents or the tools.
