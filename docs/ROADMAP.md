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

## Phases

| Phase | What | Finished when |
| --- | --- | --- |
| 1a | Agree the game plan | Done |
| 1b | Agree the editor plan | Done |
| 2a | Engine additions (beam v1.6.0) | A test room in the game can be walked with the mouse, textured, at 240 lines |
| 2b | Voxel editor, by its own agent | An agent makes a rigged creature over MCP, looks at it, and the game loads it |
| 3 | Main menu, settings, stash screen | Play, Workshop, Terminal, Settings, Exit, in that order. Play leads to the two modes, and each opens its lounge. Every screen can be reached and left, unfinished ones show "WIP" and Back; settings survive a restart |
| 4 | Mechanics | A raid can be lost or extracted from, and the stash and insurance remember it |
| 5 | Workshop | To be planned |
| 6a | Going online, basic Orgs, and The Tunnels together | Two machines finish a raid together |
| 6b | The Arena, and Orgs against each other | Two Orgs and a lone player finish a raid |
| 7 | Launcher and public releases | An installed game updates itself to a new release, and survives a broken download |
| v1 | | Phases 1 to 7 are done |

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
6. Loot, a backpack, weight, the stash, insurance, the red dot
7. The other weapons, enemies and the rest of the arena

## Boards

Tasks live in dotpm (Obsidian), in the project **Backup** with a subproject for each part.
These documents say what to build and why; the boards say what is being done.

| Board | Owner, as named in "assignees" | dotpm project id |
| --- | --- | --- |
| Backup (milestones, reviews) | Ryan Fong | `qccco1fomy5g1h3z` |
| Engine (beam) | Engine agent | `w15g7z3dmy5g1ob5` |
| VoxEd | VoxEd agent | `ryljz60fmy5g1obd` |
| Game | Game agent | `d72u9925my5g1obk` |
| Art and sound | Art agent | `249gtlp1my5g1obr` |
| Server | Server agent | `tcf4zedkmy5g1obz` |
| Launcher and releases | Launcher agent | `1crvpad3my5g1oc4` |

Every ticket has a priority and a kind, both as tags. dotpm's own priority is set to match.

| Tag | dotpm priority | Meaning |
| --- | --- | --- |
| `p0` | critical | Needed before the game can be played alone, from menu to raid and back |
| `p1` | high | Needed for v1 |
| `p2` | medium | Can wait until after v1 |

| Tag | Meaning |
| --- | --- |
| `epic` | A large piece of work. It owns stories, tasks, spikes and bugs, and is done when they are |
| `story` | Something a player, or a user of VoxEd, can do or see |
| `task` | Work that has to be done but nobody sees directly |
| `spike` | A question to answer. It ends in a decision, not in finished code |
| `bug` | Something finished that does not work as it should |

Every story, task, spike and bug sits under an epic on the same board, directly or as a step
of another ticket. Milestones only carry a priority: they mark a point in the plan, and own nothing. A ticket
also waits for whatever its epic waits for, except a spike, which can be answered early.
Reviews are the exception: they stay at the top level of the Backup board, so that they are easy to see.

An agent working on a part, through dotpm's MCP server:

- **Reads its board first**, and takes the first task that waits for nothing unfinished.
- **Keeps the status true:** `in-progress` when starting, `blocked` with the reason,
  `review` when Ryan has to look or try something, `done` only when "Done when" is met.
- **Adds subtasks** for steps, and a short note of what was done and measured at the end.
- **Tags every new ticket** with one priority and one kind, and puts it under an
  epic. Setting tags replaces the whole
  list, so send the existing ones too.
- **Asks for a review on the Backup board**, where Ryan looks: a ticket "Review: ..." at the
  top level, never under another ticket, and first in the list. Status `review`, assigned to `Ryan Fong`,
  tagged `review`. It says what waits for it, how to run it, shows each picture, links each
  picture, sound or model, and has a short checklist of what to decide. The two tickets link
  to each other. Files go in `art/review/<thing>/`, which git ignores, named with the date, and are linked as
  `file:///` with the whole path. A clip is shown as a strip of frames or a GIF.
- **Assigns Ryan as `Ryan Fong`**, the name dotpm knows.
- **Otherwise changes only its own board.** For something another part must do, it adds a task there
  and says who asked. Tasks assigned to Ryan are Ryan's to close.

## Ways of working

- The voxel editor is built by a separate agent. Whoever is building the game is its
  main customer: use it for real models, and send back what gets in the way.
- Commit and push only when asked. Creating the editor's GitHub repository (account
  `Qinbeans`) is already approved for phase 2b.
- Source is organised in nested, purposeful directories: by feature area, with
  `config/` and `utils/`, never a flat pile of files.
