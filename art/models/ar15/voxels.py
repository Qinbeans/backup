"""Shapes in voxels, and files of them.

Everything is in the coordinates of the rifles themselves, which are the same for all four: x to the right
with 0 in its middle, y towards the muzzle with 0 at the rear of the receiver, z up with 0 just under the
magazine. One voxel is 2.5 mm.
"""
import json
import struct
from pathlib import Path

import numpy as np

LOW = np.array([-24, -116, -8])
SIZE = np.array([48, 460, 128])
X, Y, Z = np.ogrid[tuple(slice(l + 0.5, l + s + 0.5) for l, s in zip(LOW, SIZE))]
PALETTE = {}

# The heights that make everything fit everything: the middle of the barrel, the top of the rail, and
# where one looks along.
BORE, RAIL, LINE = 80, 92, 106


def ink(text):
    return PALETTE.setdefault(text, len(PALETTE) + 1)


STEEL, STEEL_EDGE, STEEL_DARK = ink("#25272a"), ink("#44474c"), ink("#191a1c")
GROOVE, BRIGHT, GREY = ink("#0d0e0f"), ink("#74787e"), ink("#55585d")
BRASS, COPPER = ink("#b08a3c"), ink("#a8623a")
GREEN, GREEN_EDGE, GREEN_DARK = ink("#3d4636"), ink("#5c6752"), ink("#2c3327")
SAND, SAND_EDGE, SAND_DARK = ink("#85704f"), ink("#a48e69"), ink("#66553b")


def box(w, y, z):
    return (abs(X) < w) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def block(x, y, z):
    return (X > x[0]) & (X < x[1]) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def beside(way, near, far):
    """From near to far, to the right (1) or to the left (-1)."""
    return (near, far) if way > 0 else (-far, -near)


def tube(r, y, z=BORE, x=0.0):
    return ((X - x) ** 2 + (Z - z) ** 2 < r * r) & (Y > y[0]) & (Y < y[1])


def cross(r, x, y, z):
    """A tube from side to side."""
    return ((Y - y) ** 2 + (Z - z) ** 2 < r * r) & (X > x[0]) & (X < x[1])


def outline(*corners):
    """What is inside these (y, z) corners, seen from the side."""
    inside = np.zeros((SIZE[1], SIZE[2]), bool)
    y, z = np.meshgrid(Y.ravel(), Z.ravel(), indexing="ij")
    for (y0, z0), (y1, z1) in zip(corners, corners[1:] + corners[:1]):
        if z0 != z1:
            crosses = (z0 > z) != (z1 > z)
            inside ^= crosses & (y < y0 + (z - z0) * (y1 - y0) / (z1 - z0))
    return inside[None]


def side(w, *corners):
    return (abs(X) < w) & outline(*corners)


def every(n, much, start=0):
    return ((Y - 0.5 - start) % n) < much


def around(count, share, turn=0.0):
    """Stripes along a tube, over this share of the way around."""
    angle = np.arctan2(Z - BORE, X + 0.0) / (2 * np.pi) + turn
    return (angle * count) % 1.0 < share


class Solid:
    def __init__(self):
        self.v = np.zeros(SIZE, np.uint8)

    def put(self, where, color):
        """color 0 takes away."""
        self.v[np.broadcast_to(where, self.v.shape)] = color
        return self

    def paint(self, where, color):
        self.v[np.broadcast_to(where, self.v.shape) & (self.v > 0)] = color
        return self

    def rail(self, y, color):
        """One to clamp things to, with a slot every 10 mm."""
        slots = box(4, y, (RAIL - 2, RAIL)) & every(4, 2, y[0] + 1)
        self.put(box(3, y, (RAIL - 4, RAIL - 2)), color).put(box(4, y, (RAIL - 2, RAIL)), color)
        return self.put(slots & (Z > RAIL - 1), 0).paint(slots, GROOVE)

    def wear(self, of, color, share, seed):
        """Bare metal along the edges of what has these colours, in short streaks. Rails are left out: they
        are all edges."""
        full = np.pad(self.v > 0, 1)
        gaps = sum((~np.roll(full, by, axis)).astype(int) for axis in range(3) for by in (1, -1))
        edge = (gaps[1:-1, 1:-1, 1:-1] >= 2) & np.isin(self.v, of) & (Z < RAIL - 2)
        streaks = np.random.default_rng(seed).random((SIZE[0], SIZE[1] // 4 + 1, SIZE[2])).repeat(4, 1)
        self.v[edge & (streaks[:, :SIZE[1]] < share)] = color
        return self

    def cells(self):
        at = np.argwhere(self.v > 0)
        low, high = at.min(0), at.max(0) + 1
        return self.v[tuple(slice(a, b) for a, b in zip(low, high))], low + LOW


def cut_off(solid, where):
    """Takes what is there out of it, as a piece of its own."""
    own, where = Solid(), np.broadcast_to(where, solid.v.shape)
    own.v[where], solid.v[where] = solid.v[where], 0
    return own


def chunk(name, data):
    return name + struct.pack("<II", len(data), 0) + data


def write_vox(path, models):
    body = b""
    for cells in models:
        assert max(cells.shape) <= 256, f"{path}: {cells.shape}"
        at = np.argwhere(cells > 0)
        voxels = np.c_[at, cells[tuple(at.T)]].astype(np.uint8)
        body += chunk(b"SIZE", struct.pack("<III", *map(int, cells.shape)))
        body += chunk(b"XYZI", struct.pack("<I", len(voxels)) + voxels.tobytes())
    colors = bytearray(1024)
    for text, i in PALETTE.items():
        colors[4 * (i - 1):4 * i] = bytes.fromhex(text[1:]) + b"\xff"
    body += chunk(b"RGBA", bytes(colors))
    path.write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)


def numbers(at):
    return [float(n) for n in at]


def write_rig(folder, name, title, pieces, on, clips=None):
    """`pieces` by name: what it is, what it turns around, and its points. `on` tells what it is on."""
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    cut = {piece: solid.cells() for piece, (solid, _, _) in pieces.items()}
    parts = []
    for number, (piece, (_, joint, points)) in enumerate(pieces.items()):
        low = cut[piece][1]
        under = cut[on[piece]][1] if piece in on else np.zeros(3, int)
        at = np.array(joint) if piece in on else np.zeros(3, int)
        part = {"name": piece, "model": f"{name}.vox#{number}", "joint": numbers(at - low), "attach": numbers(at - under)}
        if piece in on:
            part["parent"] = on[piece]
        if points:
            part["points"] = {point: numbers(np.array(where) - low) for point, where in points.items()}
        parts.append(part)
    write_vox(folder / f"{name}.vox", [cells for cells, _ in cut.values()])
    whole = {"name": title, "parts": parts} | ({"clips": clips} if clips else {})
    (folder / f"{name}.rig.json").write_text(json.dumps(whole) + "\n")


def write_part(folder, name, solid, points):
    """Something in one piece."""
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    cells, low = solid.cells()
    write_vox(folder / f"{name}.vox", [cells])
    whole = {"model": f"{name}.vox", "size": [int(n) for n in cells.shape],
             "points": {point: numbers(np.array(where) - low) for point, where in points.items()}}
    (folder / f"{name}.points.json").write_text(json.dumps(whole, indent=2) + "\n")
