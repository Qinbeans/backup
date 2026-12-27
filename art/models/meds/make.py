"""make.py PACK: a bandage and a medkit, as they lie on their tiles."""
import json
import struct
import sys
from pathlib import Path

import numpy as np

rng = np.random.default_rng(3)
PALETTE = []


def ink(r, g, b):
    PALETTE.append((r, g, b))
    return len(PALETTE)


CLOTH = [ink(206, 198, 174), ink(190, 182, 158), ink(216, 210, 190)]
SHADE = ink(150, 142, 120)
CLIP = ink(160, 162, 164)
BAG = [ink(46, 92, 62), ink(40, 82, 56), ink(54, 102, 70)]
SEAM = ink(28, 56, 40)
WHITE = [ink(214, 212, 200), ink(200, 198, 186)]
RED = [ink(170, 34, 28), ink(150, 28, 24)]
STRAP = ink(30, 34, 32)


def pick(shades):
    return shades[rng.integers(len(shades))]


def bandage():
    """A roll, seen from its end, with the loose end hanging."""
    cells = np.zeros((10, 22, 22), int)
    for x, y, z in np.ndindex(*cells.shape):
        out = np.hypot(y + 0.5 - 10, z + 0.5 - 12)
        if out <= 9.5:
            turn = (out + np.arctan2(z - 12, y - 10) / np.pi) % 3
            cells[x, y, z] = SHADE if turn < 0.8 or out < 1.6 else pick(CLOTH)
        elif 17 <= y < 20 and 1 <= z < 12:
            cells[x, y, z] = pick(CLOTH)
    cells[0, 15:20, 11:13] = cells[-1, 15:20, 11:13] = CLIP
    return cells


def medkit():
    """A soft bag with a cross on both sides."""
    cells = np.zeros((14, 40, 34), int)
    for x, y, z in np.ndindex(*cells.shape):
        far, high = abs(y + 0.5 - 20), abs(z + 0.5 - 14)
        if z < 28 and (far / 20) ** 6 + (high / 14) ** 6 <= 1:
            side = x in (0, 13)
            cells[x, y, z] = SEAM if z in (19, 20) or far > 17.5 else pick(BAG)
            if side and max(far, high) < 8.5:
                cross = min(far, high) < 2.6 and max(far, high) < 6.5
                cells[x, y, z] = pick(RED if cross else WHITE)
        elif 4 <= x < 10 and z >= 27 and (11 <= far + 0.5 < 13.6 if z < 32 else far < 13 and z < 34):
            cells[x, y, z] = STRAP
    return cells


def save(folder, name, cells):
    chunk = lambda name, body: name + struct.pack("<II", len(body), 0) + body
    at = np.argwhere(cells)
    body = chunk(b"SIZE", struct.pack("<III", *cells.shape))
    body += chunk(b"XYZI", struct.pack("<I", len(at)) + b"".join(bytes([*map(int, a), int(cells[tuple(a)])]) for a in at))
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in PALETTE).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    whole = b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body
    (folder / f"{name}.vox").write_bytes(whole)
    (folder / f"{name}.points.json").write_text(json.dumps({"size": list(cells.shape), "points": {}}) + "\n")


if __name__ == "__main__":
    items = Path(sys.argv[1]) / "items"
    for name, make in (("bandage", bandage), ("medkit", medkit)):
        save(items / name, name, make())
