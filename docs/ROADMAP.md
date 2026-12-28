# Backup: roadmap

A first-person shooter that looks like a PS1 game made of voxels and plays like a
small Tarkov: simple, but just as tense. Industrial horror, one arena, waves, alone, with
friends or against rivals.

| Document | What it holds |
| --- | --- |
| [GAME.md](GAME.md) | How it looks, feels and plays; menus |
| [ENGINE.md](ENGINE.md) | What beam does today, and what has to be added to it |
| [CONTENT.md](CONTENT.md) | Weapons, creatures and items as data, and how to add more |
| [EDITOR.md](EDITOR.md) | VoxEd, the voxel editor, and its MCP server |
| [LOGGING.md](LOGGING.md) | Logging that never holds up the game |
| [LAUNCHER.md](LAUNCHER.md) | The launcher, and what a release contains |
| [RELEASES.md](RELEASES.md) | How a release is built, tried and published |

## Phases

| Phase | What | Finished when |
| --- | --- | --- |
| 1a | Agree the game plan | Done |
| 1b | Agree the editor plan | Done |
| 2a | Engine additions (beam v1.6.0) | A test room in the game can be walked with the mouse, textured, at 240 lines |
| 2b | Voxel editor, by its own agent | An agent makes a rigged creature over MCP, looks at it, and the game loads it |
| 3 | Main menu, settings, stash screen | Play, Workshop, Terminal, Settings, Exit, in that order. Play leads to the two modes, and each opens its lounge. Every screen can be reached and left, unfinished ones show "WIP" and Back; settings survive a restart |
| 4 | Mechanics | A raid can be lost or extracted from, and the stash and insurance remember it |
| 5 | Workshop | The workbench makes the stash larger. The rest is to be planned |
| 6a | Going online, basic Orgs, and The Tunnels together | Two machines finish a raid together |
| 6b | The Arena, and Orgs against each other | Two Orgs and a lone player finish a raid |
| 7 | Launcher and public releases | An installed game updates itself to a new release, and survives a broken download |
| v1 | | Phases 1 to 7 are done |

## The next release

**0.5.0, "Fury Over The Hills"**, is the first one that others can install: a demo that is played alone. Its number is
the newest minor version when it comes out. It brings the Moor, a long map where snipers and
hunters are after the player, and the rifles for it. The launcher is not needed for it.

2a and 2b don't depend on each other and can run at the same time. Phase 3 needs 2a.
Phase 4 can start on plain boxes, and takes real models as 2b produces them. Until phase 6
goes online, the stash is a local file, for development only. Phases 6 and
7 don't need the workshop, so the order of 5, 6 and 7 can change.

Multiplayer shapes the code from phase 3 on: see "How it is built" in GAME.md.

```mermaid
flowchart LR
  P1["1 Plans<br/>done"] --> P2a["2a Engine additions<br/>and test room"]
  P1 --> P2b["2b VoxEd"]
  P2a --> P3["3 Main menu<br/>and stash screen"]
  P3 --> P4["4 Mechanics"]
  P2b -. "real models" .-> P4
  P4 --> P5["5 Workshop"]
  P4 --> P6a["6a Online, basic Orgs,<br/>Tunnels together"]
  P6a --> P6b["6b Arena,<br/>Org against Org"]
  P4 --> P7["7 Launcher and<br/>public releases"]
  P5 --> V1(["v1"])
  P6b --> V1
  P7 --> V1
```

### Phase 4, in order

Each step is playable. Guns come before enemies because the game stands on how they feel.

0. Loading content packs, before anything is made that belongs in one
1. Walking, crouching, sprinting, leaning, colliding with a voxel level
2. One pistol: aiming, recoil, magazines, reloading, checking the magazine, all animated
   Then the rules get ready for several players, before enemies are written for one
3. One enemy that hears, sees, chases and dies, animated
4. Waves, and the extraction decision between them
5. Injuries, bleeding, healing
   Then the stash is kept behind one door in the code
6. Loot, a backpack, weight, the stash, insurance
7. The other weapons, enemies and the rest of the arena

## The board

Tickets are issues of this repository, on the GitHub project
[Backup](https://github.com/users/Qinbeans/projects/5). These documents say what to build and
why; the board says what is being done. beam and VoxEd have their tickets here too, not in
their own repositories.

| Field | Values |
| --- | --- |
| Status | Todo, In Progress, Blocked, Review, Done |
| Area | Game, Art and sound, Engine (beam), VoxEd, Launcher |
| Priority | P0: needed to play alone, from menu to raid and back. P1: needed for v1. P2: can wait until after v1. P3: small, or rarely seen |
| Kind | See below |
| Agent | Who works on it, such as "Game agent". Agents have no accounts of their own |

| Kind | Meaning |
| --- | --- |
| Epic | A large piece of work. The others are its sub-issues, and it is done when they are |
| Story | Something a player, or a user of VoxEd, can do or see |
| Task | Work that has to be done but nobody sees directly |
| Spike | A question to answer. It ends in a decision, not in finished code |
| Bug | Something finished that does not work as it should |

The milestones are **Playable alone**, for P0, and **v1**, for P1. What is about Windows has the
label `windows`, which fills the view of that name.

An agent working on a ticket:

- **Takes one that nobody has:** Todo, with an empty Agent. Sets both fields before starting.
- **Keeps the status true:** Blocked with the reason in a comment, Review when Qinbeans has to
  look or try something, Done only when "Done when" is met. Closing an issue sets it to Done.
- **Asks for a review on the ticket itself:** Status Review, assigned to `Qinbeans`, with a part
  "To review" on top that says how to run it, what to try and what to decide. Pictures and
  sounds go in `art/review/<thing>/`, which git ignores, named with the date.
- **Gives every new ticket** an area, a priority, a kind and an epic.
- **Works on a branch of its own**, and names the ticket in the pull request or commit.

## Ways of working

- The voxel editor is built by a separate agent. Whoever is building the game is its
  main customer: use it for real models, and send back what gets in the way.
- Commit and push only when asked. Creating the editor's GitHub repository (account
  `Qinbeans`) is already approved for phase 2b.
- Source is organised in nested, purposeful directories: by feature area, with
  `config/` and `utils/`, never a flat pile of files.
