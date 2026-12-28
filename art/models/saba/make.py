"""The Saba and the parts made for it. Run from this folder: make.py ../../../packs/core

Everything is in the coordinates of the gun itself: x to the right with 0 in its middle, y towards the
muzzle with 0 at the rear of the receiver, z up with 0 just under the magazine. One voxel is 2.5 mm.
"""
import json
import struct
import sys
from pathlib import Path

import numpy as np

LOW = np.array([-16, -100, -8])
SIZE = np.array([32, 440, 112])
X, Y, Z = np.ogrid[tuple(slice(l + 0.5, l + s + 0.5) for l, s in zip(LOW, SIZE))]
PALETTE = {}


def ink(text):
    return PALETTE.setdefault(text, len(PALETTE) + 1)


STEEL, EDGE, DARK, GROOVE = ink("#232528"), ink("#404349"), ink("#17181a"), ink("#0c0d0e")
POLY, POLY_DARK, POLY_LIGHT = ink("#303236"), ink("#25262a"), ink("#41444a")
BRIGHT, BARREL_GREY, MAG, MAG_LIGHT = ink("#6a6e74"), ink("#2d2f33"), ink("#202124"), ink("#34363a")
RED, BRASS, BEAD = ink("#a82c1e"), ink("#b08a3c"), ink("#d8b050")


def box(w, y, z):
    return (abs(X) < w) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def block(x, y, z):
    return (X > x[0]) & (X < x[1]) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def tube(r, y, z, x=0.0):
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

    def cells(self):
        at = np.argwhere(self.v > 0)
        low, high = at.min(0), at.max(0) + 1
        return self.v[tuple(slice(a, b) for a, b in zip(low, high))], low + LOW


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


# The pieces of the gun.

# The receiver: flat sides, and a top cover that slopes down at the back.
body = Solid()
body.put(side(7, (0, 58), (126, 58), (126, 79), (0, 79)), STEEL)
body.put(side(6, (0, 58), (99, 58), (99, 85), (22, 85), (0, 73)), STEEL)
body.put(side(5, (0, 73), (99, 73), (99, 86), (24, 86), (0, 74)), STEEL)
body.put(box(6, (99, 126), (78, 83)), STEEL)
body.paint(box(7, (0, 126), (79, 80)) | box(7, (0, 126), (58, 59)), EDGE)
body.paint(side(6, (1, 73), (23, 84), (23, 86), (0, 75)), EDGE).paint(box(2, (24, 96), (85, 86)), EDGE)
body.paint((abs(X) > 4) & (Y > 24) & (Y < 96) & (Z > 83) & (Z < 84), DARK)
body.paint(box(7, (97, 99), (58, 79)), DARK)                              # where the front block begins
# The port that the bolt is seen in, and the slot that its handle runs in.
body.put(block((4, 8), (30, 96), (72, 80)), 0)
body.put(block((5, 7), (30, 62), (72, 80)), STEEL).put(block((5, 7), (34, 62), (74, 77)), 0)
body.paint(block((5, 7), (30, 62), (73, 74)), EDGE)
body.paint(block((3, 4), (30, 96), (72, 80)), GROOVE)
for y, z in ((8, 66), (22, 63), (50, 63), (104, 71), (118, 64), (118, 74)):
    body.paint(cross(1.3, (-8, 8), y, z) & (abs(X) > 5), EDGE)
