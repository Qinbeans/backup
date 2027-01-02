"""Scopes, and the mounts that hold them. Run from this folder: make.py ../../../packs/core

They are drawn on the SMG9, like the other sights. A mount goes where those go, and has a place `scope` in the middle
of its rings. That is where a scope has the same point: in the middle of its tube, which is as thick on all of them.

Each scope has a piece `zoom_ring`, with its lever. The clip `zoom` turns it from the least to the most, and the point `zoom` is
where a hand takes it. It ends behind the rings of every mount, so that the lever can go around."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "smg9_parts"))
from make import *

sys.path.append(str(Path(__file__).resolve().parents[1]))
import joints

THICK = 6                                                             # half of what is between two halves of a ring
SCREWS = every(4, 2)


def mount(name, z, color, edge, rings, foot=(24, 76)):
    """`z` is where the middle of its rings is, and `rings` where each of them begins and ends."""
    middle = (rings[0][0] + rings[-1][1]) / 2
    p = Part(name, "sight", SIGHT, scope=(0, middle, z), aim=(0, 24, z))
    p.put(box(6, foot, (63, 67)), color).put(box(4, foot, (62, 65)), 0)
    for y in rings:
        p.put(tube(9.5, y, z), color).put(tube(9.5, y, z) & (abs(X) > 8), color)
        p.put(tube(THICK, (y[0] - 1, y[1] + 1), z), 0)
        p.paint(tube(10, y, z) & (Z > z) & (Z < z + 1), GROOVE)       # where the two halves meet
        for x in ((-10, -7), (7, 10)):
            p.put(cross(1.3, x, sum(y) / 2, z + 2), STEEL)
        p.paint(tube(10, (y[0], y[0] + 1), z), edge)
    return p


# Light: two rings on a thin bridge, and a lever on its left that it comes off with.
scalawag_leap = mount("scalawag_leap", 86, PART, EDGE, ((30, 37), (62, 69)))
for y in ((30, 37), (62, 69)):
    scalawag_leap.put(box(3, y, (67, 78)), PART)
scalawag_leap.put(box(4, (28, 71), (67, 69)), PART).paint((Y > 40) & (Y < 59) & (Z > 68) & (Z < 69), EDGE)
scalawag_leap.put(block((-8, -6), (34, 62), (63, 66)), STEEL).put(block((-10, -7), (56, 63), (63, 67)), STEEL)
scalawag_leap.paint((X < -7) & (Y > 60), GOLD)

# Heavy: one block of it from ring to ring, with cuts through it, and three nuts.
bodger_mount = mount("bodger_mount", 86, TAN, TAN_LIGHT, ((26, 38), (61, 73)), (22, 78))
bodger_mount.put(box(6, (24, 75), (67, 73)), TAN)
for y in ((26, 38), (61, 73)):
    bodger_mount.put(box(5, y, (72, 79)), TAN)
    for at in (y[0] + 3, y[1] - 3):
        for x in ((-10, -7), (7, 10)):
            bodger_mount.put(cross(1.3, x, at, 88), STEEL)
    bodger_mount.put(cross(1.3, (-10, 10), sum(y) / 2, 88) & (abs(X) > 7), TAN)
for y in (44, 55):
    bodger_mount.put(cross(2.6, (-8, 8), y, 70), 0)
for y in (28, 50, 72):
    bodger_mount.put(cross(2.3, (5, 9), y, 64.5), STEEL).paint(cross(1, (8, 9), y, 64.5), GROOVE)
bodger_mount.paint((abs(X) > 5) & (Z > 72) & (Z < 73), TAN_LIGHT).paint((abs(X) > 5) & (Z > 67) & (Z < 68), TAN_DARK)

# High: two legs, to look through with the head up.
nosebleed_mount = mount("nosebleed_mount", 94, POLY, EDGE, ((28, 36), (63, 71)))
for start, way in (((28, 36), 1), ((63, 71), -1)):
    for z in range(67, 88):
        y = [n + way * round((87 - z) * 0.35) for n in start]
        nosebleed_mount.put(box(4, y, (z, z + 1)) & ~tube(THICK, (0, 100), 94), POLY)
        nosebleed_mount.paint(box(5, y, (z, z + 1)) & (abs(X) > 3) & (Z > 70) & (Z < 82) & (abs(Y - sum(y) / 2) < 1), GROOVE)
nosebleed_mount.put(box(5, (32, 68), (67, 69)), POLY)
for y in (38, 61):
    nosebleed_mount.put(cross(2.3, (5, 9), y, 64.5), STEEL)
nosebleed_mount.paint((Y > 47) & (Y < 52) & (Z > 68), RED)


# For the long ones: a foot in one piece with both rings, cut slanted, and a row of small screws along each.
spurr_mount = mount("spurr_mount", 91, STEEL, EDGE, ((24, 37), (62, 75)), (20, 84))
spurr_mount.put(box(6, (22, 82), (67, 72)), STEEL)
for y in ((24, 37), (62, 75)):
    spurr_mount.put(box(5.4, y, (72, 85)) & ~tube(THICK, (0, 100), 91), STEEL)
    for at in range(y[0] + 2, y[1], 3):
        spurr_mount.paint((abs(X) > 7) & ((Y - at - 0.5) ** 2 + (Z - 94) ** 2 < 1.6), GROOVE)
for y in (43, 50, 57):
    spurr_mount.put(cross(2.2, (-8, 8), y, 69.5), 0)
for y in (30, 72):
    spurr_mount.put(cross(2.6, (5, 9), y, 64.5), EDGE).paint(cross(1.2, (8, 9), y, 64.5), GROOVE)
spurr_mount.paint((abs(X) > 5) & (Z > 71) & (Z < 72), EDGE).paint((X < -8) & (Y > 26) & (Y < 35) & (Z > 87) & (Z < 89), GOLD)


def scope(name):
    return Part(name, "scope", (0, 49.5, 86), aim=(0, 12, 86))


def turrets(p, r, color, mark, height=98):
    p.put((X ** 2 + (Y - 50) ** 2 < r * r) & (Z > 86) & (Z < height), color)
    p.put(cross(r - 0.8, (6, 13), 50, 86), color).put(cross(r - 1.4, (-12, -5), 50, 86), color)
    p.paint(cross(1.4, (12, 13), 50, 86), mark).paint((X ** 2 + (Y - 50) ** 2 < 3) & (Z > height - 1), mark)


def open_ends(p, front, back):
    """The rest is seen through the game's own picture of it."""
    p.put(tube(front, (104, 107), 86), 0).put(tube(front, (103, 104), 86), LENS_DARK)
    p.put(tube(back, (-1, 3), 86), 0).put(tube(back, (2, 3), 86), GROOVE)


