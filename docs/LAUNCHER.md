# The launcher

A small Tauri window that installs Backup, keeps it up to date and starts it. Optional:
the game also runs without it. Linux only for now. The game is also built for Windows, but not
released there yet.

## What it does

1. Fetches the manifest of the latest release:
   `https://github.com/Qinbeans/backup/releases/latest/download/manifest.json`.
   That address always leads to the newest full release, needs no account, and does not
   count against GitHub's API limits.
2. Compares its version with the one installed, and shows what changed.
3. Downloads the build, checks its size and SHA-256, and unpacks it **beside** the old one.
4. Only then switches over. The previous version stays, to go back to.
5. Starts the game. If GitHub cannot be reached, it starts what is installed.

Settings and the stash live elsewhere, so no update or removal touches them.

```mermaid
flowchart TD
  start(["Open the launcher"]) --> fetch{"Manifest fetched,<br/>signature good?"}
  fetch -- "no" --> play["Start the installed version"]
  fetch -- "yes" --> newer{"Newer version?"}
  newer -- "no" --> play
  newer -- "yes" --> dl["Download beside the old one"]
  dl --> ok{"Size and<br/>SHA-256 match?"}
  ok -- "no" --> discard["Throw the download away"] --> play
  ok -- "yes" --> switch["Switch over, keep the old one"] --> play
```

## The manifest

```json
{
  "schema": 1,
  "version": "0.4.0",
  "released": "2027-01-31",
  "notes": "https://github.com/Qinbeans/backup/releases/tag/v0.4.0",
  "protocol": 3,
  "builds": {
    "linux-x86_64": {
      "url": "https://github.com/Qinbeans/backup/releases/download/v0.4.0/backup-linux-x86_64.tar.zst",
      "size": 48211034,
      "sha256": "..."
    }
  }
}
```

- `protocol` is the multiplayer version. Games with different ones cannot play together,
  so the launcher can say "update to join your friends".
- `schema` lets an old launcher recognise a manifest it cannot read, and say so.

## Safety

- The manifest is signed, and the launcher carries the public key. A checksum from the
  same place as the file only catches broken downloads, not a tampered release.
- It downloads only from this repository's releases, over HTTPS.
- Unpacking refuses paths that lead outside the target directory.
- The launcher updates itself with Tauri's updater, which has its own signatures.

## Releases

A GitHub Action on `main`: when the version in the root `Cargo.toml` changes, it tags the
commit, builds for Linux, writes and signs the manifest, and publishes everything as one
release. If the version did not change, it stops before building. The signing key is a
repository secret.

The repository has to be public, as the launcher downloads without an account.
