"""Cuts what can move out of something in one piece, and writes it with a joint: NAME.vox and NAME.rig.json."""
import json
import struct
from pathlib import Path

import numpy as np


def chunk(name, data):
    return name + struct.pack("<II", len(data), 0) + data


def turning(seconds, **turns):
    """A clip in which each piece goes evenly through these turns, in degrees around x, y and z."""
    def keys(steps):
        return [[round(seconds * i / (len(steps) - 1), 4), list(turn)] for i, turn in enumerate(steps)]
    return {"duration": seconds, "loop": False, "markers": [], "tracks": [
        {"part": piece, "keys": keys(steps), "moves": [[0, [0, 0, 0]]]} for piece, steps in turns.items()]}


def write(folder, name, title, cells, low, moving, points, clips, colors):
    """`cells` are colours, and begin at `low`. `moving` tells for each piece which of them it has, and its joint. The rest is
    `body`. `points` are by piece. All places are in the coordinates of whoever drew it."""
    rest, cut = cells.copy(), {}
    for piece, (which, joint) in moving.items():
        own = np.where(which, rest, 0)
        rest[which] = 0
        cut[piece] = (own, np.array(joint, float))
    cut = {"body": (rest, None)} | cut
    body, parts, lows = b"", [], {}
    for number, (piece, (solid, joint)) in enumerate(cut.items()):
        at = np.argwhere(solid > 0)
        first = at.min(0)
        size, lows[piece] = at.max(0) + 1 - first, first + low
        voxels = np.c_[at - first, solid[tuple(at.T)]].astype(np.uint8)
        body += chunk(b"SIZE", struct.pack("<III", *map(int, size)))
        body += chunk(b"XYZI", struct.pack("<I", len(voxels)) + voxels.tobytes())
        part = {"name": piece, "model": f"{name}.vox#{number}", "joint": [0.0] * 3, "attach": [0.0] * 3}
        if joint is not None:
            part |= {"joint": (joint - lows[piece]).tolist(), "attach": (joint - lows["body"]).tolist(), "parent": "body"}
        if piece in points:
            part["points"] = {point: (np.array(where, float) - lows[piece]).tolist() for point, where in points[piece].items()}
        parts.append(part)
    body += chunk(b"RGBA", bytes(colors))
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{name}.vox").write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
    (folder / f"{name}.rig.json").write_text(json.dumps({"name": title, "parts": parts, "clips": clips}) + "\n")
    (folder / f"{name}.points.json").unlink(missing_ok=True)