maelstrom_hit_eagle = scope("maelstrom_hit_eagle")
maelstrom_hit_eagle.put(tube(THICK, (8, 106), 86), POLY).put(tube(8.6, (0, 16), 86), POLY).put(tube(9, (0, 4), 86), RUBBER)
maelstrom_hit_eagle.put(tube(7.4, (92, 107), 86), POLY).put(tube(8.4, (16, 23), 86), RUBBER_LIGHT)                         # the zoom ring
maelstrom_hit_eagle.paint(tube(9, (16, 23), 86) & (np.sin(12 * np.arctan2(Z - 86, X + 0.0)) > 0.3), GROOVE)
maelstrom_hit_eagle.put(block((-15, -7), (17, 21), (84, 88)), PART).paint((X < -13) & (Z > 80), RED)                        # its lever
turrets(maelstrom_hit_eagle, 5.8, PART, GOLD)
maelstrom_hit_eagle.paint((X ** 2 + (Y - 50) ** 2 > 22) & (Z > 94), EDGE)
open_ends(maelstrom_hit_eagle, 6.6, 7)

# Brown, thicker behind and with large caps on its turrets.
maelstrom_rasor = scope("maelstrom_rasor")
maelstrom_rasor.put(tube(THICK, (8, 106), 86), BRONZE_DARK).put(tube(9.2, (0, 14), 86), BRONZE_DARK)
maelstrom_rasor.put(tube(9.4, (0, 4), 86), RUBBER).put(tube(9.4, (14, 23), 86), RUBBER)
maelstrom_rasor.paint(tube(10, (14, 23), 86) & (np.sin(16 * np.arctan2(Z - 86, X + 0.0)) > 0.2), GROOVE)
maelstrom_rasor.paint(tube(10, (23, 24), 86) | tube(10, (11, 12), 86), BRONZE_LIGHT)
maelstrom_rasor.put(tube(7.6, (90, 107), 86), BRONZE_DARK).paint(tube(8, (90, 91), 86), BRONZE_LIGHT)
maelstrom_rasor.put(block((-3, 3), (16, 21), (94, 102)), RUBBER).paint((Z > 100) & (Y < 27), GOLD)                          # its lever
maelstrom_rasor.put(box(7, (43, 57), (80, 92)), BRONZE_DARK)
turrets(maelstrom_rasor, 6.4, BRONZE, RED, 100)
maelstrom_rasor.paint((X ** 2 + (Y - 50) ** 2 > 28) & (Z > 92) & (np.sin(14 * np.arctan2(Y - 50.0, X + 0.0)) > 0), BRONZE_DARK)
open_ends(maelstrom_rasor, 6.6, 7.2)

