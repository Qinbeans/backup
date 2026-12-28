#!/usr/bin/env python3
"""Writes down the licences of everything that is built into the program.

Reads them from the sources that the build has fetched, so it is run after it, in the same place.
It puts LICENCES.txt and LICENCES-rust.html into a folder:

    python3 tools/release/licences.py [--launcher] TARGET_FOLDER OUT_FOLDER [TRIPLE]

With --launcher they are those of the launcher, which has no engine in it.
Fails if something has no licence, so that nothing gets in unnoticed.
"""

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

RULE = "=" * 80
# Files in the folder of a crate or library that may have to go along.
NAMES = re.compile(r"^(licen[cs]e|copying|copyright|notice|unlicense)", re.I)
# What a licence in a comment has in it.
GRANTS = re.compile(
    r"permission is hereby granted|public domain|redistribution and use|unencumbered"
    r"|spdx-license-identifier: mit|provided .as-is|without any express or implied warranty|do what the fuck",
    re.I,
)

# What raylib has as single files, and the settings of its build use.
IN_RAYLIB = """cgltf.h dr_mp3.h dr_wav.h glad.h jar_mod.h jar_xm.h m3d.h miniaudio.h par_shapes.h qoa.h qoaplay.c
qoi.h rltexgpu.h rprand.h sdefl.h sinfl.h stb_image.h stb_image_resize2.h stb_image_write.h stb_perlin.h
stb_rect_pack.h stb_truetype.h stb_vorbis.c tinyobj_loader_c.h vox_loader.h""".split()

HEAD = """\
The licences of what Backup is built from. Those of the game itself are in LICENSE and
LICENSE-ART. Those of the standard library of Rust are in LICENCES-rust.html.
"""
ON_LINUX = """
The C library, the C++ library and what draws and plays sound are those of your system. They are
not in this package.
"""
ON_WINDOWS = """
msvcp140.dll, vcruntime140.dll and vcruntime140_1.dll are the Visual C++ runtime. It is by Microsoft,
who let it be passed on with programs that need it.
"""

LAUNCHER = """\
The licences of what the launcher of Backup is built from. Its own are in LICENSE and LICENSE-ART.
Those of the standard library of Rust are in LICENCES-rust.html. The source of each of these, as it
was used, is at https://crates.io/crates/NAME/VERSION.
"""
LAUNCHER_ON_LINUX = """
WebKitGTK and what else shows the window are those of your system. They are not in this package.
"""

# Its older releases have no file that says so.
BEAM = "beam, the engine, by the author of the game: MIT, https://github.com/Qinbeans/beam"


def read(path):
    return path.read_text(encoding="utf-8", errors="replace")


def comments(text):
    """The comments of a C file, each run of // as one."""
    for found in re.finditer(r"/\*.*?\*/|(?:^[ \t]*//[^\n]*\n)+", text, re.S | re.M):
        lines = found.group().strip("/*\n ").splitlines()
        yield [re.sub(r"^\s*(//|\*(?!/)|\*\*)? ?", "", line).rstrip() for line in lines]


def in_comments(path):
    """The parts of comments that say what may be done with a file."""
    parts = []
    for lines in comments(read(path)):
        hits = [i for i, line in enumerate(lines) if GRANTS.search(line)]
        # A sentence may go over two lines.
        if not hits and GRANTS.search(" ".join(lines)):
            hits = [0]
        if hits:
            # Long ones are manuals, with the licence near the end or the beginning.
            start = 0 if len(lines) <= 60 else max(0, hits[0] - 8)
            parts.append("\n".join(lines[start : max(hits) + 30]).strip())
    return "\n\n".join(dict.fromkeys(parts))


def in_files(folder):
    files = [p for p in sorted(folder.iterdir()) if NAMES.match(p.name)]
    folders = [p for p in files if p.is_dir()]
    files = [p for p in files if p.is_file()] + [q for p in folders for q in sorted(p.iterdir())]
    return [read(path).strip() for path in files]


