# Making a release

What others install: for Linux an archive to unpack and an RPM, both with the same program in them, and for
Windows an archive. Everything takes the number from the root `Cargo.toml`. The name of the release is in `src/config/release.rs`, and the title
page and `backup --version` show both. `None` there shows only the number.

## Try it here

```sh
CPUS=4 tools/release/build.sh test    # the fast tests, as the release runs them
CPUS=4 tools/release/build.sh         # both packages and SHA256SUMS, into target/packages
```

It needs podman or docker, and about 1.5 GB for the image. It packs what is **committed**, not what is lying in the
folder. The first time takes long, as it fetches and builds everything; after that only the game is built
again. `podman rmi localhost/backup-release` and removing `target/release-build` free the space.

It is built in AlmaLinux 9, so that the program needs no newer C library than 2.34 and runs on any Linux
from 2022 on. The build stops if that is ever no longer so, if somebody's home folder is named in the
program, or if something in it has no licence.

## The key for the launcher

The launcher only installs releases whose manifest is signed ([LAUNCHER.md](LAUNCHER.md)). This is needed once, on a
computer that is trusted:

```sh
minisign -G -E -p backup.pub -s backup.key
```

On GitHub, under Settings, Secrets and variables, Actions: the whole text of `backup.key` is the secret
`BACKUP_RELEASE_SECRET_KEY`, its password the secret `BACKUP_RELEASE_PASSWORD`, and the second line of `backup.pub` the
**variable** `BACKUP_RELEASE_KEY`. Launchers are built with that one, too. Keep a copy of `backup.key` elsewhere: launchers
that are out there believe no other. Without the secret, a release has no manifest, and the workflow warns of it.

## Make one

1. Raise the version in `Cargo.toml`, set the name, and write `docs/releases/VERSION.md`. The notes go into both
   packages and onto the page of the release. Take out everything marked `TO BE CHECKED`.
2. Merge it, then on GitHub: **Actions, Release, Run workflow**, or `gh workflow run release.yml`. It only runs when it is
   started by hand. It refuses a version that has a tag, a draft or no notes.
3. It leaves a **draft**, which only we see. If only the part for Windows fails, the run is red, but the draft is
   there with the packages for Linux, and says that Windows is missing. To try again, delete the draft
   and run the failed jobs once more.
4. **Try it:** download the packages from the draft, and play a raid on a computer that has never had the game.
5. **Publish** the draft. That makes the tag. To do it again instead, delete the draft first.

The archive for Windows is made by `tools/package-windows.ps1`, which also runs on any Windows computer. Its job
builds and starts the program, but it has no graphics card to open a window with, and to save minutes it runs no
tests. **Actions, Windows** runs them.

The licences ask that whoever gets the packages can also get the source, so the tag has to stay, and whoever
passes the packages on has to pass on the source too.

Only what is in `packs/core` goes along, never the sources of the art, the documents or the tools.