# Half as long again, with a bell in front as wide as a cup, and turrets as large as bottle tops.
nightfarce_attacker = scope("nightfarce_attacker")
nightfarce_attacker.put(tube(THICK, (4, 122), 86), POLY).put(tube(9.2, (-12, 12), 86), POLY).put(tube(9.4, (-12, -7), 86), RUBBER)
nightfarce_attacker.put(tube(9.4, (12, 22), 86), RUBBER_LIGHT).paint(tube(10, (12, 22), 86) & (np.sin(18 * np.arctan2(Z - 86, X + 0.0)) > 0.2), GROOVE)
nightfarce_attacker.put(block((-13, -8), (15, 19), (84, 88)), PART)                                                         # its lever
for y in range(86, 112):
    nightfarce_attacker.put(tube(6 + 5.2 * (y - 86) / 26, (y, y + 1), 86), POLY)
nightfarce_attacker.put(tube(11.2, (112, 138), 86), POLY).paint(tube(12, (134, 135), 86) | tube(12, (112, 113), 86), EDGE)
nightfarce_attacker.put(box(7.4, (41, 59), (79, 93)), POLY)
turrets(nightfarce_attacker, 7.4, PART, GOLD, 103)
nightfarce_attacker.paint((X ** 2 + (Y - 50) ** 2 > 36) & (Z > 93) & (Z < 102) & (np.sin(20 * np.arctan2(Y - 50.0, X + 0.0)) > 0), GROOVE)
nightfarce_attacker.paint((X ** 2 + (Y - 50) ** 2 > 36) & (Z > 93) & (Z < 94), GOLD)
nightfarce_attacker.put(tube(9.8, (134, 139), 86), 0).put(tube(9.8, (133, 134), 86), LENS_DARK)
nightfarce_attacker.put(tube(7.4, (-13, -8), 86), 0).put(tube(7.4, (-9, -8), 86), GROOVE)


# Where each ring begins and ends, where a hand takes its lever, and how far it goes around the tube.
RINGS = ((maelstrom_hit_eagle, "Maelstrom hit eagle", (16, 23), (-14, 19, 86), 150), (maelstrom_rasor, "Maelstrom rasor", (14, 23), (0, 18.5, 101), 120),
         (nightfarce_attacker, "Nightfarce attacker", (12, 22), (-12, 17, 86), 150))


def save_scope(pack, part, title, along, lever, turn):
    ring = (Y > along[0]) & (Y < along[1]) & ~tube(THICK, along, 86)
    at = (0, sum(along) / 2, 86)
    points = {"body": {part.place: part.foot} | part.points, "zoom_ring": {"zoom": lever}}
    colors = bytearray(1024)
    for text, i in PALETTE.items():
        colors[4 * (i - 1):4 * i] = bytes.fromhex(text[1:]) + b"\xff"
    joints.write(Path(pack) / "items" / part.name, part.name, title, part.v, LOW, {"zoom_ring": (np.broadcast_to(ring, part.v.shape), at)},
                 points, {"zoom": joints.turning(1, zoom_ring=[(0, 0, 0), (0, turn, 0)])}, colors)


if __name__ == "__main__":
    for part in (scalawag_leap, bodger_mount, nosebleed_mount, spurr_mount):
        print(*part.save(sys.argv[1]))
    for ring in RINGS:
        save_scope(sys.argv[1], *ring)
