"""The SMG9's own irons, drawn in the voxel editor (smg9_irons.voxed.json), with joints for both leaves. Usage: make.py PACK"""
import json
import struct
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import joints


def main(pack):
    data, at, found = (HERE / "smg9_irons.vox").read_bytes(), 20, {}
    while at < len(data):
        size = struct.unpack("<I", data[at + 4:at + 8])[0]
        found[data[at:at + 4]] = data[at + 12:at + 12 + size]
        at += 12 + size
    voxels = np.frombuffer(found[b"XYZI"][4:], np.uint8).reshape(-1, 4).astype(int)
    cells = np.zeros(struct.unpack("<III", found[b"SIZE"]), np.uint8)
    cells[tuple(voxels[:, :3].T)] = voxels[:, 3]
    _, y, z = np.ogrid[tuple(slice(0.5, n + 0.5) for n in cells.shape)]
    # Above the two feet. The knobs stay where they are.
    leaf = np.broadcast_to(z > 2, cells.shape) & (cells == cells[5, 0, 0])
    leaf |= np.broadcast_to(z > 3, cells.shape)
    behind = np.broadcast_to(y < 60, cells.shape)
    points = json.loads((HERE / "smg9_irons.points.json").read_text())["points"]
    joints.write(
        Path(pack) / "items" / "smg9_irons", "smg9_irons", "Folding irons", cells, np.zeros(3),
        {"rear_leaf": (leaf & behind, (5, 4, 2)), "front_leaf": (leaf & ~behind, (5, 116, 2))},
        {"body": {"sight": points["sight"]}, "rear_leaf": {"aim": points["aim"]}},
        {"flip": joints.turning(1, rear_leaf=[(0, 0, 0), (-90, 0, 0)], front_leaf=[(0, 0, 0), (90, 0, 0)])}, found[b"RGBA"])


if __name__ == "__main__":
    main(sys.argv[1])
