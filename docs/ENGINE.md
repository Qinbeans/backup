# The engine: beam

beam is a small game engine by the same author: C++17 over raylib 6.0, with Python and
Rust bindings. Checkout: `../beam`, GitHub `Qinbeans/beam`,
current release v1.6.0. The Rust crate, from a release:

```toml
beam-engine = { git = "https://github.com/Qinbeans/beam", tag = "v1.6.0" }  # imported as `beam`
```

Building it needs CMake, a C++17 compiler and the X11 or Wayland development packages.

## How it works

- `App::with_options(title, w, h, fps, fullscreen, resizable)`, then `init()`, then
  `run()`. Each frame updates the tree, then draws it.
- `SceneManager` holds named `Scene`s. Implement `SceneBehavior` for one and pass it to
  `Scene::with_behavior`; an overridden `update` **must** call `scene.update_children`.
- A `Scene` draws children in the order added. 3D nodes are children of a `Camera3D`,
  which is a child of the scene. HUD widgets are added to the scene after the camera.
- `Manager` is input, window size, and assets by name. Every callback is given one.
- Nodes are cheap handles; cloning one does not copy the node. Subclasses deref to their
  parent class.
- Shaders: `load_shader_from_memory`, `Shader::get_location` and the `set_*` calls, and
  `Mesh3D::set_shader`. Uniforms belong to the program, not to the node.
- `upload_mesh(&MeshData { .. })` takes vertices, indices, normals, texcoords, colours.
- Characters are rigid parts: a `Mesh3D` each, pivoted at its joint. Every part is
  also added to the camera, because parenting moves a node but does not draw it.

## Traps

- **Nodes added after `App::init` need `node.init(&manager)` by hand.**
- **Adding to a container while it is being updated** takes effect after that pass.
- **`set_asset` fails if the name is taken.** `remove_asset` is `unsafe`: nothing may
  still be using the asset.
- **Borrowed voxel code mirrors models.** Dungeon and Friends' mesher and rigs turn a
  model's (x, y, z) into (x, z, y), which swaps left and right. It goes unnoticed on a
  symmetrical body, but puts a pistol's ejection port on the wrong side. Negate one axis
  (and turn the triangles round) in Backup, and test it with a lopsided model.
- **A mesh indexed with 16 bits holds 65,536 vertices.** Split levels into chunks.
- **`Mesh3D::new` ignores a mesh whose cache key is taken**, and draws the first one of that
  name again. Two materials sharing a texture must not share a key.
- **raylib's default shader has no lighting.** Bake it into vertex colours or bring one.
- **`load_image_from_screen` only reads what is drawn so far**, so a capture from a
  camera's draw callback misses the HUD.

## Code to borrow

`../dungeon_and_friends/rust/src` is a finished Rust game on
beam, and the best example of using it.

| Need | Where |
| --- | --- |
| Voxel models, `.vox` reading and writing | `voxel/model.rs` |
| Meshing with baked occlusion | `voxel/mesher.rs` |
| Chunked world, ray casting | `voxel/world.rs`, `voxel/edit.rs` |
| Jointed characters and clips, `rig.json` | `characters/rig.rs`, `characters/manifest.rs` |
| Shader with fog and light, used from Rust | `lighting/` |
| Window, frame limit, error reporting | `scenes/window.rs` |
| Screenshot from inside a frame | `scenes/world/shot.rs` |

## Added for this game (phase 2a)

Released in beam v1.6.0, in C++, Python and Rust.

| Need | Rust |
| --- | --- |
| Look around | `manager.set_mouse_captured(true)`, `get_mouse_delta()`, `get_mouse_wheel()`, `is_window_focused()` |
| The 240-line picture | `manager.set_virtual_size(0, 240)`: width follows the window. `(320, 240)` gives 4:3 with bars |
| A finer world behind it | `manager.set_fine_height(480)`, and `set_fine(true)` for the cameras that draw it. The screen shader gets it as `fine` |
| 15-bit colour, dithering | `manager.set_screen_shader(&shader)`, run while scaling up |
| Fullscreen window | `manager.set_borderless(true)` right after opening; also `set_fullscreen` |
| Textured meshes | `mesh.set_texture(&manager, "asset name")`, using the mesh's texcoords |
| The gun in your hands | A second `Camera3D`, added after the world's, with `set_clear_depth(true)` |
| Overlapping shots | `source.set_voices(&manager, 4)` |
| Pictures with the HUD | `manager.save_screenshot("shot.png")`: the next finished frame |

```mermaid
flowchart LR
  world["World camera"] --> fine["Fine picture<br/>480 lines"]
  hands["Hands camera<br/>clears depth first"] --> fine
  hud["HUD nodes, menus"] --> small["Small picture<br/>240 lines"]
  fine -- "behind the small one" --> win
  small -- "screen shader:<br/>15-bit colour, dithering" --> win["Window"]
  small -. "load_image_from_screen" .-> a["Picture without the shader"]
  win -. "save_screenshot" .-> b["Picture as the player sees it"]
```

Good to know:

- With a virtual size, node positions, the mouse and `get_screen_width` are all in small
  pixels. `get_mouse_delta` is in window pixels, so aiming does not change with it.
- In the screen shader, `textureSize(texture0, 0)` is the small picture's size, and that of
  `fine` the world's. Dither by *their* pixels, not the window's.
- Whatever is drawn before the first fine camera of a frame is lost behind the world. Menus
  have none, and are drawn as if there were no fine picture.
- **240 lines scale evenly at 1440p (6x) but not at 1080p (4.5x)**, where some pixels come
  out larger. 270 lines is exactly 4x there. Consider picking the nearest even fit.
- Textures are unsmoothed unless told otherwise.
- `load_image_from_screen` reads the small picture, before the screen shader.
- Captured mouse movement has not been tried by hand yet, only set and released in tests.

## A known problem with the look

Merging voxel faces into big rectangles leaves corners that meet the middle of a
neighbour's edge. Snapping vertices to the pixel grid, which is what makes PS1 geometry
wobble, then opens cracks along those edges. Texture swim is also far too strong on big
rectangles. So levels should be meshed in **small fixed-size tiles that share corners**,
costing more triangles, which this game has to spare.

Proven in the test room, which has one tile for each face of a block: no crack in 400 views
at four strengths of wobble, while a merged wall does open them. `tests/window.rs` checks it.