body.paint((abs(X) > 6) & (Y > 56) & (Y < 96) & (Z > 60) & (Z < 61), DARK)
# The long safety lever on the right turns, and a rail for a sight on the left.
lever = Solid()
lever.put(block((7, 8), (20, 78), (66, 69)) & (abs(Z - 67.5 - (Y - 50) * 0.02) < 1.6), EDGE)
lever.put(cross(3.4, (7, 9), 22, 68), EDGE).paint(cross(1.2, (7, 9), 22, 68), BRIGHT)
lever.put(block((7, 9), (72, 78), (62, 66)), EDGE)
body.put(block((-8, -7), (34, 90), (64, 70)), DARK).put(block((-9, -8), (34, 90), (64, 65)), DARK)
body.put(block((-9, -8), (34, 90), (69, 70)), DARK)
# Behind it, what the stock folds on.
body.put(block((-7, -3), (-3, 1), (58, 76)), DARK).paint(block((-7, -3), (-3, 1), (64, 66)), GROOVE)
# The well, the guard around the trigger, and the catch for the magazine.
body.put(box(7, (58, 97), (55, 58)), DARK)
body.put(box(2, (24, 58), (43, 45)), DARK).put(box(2, (56, 58), (44, 58)), DARK).put(box(2, (24, 26), (44, 58)), DARK)
body.put(box(1.5, (58, 61), (47, 56)), EDGE).put(box(1.5, (61, 63), (47, 50)), EDGE)
# The block on the barrel that holds the front sight, with its tall post between two ears.
body.put(side(5, (184, 66), (197, 66), (195, 78), (189, 85), (182, 85), (184, 76)), STEEL)
body.put(box(5.4, (185, 195), (66, 76)), STEEL).paint(box(6, (188, 190), (66, 76)), EDGE)
body.put(box(3, (182, 189), (84, 86)), DARK)
body.put((abs(X) > 2) & box(4, (182, 188), (86, 91)), DARK)
body.put(box(1, (184, 186), (84, 89)), DARK).paint(box(1, (184, 185), (88, 89)), BEAD)
body.put(box(1.5, (196, 199), (62, 67)), DARK)                            # a sling loop under it
# The rib, from the rear sight to the front one, on small posts.
body.put(box(3, (100, 183), (82, 84)), DARK).paint(box(1, (100, 183), (83, 84)) & every(3, 1), GROOVE)
body.paint((abs(X) > 2) & box(3, (100, 183), (83, 84)), EDGE)
for y in (112, 128, 144, 160, 176):
    body.put(box(2, (y, y + 3), (76, 82)), DARK)
# The rear sight: a leaf with a notch.
body.put(box(5, (96, 108), (79, 85)), DARK)
body.put((abs(X) > 1) & box(4, (97, 101), (85, 91)), DARK).put(box(1, (97, 101), (84, 86)), DARK)
body.paint((abs(X) > 3) & (Y < 98) & box(4, (97, 101), (89, 91)), EDGE)

barrel = Solid()
barrel.put(tube(4.8, (122, 266), 71), BARREL_GREY).put(tube(5.6, (122, 131), 71), STEEL)
barrel.paint((abs(X) < 1.5) & tube(4.8, (131, 264), 71) & (Z > 74), EDGE)
barrel.put(tube(5.4, (259, 266), 71), BARREL_GREY).paint(tube(6, (259, 260), 71), GROOVE)
barrel.put(tube(2.8, (262, 268), 71), 0).paint(tube(3.6, (261, 262), 71), GROOVE)
barrel.put(tube(2.6, (122, 186), 61), DARK)                               # the gas rod under it

guard = Solid()
guard.put(side(8, (126, 56), (160, 57), (182, 60), (189, 65), (189, 75), (184, 77), (126, 77)), POLY)
guard.put((abs(X) > 7) & side(9, (126, 56), (160, 57), (182, 60), (189, 65), (189, 75), (126, 77)), 0)
guard.put(side(9, (126, 58), (158, 59), (180, 62), (186, 68), (181, 73), (126, 74)) & (abs(X) > 6), POLY)
guard.put(side(6, (126, 54), (158, 55), (178, 59), (126, 59)), POLY)
# The oval panel with its chequering.
panel = ((Y - 151) / 24.0) ** 4 + ((Z - 66) / 5.6) ** 2
guard.paint((abs(X) > 7) & (panel < 1), POLY_DARK)
guard.paint((abs(X) > 7) & (panel < 0.8) & ((((Y - 0.5) + (Z - 0.5)) % 4 < 1) | (((Y - 0.5) - (Z - 0.5)) % 4 < 1)), GROOVE)
guard.paint((abs(X) > 7) & (panel >= 1) & (panel < 1.45), POLY_LIGHT)
guard.paint((abs(X) > 5) & (Z > 76), POLY_LIGHT).paint(box(9, (126, 128), (55, 78)), DARK)
guard.put(box(4, (126, 184), (77, 78)), DARK)
guard.put(tube(5.2, (125, 192), 71), 0).put(tube(3, (125, 192), 61), 0)

