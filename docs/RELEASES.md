# Making a release

What others install: an archive to unpack and an RPM, both with the same program in them. Everything takes the
number from the root `Cargo.toml`. The name of the release is in `src/config/release.rs`, and the title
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

## Make one

1. Raise the version in `Cargo.toml`, set the name, and write `docs/releases/VERSION.md`. The notes go into both
   packages and onto the page of the release. Take out everything marked `TO BE CHECKED`.
2. Merge it, then on GitHub: **Actions, Release, Run workflow**, or `gh workflow run release.yml`. It only runs when it is
   started by hand. It refuses a version that has a tag, a draft or no notes.
3. It leaves a **draft**, which only we see. Download the packages from it, and play a raid on a computer that has
   never had the game.
4. **Publish** the draft. That makes the tag. To do it again instead, delete the draft first.

Only what is in `packs/core` goes along, never the sources of the art, the documents or the tools.
