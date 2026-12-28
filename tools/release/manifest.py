#!/usr/bin/env python3
"""Writes down what the launcher has to know of a release: see docs/LAUNCHER.md.

    python3 tools/release/manifest.py FOLDER

FOLDER has the packages, and `title` with the number and name of the release. What is new comes from its notes
in docs/releases. This makes FOLDER/manifest.json, which still has to be signed."""

import hashlib
import json
import re
import subprocess
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RELEASES = "https://github.com/Qinbeans/backup/releases"
# What the launcher calls each kind of computer, and how the name of its archive ends.
BUILDS = {"linux-x86_64": "tar.zst", "windows-x86_64": "zip"}


def plain(text):
    """Without what only a page needs."""
    text = re.sub(r"\[([^]]*)\]\([^)]*\)", r"\1", text)
    return re.sub(r"\*\*|`", "", " ".join(text.split()))


def changes(notes):
    """The list under "What is new", a line each."""
    part = re.search(r"^## What is new\n(.*?)(?=^## |\Z)", notes, re.S | re.M)
    points = re.findall(r"^- (.*?)(?=^- |^\S|^\s*$|\Z)", part[1] if part else "", re.S | re.M)
    return [plain(point) for point in points]


def build(archive, version):
    return {
        "url": f"{RELEASES}/download/v{version}/{archive.name}",
        "size": archive.stat().st_size,
        "sha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
    }


def launcher(folder):
    """The version of the launcher, if the release has it for everybody. Those who have an older one are
    sent to its page, and should find it there."""
    version = subprocess.check_output([ROOT / "tools/release/launcher/version.sh"], text=True).strip()
    names = (f"backup-launcher-{version}-{kind}.{end}" for kind, end in BUILDS.items())
    return version if all((folder / name).is_file() for name in names) else None


def main():
    folder = Path(sys.argv[1])
    version, _, name = (folder / "title").read_text(encoding="utf-8").strip().partition(" ")
    notes = (ROOT / f"docs/releases/{version}.md").read_text(encoding="utf-8")
    archives = {kind: folder / f"backup-{version}-{kind}.{end}" for kind, end in BUILDS.items()}
    manifest = {
        "schema": 1,
        "version": version,
        "name": name.strip() or None,
        "released": date.today().isoformat(),
        "notes": f"{RELEASES}/tag/v{version}",
        "changes": changes(notes),
        "launcher": launcher(folder),
        # One whose build has failed is left out, and the launcher says that there is none.
        "builds": {kind: build(path, version) for kind, path in archives.items() if path.is_file()},
    }
    if not manifest["builds"]:
        sys.exit(f"there are no archives of {version} in {folder}")
    text = json.dumps(manifest, indent=2, ensure_ascii=False) + "\n"
    (folder / "manifest.json").write_text(text, encoding="utf-8")


main()