grip = Solid()
grip.put(side(5, (8, 58), (29, 58), (27, 51), (20, 13), (-1, 14), (6, 45)), POLY)
grip.put(side(5, (-2, 17), (21, 16), (21, 12), (-2, 13)), POLY_DARK)
grip.paint((abs(X) > 4) & outline((11, 48), (23, 48), (17, 20), (4, 20)), POLY_DARK)
grip.paint((abs(X) > 4) & outline((11, 46), (21, 46), (16, 22), (6, 22)) & ((((Y - 0.5) + (Z - 0.5)) % 4 < 1) | (((Y - 0.5) - (Z - 0.5)) % 4 < 1)), GROOVE)
grip.paint((abs(X) < 2) & (Z > 16) & outline((0, 14), (4, 14), (12, 56), (6, 56)), POLY_LIGHT)

stock = Solid()
shape = ((-3, 74), (-94, 69), (-94, 28), (-86, 28), (-24, 59), (-3, 59))
stock.put(side(4, *shape), POLY)
stock.put(box(5, (-6, -1), (58, 75)), DARK)                               # the hinge
stock.put(box(5, (-97, -93), (26, 70)), POLY_DARK).paint(box(5, (-97, -93), (26, 70)) & ((Z - 0.5) % 4 < 1), GROOVE)
ring = ((-22, 69), (-78, 66), (-84, 60), (-78, 53), (-56, 53), (-32, 62), (-22, 63))
inner = ((-25, 67), (-77, 64), (-81, 60), (-76, 55), (-57, 55), (-33, 64), (-25, 65))
stock.put((abs(X) > 3) & outline(*ring), 0).put((abs(X) > 3) & (abs(X) < 4) & outline(*inner), POLY)
stock.paint((abs(X) > 2) & (abs(X) < 3) & outline(*ring), POLY_DARK)
stock.put(side(5, (-9, 69), (-15, 69), (-15, 65), (-9, 65)), 0)            # a slot for a sling
for y, z in ((-84, 46), (-84, 36)):
    stock.paint(cross(2, (-6, 6), y, z) & (abs(X) > 3), DARK)
stock.paint(outline((-3, 74), (-94, 69), (-94, 67.5), (-3, 72.5)), POLY_LIGHT)

# Curved, deep and long: the shells lie in it one over another.
MAGAZINE = ((57, 62), (94, 62), (95, 46), (99, 28), (108, 7), (80, -4), (69, 16), (61, 36), (57, 52))
magazine = Solid()
magazine.put(side(6, *MAGAZINE), MAG)
magazine.paint((abs(X) > 5) & outline((66, 56), (71, 56), (76, 36), (93, 9), (89, 7), (72, 34)), MAG_LIGHT)
magazine.paint((abs(X) > 5) & outline((77, 56), (82, 56), (87, 36), (102, 12), (98, 11), (83, 34)), MAG_LIGHT)
magazine.paint((abs(X) > 5) & outline((66, 56), (68, 56), (73, 36), (89, 8), (87, 7), (70, 34)), GROOVE)
magazine.paint((abs(X) > 5) & outline((77, 56), (79, 56), (84, 36), (98, 11), (96, 10), (81, 34)), GROOVE)
magazine.put(side(6.6, (108, 9), (109, 5), (80, -7), (78, -2)), EDGE)     # the floor plate
magazine.paint(outline((91, 62), (94, 62), (95, 46), (99, 28), (108, 7), (105, 6), (96, 28), (92, 46)), EDGE)

shell = Solid()
shell.put(tube(3.6, (65, 89), 62), RED).put(tube(3.8, (61, 66), 62), BRASS)

bolt = Solid()
bolt.put(block((4, 6), (64, 96), (72, 80)), BRIGHT).paint(block((4, 6), (64, 96), (72, 74)), EDGE)
bolt.paint(block((4, 6), (86, 88), (72, 80)), DARK)
bolt.put(block((5, 8), (88, 93), (74, 77)), BRIGHT)                       # the handle, and its knob
bolt.put(block((8, 14), (88, 93), (74, 77)), STEEL).put(block((12, 15), (86, 93), (73, 78)), BRIGHT)

trigger = Solid()
trigger.put(side(1.5, (40, 58), (45, 58), (43, 52), (45, 46), (42, 46), (40, 52)), EDGE)

