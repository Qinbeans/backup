"""The red dot, drawn in the voxel editor (red_dot.voxed.json), with a clamp for a rail below it. Usage: make.py PACK

The clamp goes around the teeth, and its two bars lie in the gaps between them. So the dot is no higher than without it."""
import json
import struct
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
# How far the clamp reaches down, and the colours of it: those of the sight itself.
DEEP, PART, EDGE, STEEL = 3, 1, 2, 3


def chunk(name, data):
    return name + struct.pack("<II", len(data), 0) + data


def main(pack):
    data, at, found = (HERE / "red_dot.vox").read_bytes(), 20, {}
    while at < len(data):
        size = struct.unpack("<I", data[at + 4:at + 8])[0]
        found[data[at:at + 4]] = data[at + 12:at + 12 + size]
        at += 12 + size
    voxels = np.frombuffer(found[b"XYZI"][4:], np.uint8).reshape(-1, 4).astype(int)
    points = json.loads((HERE / "red_dot.points.json").read_text())["points"]
    # Two more on each side, for the nuts and levers.
    wide, long, high = np.array(struct.unpack("<III", found[b"SIZE"])) + (4, 0, DEEP)
    cells = np.zeros((wide, long, high), np.uint8)
    cells[tuple((voxels[:, :3] + (2, 0, DEEP)).T)] = voxels[:, 3]
    x, y, z = np.ogrid[tuple(slice(0.5, n + 0.5) for n in cells.shape)]
    x = x - wide / 2
    z = z - DEEP
    for foot in ((1, 9), (13, 21)):
        along = (y > foot[0]) & (y < foot[1])
        cells[np.broadcast_to(along & (abs(x) > 4) & (abs(x) < 5) & (z < 0), cells.shape)] = PART
        cells[np.broadcast_to(along & (abs(x) > 3) & (abs(x) < 5) & (z < -2), cells.shape)] = EDGE
    for bar in (6, 14):
        along = (y > bar) & (y < bar + 2)
        cells[np.broadcast_to(along & (abs(x) < 6) & (z > -1) & (z < 0), cells.shape)] = STEEL
        cells[np.broadcast_to(along & (abs(x) > 4) & (abs(x) < 6) & (z > -2) & (z < 0), cells.shape)] = STEEL
        lever = (y > bar - 1) & (y < bar + 5) & (x < -5) & (x > -7) & (z < -1) & (z > -3)
        cells[np.broadcast_to(lever, cells.shape)] = STEEL
    at = np.argwhere(cells > 0)
    low, high = at.min(0), at.max(0) + 1
    voxels = np.c_[at - low, cells[tuple(at.T)]].astype(np.uint8)
    size = (high - low).tolist()
    body = chunk(b"SIZE", struct.pack("<III", *size)) + chunk(b"XYZI", struct.pack("<I", len(voxels)) + voxels.tobytes()) + chunk(b"RGBA", found[b"RGBA"])
    folder = Path(pack) / "items" / "red_dot"
    (folder / "red_dot.vox").write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
    points = {name: [float(a + b - c) for a, b, c in zip(where, (2, 0, DEEP), low)] for name, where in points.items()}
    (folder / "red_dot.points.json").write_text(json.dumps({"model": "red_dot.vox", "size": size, "points": points}, indent=2) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
