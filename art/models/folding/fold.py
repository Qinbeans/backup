"""Gives guns the clip `fold`, which turns their stock on its hinge to where it is the other way, and builds
the ADD a stock that a shoulder can rest on. Run it again after a gun was made anew: fold.py WEAPONS, with the
folder that has all of these guns in it. A gun that has the clip already is left alone."""
import json
import struct
import sys
from pathlib import Path

# How far the hinge is from the joint it had, and the turns of each piece, in degrees around x, y and z.
GUNS = {
    "smg9": ([0, 0, 0], {"stock": [[0, [0, 0, 0]], [1, [0, 0, 180]]]}),
    "saba": ([-7.5, 0, 0], {"stock": [[0, [0, 0, 0]], [1, [0, 0, -180]]]}),
    "hyna": ([-8, 0, 0], {"stock": [[0, [0, 0, 0]], [1, [0, 0, -180]]]}),
    "mk7": ([-8, 0, 0], {"stock": [[0, [0, 0, 0]], [1, [0, 0, -180]]]}),
    # The real one goes to the right, over the bolt's handle. Here it goes to the left, out of its way.
    "huntx": ([-8, -2, 0], {"stock": [[0, [0, 0, 0]], [1, [0, 0, -180]]]}),
    # Its own does not fold, but others go over its top, around two pins on its sides.
    "bernard": ([0, 4, 9], {"stock": [[0, [0, 0, 0]], [1, [-180, 0, 0]]]}),
    # It comes folded, over its top. The plate swings down behind it.
    "add": ([0, 0, 0], {"stock": [[0, [0, 0, 0]], [0.75, [180, 0, 0]], [1, [180, 0, 0]]],
                        "plate": [[0, [0, 0, 0]], [0.55, [0, 0, 0]], [1, [-90, 0, 0]]]}),
}
# In colours of the gun. The metal is as light as that of the receiver, or it cannot be seen on a tile.
FRAME, EDGE, PIN, RUBBER = 1, 1, 7, 4


def chunks(data):
    at = 20
    while at < len(data):
        name, size, _ = struct.unpack("<4sII", data[at:at + 12])
        yield name, data[at + 12:at + 12 + size]
        at += 12 + size


def model(size, voxels):
    cells = b"".join(bytes([*cell, colour]) for cell, colour in sorted(voxels.items()))
    return [(b"SIZE", struct.pack("<III", *size)), (b"XYZI", struct.pack("<I", len(voxels)) + cells)]


def box(voxels, xs, ys, zs, colour):
    voxels.update({(x, y, z): colour for x in range(*xs) for y in range(*ys) for z in range(*zs)})


def frame():
    """Two arms of bent sheet metal between the hinge and a tube for the plate."""
    voxels = {}
    box(voxels, (2, 14), (0, 9), (0, 19), FRAME)
    for xs in ((0, 2), (14, 16)):
        box(voxels, xs, (2, 6), (6, 10), PIN)
    for x, inner in ((1, 2), (13, 13)):
        box(voxels, (x, x + 2), (6, 114), (17, 22), FRAME)
        box(voxels, (inner, inner + 1), (12, 108), (21, 22), EDGE)
    for y in (22, 66):
        box(voxels, (3, 13), (y, y + 3), (17, 19), FRAME)
    box(voxels, (1, 15), (112, 118), (17, 22), RUBBER)
    return (16, 118, 22), voxels


def plate():
    """It lies between the arms, and is what goes against the shoulder. Its far end is at the tube."""
    voxels = {}
    box(voxels, (0, 10), (0, 42), (0, 3), FRAME)
    # What touches the shoulder has ribs, and its lower end is rounded off.
    for y in range(3, 40, 3):
        box(voxels, (1, 9), (y, y + 2), (0, 1), RUBBER)
    for x in (0, 9):
        for z in range(3):
            voxels.pop((x, 0, z))
    box(voxels, (3, 7), (12, 30), (2, 3), EDGE)
    return (10, 42, 3), voxels


def add_stock(folder, rig):
    path = folder / "add.vox"
    data = path.read_bytes()
    parts = list(chunks(data))
    shapes = [i for i, (name, _) in enumerate(parts) if name == b"XYZI"]
    stock = next(part for part in rig["parts"] if part["name"] == "stock")
    at = shapes[int(stock["model"].split("#")[1])]
    parts[at - 1:at + 1] = model(*frame())
    parts[shapes[-1] + 1:shapes[-1] + 1] = model(*plate())
    body = b"".join(name + struct.pack("<II", len(inside), 0) + inside for name, inside in parts)
    path.write_bytes(data[:8] + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
    # The tube is 114 along the stock, and the plate ends at it.
    rig["parts"].append({"name": "plate", "model": f"add.vox#{len(shapes)}", "joint": [5, 42, 1],
                         "attach": [8, 114, 19], "parent": "stock"})


for gun, (away, turns) in GUNS.items():
    folder = Path(sys.argv[1]) / gun
    path = folder / f"{gun}.rig.json"
    rig = json.loads(path.read_text())
    if "fold" in rig["clips"]:
        print(gun, "folds already")
        continue
    stock = next(part for part in rig["parts"] if part["name"] == "stock")
    for field in ("joint", "attach"):
        stock[field] = [a + b for a, b in zip(stock[field], away)]
    if gun == "add":
        add_stock(folder, rig)
    rig["clips"]["fold"] = {"duration": 1, "loop": False, "markers": [], "tracks": [
        {"part": part, "keys": keys, "moves": [[0, [0, 0, 0]]]} for part, keys in turns.items()]}
    path.write_text(json.dumps(rig) + "\n")
    print(gun, "folds")