# name: what it is, what it turns around, and its points.
PIECES = {
    "body": (body, (0, 15, 39), dict(
        grip=(0, 14, 39), aim=(0, 99, 89), sight=(0, 46, 86), magazine=(0, 76, 58), stock=(0, 0, 66),
        handguard=(0, 126, 68), barrel=(0, 126, 71), bolt=(5, 80, 76), trigger=(0, 43, 58), port=(7, 78, 76))),
    "barrel": (barrel, (0, 126, 71), dict(muzzle=(0, 266, 71))),
    "handguard": (guard, (0, 126, 68), dict(support=(0, 154, 55))),
    "grip": (grip, (0, 14, 39), {}),
    "stock": (stock, (0, 0, 66), {}),
    "magazine": (magazine, (0, 92, 60), dict(round=(0, 62, 62))),
    "bolt": (bolt, (5, 80, 76), {}),
    "trigger": (trigger, (0, 43, 58), {}),
    "selector": (lever, (7, 22, 68), {}),
    "round": (shell, (0, 62, 62), {}),
}
ON = {name: "body" for name in PIECES if name != "body"} | {"round": "magazine"}


# The clips, at the pace of the SMG9's. The rules stretch them to their own times.
def ease(*keys, steps=8):
    """(seconds, value) keys, slow at both ends of each part."""
    out = [keys[0]]
    for (a, start), (b, end) in zip(keys, keys[1:]):
        for i in range(1, steps + 1):
            t = i / steps
            s = t * t * (3 - 2 * t)
            out.append((a + (b - a) * t, [p + (q - p) * s for p, q in zip(start, end)]))
    return [[round(at, 4), [round(n, 4) for n in value]] for at, value in out]


def track(part, moves=None, keys=None):
    return {"part": part, "keys": keys or [[0, [0, 0, 0]]], "moves": moves or [[0, [0, 0, 0]]]}


