# The voxel editor

A small desktop app for making voxel models, built so that a person and an agent can
work on the same model at once. Agents connect over MCP. The game's own agent is the
main customer. It is called **VoxEd**, short for Voxel Editor;
`voxed` in code.

## What it is for

Making everything the game shows: props, guns, creatures with joints, and pieces of
level. The agent describes shapes, looks at a picture, and corrects itself.

## How it works

- **A model is a list of shapes, not a bag of voxels.** Each has an id, a kind, a size, a
  place and a colour, and they are combined in order. So "make the barrel 2 longer" is
  one edit. Agents can paint single voxels on top.
- **Agents first:** decided. Agents do the modelling. The window is for watching, looking round
  and simple changes to shapes, so painting by hand is left out for now.
- **Shapes:** box, sphere, cylinder, cone, wedge, line, and painted voxels. Each one
  **adds**, **cuts** or **recolours**. Mirroring is a switch on the shape.
- **Parts and joints.** A project holds named parts with a joint, a parent and optional
  clips, which is what the game's `rig.json` needs.
- **Clips** are poses per joint at given times, turned and moved, held or eased between, with
  named markers (`magazine_out`) for sounds and effects. A gun is a project like any
  creature: its slide, trigger and magazine are parts.
- **One set of operations.** The window and the MCP server call the same functions, so
  every change can be undone and shows up live, whoever made it.
- **Pictures without a window.** The core draws models itself in software, so an agent
  gets the same picture whether or not the app is open.

## The MCP tools

| Group | Tools |
| --- | --- |
| Project | `create_project`, `open_project`, `save_project`, `describe_project` |
| Shapes | `add_shape`, `edit_shape`, `remove_shape`, `reorder_shape`, `list_shapes` |
| Voxels | `paint_voxels`, `erase_voxels` |
| Colours | `set_palette`, `edit_color` |
| Parts | `add_part`, `edit_part`, `remove_part`, `set_joint` |
| Clips | `set_clip`, `remove_clip` |
| Seeing | `capture`: returns an image. Angle, zoom, one part, a clip at a time or as a strip of frames, or a sheet of front, side, top and three-quarter |
| Checking | `check`: loose voxels, parts not touching their joint, size, triangle count |
| Going back | `undo`, `redo` |
| Out | `export`: `.vox`, plus `rig.json` for parts, or `.obj` |

Many edits can be sent in one call, applied together or not at all. Errors say what was
wrong and what is allowed.

Two ways to connect:

- **Attached:** the open app serves MCP on `127.0.0.1`, so you watch the agent work.
- **Headless:** `voxed mcp` over stdio, with no window.

It listens only on this machine, wants a token that the app shows, and only reads and
writes inside the folder the project was opened from.

## The window

Three columns: parts and shapes, the 3D view, and the selected shape's settings. Click to
select, drag handles to move and resize, a palette along the bottom. A "PS1" switch
previews the model with the game's wobble and low resolution. The aim is simple: no
sculpting, no texture painting, no scene editing.

## How it is built

The same stack and habits as `/home/ryan/Documents/projects/anivox`, which already has a
Tauri app, a Tauri-free core and an MCP server working together:

```
crates/voxed-core/   shapes, operations, undo, meshing, drawing, files; no Tauri
crates/voxed-cli/    the headless MCP server and export commands (clap, rmcp)
src-tauri/              the app: windows, files, the attached MCP server
src/                    SvelteKit (Svelte 5), Tailwind, shadcn-svelte, three.js view
```

```mermaid
flowchart LR
  person["Person"] --> window["VoxEd window"]
  agentA["Agent"] -- "MCP over local HTTP" --> window
  agentB["Agent"] -- "MCP over stdio" --> cli["voxed mcp<br/>no window"]
  window --> core["voxed-core<br/>operations, undo, meshing, drawing"]
  cli --> core
  core --> project["Project, JSON"]
  core --> vox[".vox, rig.json, points"]
  vox --> game["Backup"]
```

- `.vox` and `rig.json` must load in the game unchanged. Test against the readers in
  `dungeon_and_friends/rust/src/voxel/model.rs` and `characters/manifest.rs`.
- Projects are readable JSON, so changes show up in git.
- Known answers for the software drawing: a few committed pictures, compared in tests.

## Releases

GitHub Actions, on the `Qinbeans` account:

- **Every pull request:** formatting, lints and tests, for Rust and the frontend.
- **When the version in the root `Cargo.toml` changes on `main`:** tag it, build for Linux
  only, and publish a release with the installers and the CLI. An unchanged
  version does nothing.

## Order of work

1. Core: shapes, operations, undo, files, software drawing
2. Headless MCP server. **The game's agent starts using it here**
3. The window, attached to the same core
4. Attached MCP: watch an agent's edits live in the open window
5. Parts, joints and clips, then checks and the PS1 preview
6. Release workflow (the test workflow comes with step 1)

After steps 2, 4 and 5 the customer makes something real with it and reports back: a
crate, then a pistol, then the Crawler.

## Decided

- The name is VoxEd. Its checkout is `/home/ryan/Documents/projects/voxed`.
- Linux is the only supported build. CI runs nothing for other systems, to save minutes.
