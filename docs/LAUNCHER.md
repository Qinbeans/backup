# The launcher

A small Tauri window that signs in, installs Backup, keeps it up to date and starts it. The game also runs without
it, but then alone: only the launcher can sign in.

It is in `launcher/`, a Cargo workspace of its own, so that building the game does not build it.

## One button

It says what comes next, and starts nothing by itself.

| It says | When |
| --- | --- |
| SIGN IN | nobody has signed in, or not for 60 days |
| INSTALL, UPDATE | there is a newer version. What is new stands beside it |
| CANCEL | it is downloading, with a bar, or waiting for the browser |
| PLAY | the newest version is here, or nobody could say whether it is |
| TRY AGAIN | something has failed, and why |

- A line beside it counts friends who are online and notifications. A click starts the game with Messages open
  (`--messages`).
- Whoever has a game but has not signed in or updated can still play it offline, with the small line below.
- The window is away while the game runs, and comes back after it.

## Signing in

OpenID Connect with any provider: an authorization code with PKCE, in the player's own browser. The answer comes back to
`http://127.0.0.1:47810/signed-in`, or port 47811 or 47812 if that one is in use.

```mermaid
sequenceDiagram
  participant P as Provider
  participant L as Launcher
  participant S as Server
  participant G as Game
  L->>P: sign in, in the browser
  P-->>L: ID token
  L->>S: ID token, nonce, key of an account from before
  S-->>L: a pass and a session
  Note over L: the pass goes to the system's passwords
  L->>G: start
  G->>L: a session, please
  L->>S: the pass
  S-->>L: a session for an hour
  L-->>G: the session
```

- **The pass** is good for 60 days after it was last used. It is kept in the Secret Service on Linux and the Credential
  Manager on Windows, and nobody but the server is ever told. Without such a place it is forgotten when the launcher closes.
- **A session** is good for an hour. The game asks for one when it starts, and again before it runs out, such as in a long
  raid: lines of JSON on its standard output, answered on its standard input (`src/online/launcher.rs`, `--from-launcher`).
  So it is never on a command line, in a variable or in a file.
- **Whoever has played before** without signing in has an account whose key is in `account.json`. The first time that they
  sign in, the launcher sends it along, and the account becomes theirs. It only reads that file.

## Installing

1. It fetches the manifest of the newest full release and its signature, from
   `https://github.com/Qinbeans/backup/releases/latest/download/manifest.json` and `manifest.json.minisig`. That needs no
   account, and does not count against GitHub's limits.
2. It downloads the archive into a folder of its own, and checks size and SHA-256.
3. It unpacks it there, moves it beside the version there is, and only then writes down that it is the one to play. So a
   download that is broken or cancelled changes nothing.
4. The version before stays, and older ones are removed.

All of it is in `~/.local/share/backup-launcher`, or `%LOCALAPPDATA%\backup-launcher`. Settings and the stash are
elsewhere, and no update touches them.

## The manifest

```json
{
  "schema": 1,
  "version": "0.6.0",
  "name": "A Name",
  "released": "2027-01-31",
  "notes": "https://github.com/Qinbeans/backup/releases/tag/v0.6.0",
  "changes": ["A line for each thing that is new."],
  "builds": {
    "linux-x86_64": {
      "url": "https://github.com/Qinbeans/backup/releases/download/v0.6.0/backup-0.6.0-linux-x86_64.tar.zst",
      "size": 48211034,
      "sha256": "..."
    }
  }
}
```

- `tools/release/manifest.py` writes it. `changes` is the list under "What is new" in the notes of the release.
- `schema` lets an old launcher recognise a manifest that it cannot read, and say so.
- Releases before 0.6.0 have none. As long as one of those is the newest, the launcher says that it cannot be installed from
  there yet, and plays what is here.

## Safety

- The manifest is signed with minisign, and the public key is built into the launcher. A hash from the same place as
  the file only catches broken downloads, not a changed release. Without a key it believes no manifest at all.
- It downloads only from this repository's releases, over HTTPS, and never goes back to an older version.
- Unpacking refuses links and whatever leads out of the folder.
- The page in the window shows text and nothing else, and may only call the launcher's own commands.

## Building it

```sh
BACKUP_SERVER=https://play.example.org BACKUP_ISSUER=https://id.example.org/ \
BACKUP_CLIENT_ID=launcher BACKUP_RELEASE_KEY=RWQ... tools/launcher.sh
```

These addresses are nowhere in this repository. `BACKUP_SERVER` has to be the one that the game is built with, and the
issuer is written exactly as the provider calls itself. Without a server or a provider, the launcher only installs and starts.

At the provider it is a public client (no secret) for the authorization code with PKCE, with the scopes `openid` and
`profile`, and these redirect addresses, exactly: `http://127.0.0.1:47810/signed-in`, and the same with 47811 and 47812.

To try all of it on this computer, `cargo run --example world` in `launcher/` is a provider and a page of releases. Say what it
prints when you build the launcher. `cargo test` there goes the whole way without a window.

## Not yet

- It does not update itself, and is not built by the release workflow.
- Nobody has tried it on Windows.