BACK = -30                                                                # how far the bolt goes
STILL, NO = [0, 0, 0], [0, 0, 0]
trigger_pull = track("trigger", keys=ease((0, NO), (0.02, [-18, 0, 0]), (0.05, [-18, 0, 0]), (0.066, NO)))
# It rocks out forwards around its front catch, and then goes down.
mag_keys = ease((0.08, NO), (0.3, [22, 0, 0]), (0.7, [30, 0, 0]), (1.3, [30, 0, 0]), (1.68, [22, 0, 0]), (1.83, NO))
mag_moves = ease((0.08, STILL), (0.3, [0, 3, -5]), (0.7, [0, 16, -225]), (1.3, [0, 8, -50]), (1.68, [0, 2, -6]), (1.83, STILL))
magazine_track = track("magazine", mag_moves, mag_keys)
CLIPS = {
    # One position in a second: on safe it closes the slot of the bolt's handle.
    "selector": (1.0, [track("selector", keys=[[0, [9, 0, 0]], [1, NO]])], []),
    "fire": (0.066, [track("bolt", [[0, STILL], [0.017, [0, BACK, 0]], [0.04, [0, BACK, 0]], [0.066, STILL]]), trigger_pull], []),
    "fire_last": (0.066, [track("bolt", [[0, STILL], [0.017, [0, BACK, 0]]]), trigger_pull], []),
    "check_magazine": (1.5, [track(
        "magazine", ease((0.08, STILL), (0.45, [0, 10, -38]), (1.05, [0, 10, -38]), (1.32, [0, 2, -5]), (1.45, STILL)),
        ease((0.08, NO), (0.45, [24, 0, 0]), (1.05, [24, 0, 0]), (1.32, [12, 0, 0]), (1.45, NO)))], []),
    "reload": (1.9, [magazine_track], [("magazine_out", 0.78), ("magazine_in", 1.83)]),
    "reload_empty": (2.7, [
        magazine_track,
        track("bolt", ease((0, [0, BACK, 0]), (2.0, [0, BACK, 0]), (2.42, [0, BACK - 4, 0]), (2.53, STILL))),
    ], [("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.53)]),
}


def save_gun(pack):
    folder = Path(pack) / "weapons" / "saba"
    folder.mkdir(parents=True, exist_ok=True)
    cut = {name: solid.cells() for name, (solid, _, _) in PIECES.items()}
    models, parts = [], []
    for number, (name, (_, joint, points)) in enumerate(PIECES.items()):
        cells, low = cut[name]
        models.append(cells)
        under = cut[ON[name]][1] if name in ON else np.zeros(3, int)
        at = np.array(joint) if name in ON else np.zeros(3, int)
        part = {"name": name, "model": f"saba.vox#{number}",
                "joint": numbers(np.array(joint) - low if name in ON else -low),
                "attach": numbers(at - under)}
        if name in ON:
            part["parent"] = ON[name]
        if points:
            part["points"] = {point: numbers(np.array(where) - low) for point, where in points.items()}
        parts.append(part)
    clips = {name: {"duration": seconds, "loop": False, "tracks": tracks,
                    "markers": [{"name": marker, "at": at} for marker, at in markers]}
             for name, (seconds, tracks, markers) in CLIPS.items()}
    write_vox(folder / "saba.vox", models)
    (folder / "saba.rig.json").write_text(json.dumps({"name": "Saba", "parts": parts, "clips": clips}) + "\n")


# The parts made for it. `foot` is where one goes on the gun.

def save_item(pack, name, solid, place, foot, **points):
    cells, low = solid.cells()
    folder = Path(pack) / "items" / name
    folder.mkdir(parents=True, exist_ok=True)
    write_vox(folder / f"{name}.vox", [cells])
    own = {place: foot, **points}
    whole = {"model": f"{name}.vox", "size": [int(n) for n in cells.shape],
             "points": {point: numbers(np.array(where) - low) for point, where in own.items()}}
    (folder / f"{name}.points.json").write_text(json.dumps(whole, indent=2) + "\n")


brake = Solid()
brake.put(tube(6.4, (262, 292), 71), DARK).put(tube(7, (262, 268), 71), STEEL)
for y in (272, 279, 286):
    brake.put((abs(X) > 3) & tube(7, (y, y + 4), 71) & (abs(Z - 71) < 3), 0)
    brake.put(tube(7, (y, y + 4), 71) & (Z > 75), 0)
brake.paint(tube(7, (290, 292), 71), BRIGHT)
brake.put(tube(3, (262, 294), 71), 0)

pipe = Solid()
pipe.put(tube(4.8, (122, 330), 71), BARREL_GREY).put(tube(5.6, (122, 131), 71), STEEL)
pipe.paint((abs(X) < 1.5) & tube(4.8, (131, 328), 71) & (Z > 74), EDGE)
pipe.put(tube(2.8, (326, 332), 71), 0).paint(tube(3.6, (325, 326), 71), GROOVE)
pipe.put(tube(2.6, (122, 186), 61), DARK)
pipe.put(box(1, (322, 326), (74, 78)), BEAD)

rails = Solid()
rails.put(box(8, (126, 184), (58, 77)), STEEL).put(box(6, (126, 184), (55, 58)), STEEL)
for y in range(134, 178, 11):                                             # long slots
    rails.put((abs(X) > 6) & (Y > y) & (Y < y + 7) & (Z > 63) & (Z < 70), 0)
rails.paint((abs(X) > 5) & (abs(X) < 6) & (Z > 63) & (Z < 70), GROOVE)
for x in (-9.5, 9.5):                                                     # a rail on each side
    rails.put((abs(X - x) < 1.5) & (Y > 130) & (Y < 182) & (Z > 72) & (Z < 76), DARK)
    rails.put((abs(X - x) < 1.5) & (Y > 130) & (Y < 182) & (Z > 58) & (Z < 62), DARK)
rails.put((abs(X) > 8) & every(5, 2) & (Y > 130) & (Y < 182) & ((abs(Z - 74) < 2) | (abs(Z - 60) < 2)), 0)
rails.put(box(5, (130, 182), (52, 55)), DARK).put(box(5, (130, 182), (52, 54)) & every(5, 2), 0)
rails.put(box(4, (126, 184), (77, 78)), DARK).paint(box(9, (182, 184), (55, 78)), EDGE)
rails.put(tube(5.2, (125, 192), 71), 0).put(tube(3, (125, 192), 61), 0)


def main(pack):
    save_gun(pack)
    save_item(pack, "saba_brake", brake, "muzzle", (0, 266, 71), exit=(0, 292, 71))
    save_item(pack, "saba_pipe", pipe, "barrel", (0, 126, 71), muzzle=(0, 330, 71))
    save_item(pack, "saba_rail_guard", rails, "handguard", (0, 126, 68), support=(0, 154, 52))


if __name__ == "__main__":
    main(sys.argv[1])