def native(target):
    """What the engine fetches and builds: name and texts."""
    # Newer versions of Cargo have a folder for each package, with one for each build in it.
    folders = "beam-engine-*", "beam-engine/*"
    found = [p for f in folders for p in target.glob(f"release/build/{f}/out/build/_deps")]
    if not found:
        sys.exit("the engine is not built in " + str(target))
    deps = max(found, key=lambda path: path.stat().st_mtime)
    raylib = deps / "raylib-src"
    yield "raylib, with the letters on the screen", in_files(raylib)
    yield "GLFW", in_files(raylib / "src/external/glfw")
    yield "raygui", in_files(deps / "raygui-src")
    yield "Asio", in_files(deps / "asio-src/asio")
    yield "WebSocket++", in_files(deps / "websocketpp-src")
    for name in IN_RAYLIB:
        path = raylib / "src/external" / name
        yield f"{name}, in raylib", [in_comments(path)]


def run(*command, at=None):
    return subprocess.run(command, check=True, capture_output=True, encoding="utf-8", cwd=at).stdout


def around(triple):
    """What is in the launcher besides crates: name and texts."""
    here = Path(__file__).parent / "launcher"
    # As art/launcher/font.py has made them.
    yield "The letters of raylib, changed into a font", [read(here / "raylib-LICENSE.txt")]
    if "windows" in triple:
        yield "The loader of WebView2, by Microsoft", [read(here / "WebView2-LICENSE.txt")]


def crates(packages, triple, name, at):
    """Those that end up in the program: name, licence and texts."""
    tree = run(
        *("cargo", "tree", "--locked", "--package", name, "--target", triple),
        *("--edges", "normal,no-proc-macro", "--prefix", "none", "--no-dedupe"),
        *("--format", "{p}"),
        at=at,
    )
    linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    for package in sorted(packages, key=lambda p: (p["name"], p["version"])):
        is_linked = (package["name"], "v" + package["version"]) in linked
        # The game's own crates, and the engine.
        if is_linked and "crates.io" in (package["source"] or ""):
            folder = Path(package["manifest_path"]).parent
            name = f"{package['name']} {package['version']}"
            yield name, package["license"] or "see below", in_files(folder)


def main():
    given = sys.argv[1:]
    is_launcher = given[0] == "--launcher"
    target, out, *triple = given[is_launcher:]
    target, out = Path(target), Path(out)
    triple = triple[0] if triple else "x86_64-unknown-linux-gnu"
    program, at = ("backup-launcher", "launcher") if is_launcher else ("backup", ".")
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", at=at))
    packages = metadata["packages"]
    # The names of everything that has this very text.
    texts = {}
    lines = [] if is_launcher else [f"  {BEAM}"]
    without = []

    def add(name, found):
        found = [text for text in found if text]
        for text in found:
            texts.setdefault(text, []).append(name)
        return bool(found)

    if not is_launcher:
        engine = next(p for p in packages if p["name"] == "beam-engine")
        add("beam", in_files(Path(engine["manifest_path"]).parents[1]))
    for name, found in around(triple) if is_launcher else native(target):
        lines.append(f"  {name}")
        if not add(name, found):
            without.append(name)
    bare = []
    for name, licence, found in crates(packages, triple, program, at):
        lines.append(f"  {name}: {licence}")
        if not add(name, found):
            bare.append(f"  {name}: {licence}")
    if without:
        sys.exit("no licence was found for " + ", ".join(without))

    is_windows = "windows" in triple
    if is_launcher:
        head = LAUNCHER + ("" if is_windows else LAUNCHER_ON_LINUX)
    else:
        head = HEAD + (ON_WINDOWS if is_windows else ON_LINUX)
    parts = [head, "\n".join(lines)]
    if bare:
        parts.append("\nThese come without a text of their own. It is that of the licence they name:\n")
        parts.extend(bare)
    for text, names in texts.items():
        parts.append(f"\n{RULE}\n" + ", ".join(names) + f"\n{RULE}\n\n{text}")
    (out / "LICENCES.txt").write_bytes(("\n".join(parts) + "\n").encode())
    rust = Path(run("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
    shutil.copyfile(rust / "COPYRIGHT-library.html", out / "LICENCES-rust.html")


if __name__ == "__main__":
    main()
