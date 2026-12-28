"""Parts to swap on the SMG9. Run from this folder: make.py ../../../packs/core

Everything is in the coordinates of the gun itself: x to the right with 0 in its middle, y towards the
muzzle with 0 at the rear of the receiver, z up. One voxel is 2.5 mm. `foot` is where a part goes on the
gun, and `points` are places that it has for others.
"""
import json
import struct
import sys
from pathlib import Path

import numpy as np

LOW = np.array([-24, -110, -40])
SIZE = np.array([48, 420, 150])
X, Y, Z = np.ogrid[tuple(slice(l + 0.5, l + s + 0.5) for l, s in zip(LOW, SIZE))]
PALETTE = {}


def ink(text):
    return PALETTE.setdefault(text, len(PALETTE) + 1)


BODY, EDGE, POLY, POLY_DARK = ink("#2f3135"), ink("#3d4045"), ink("#292a2e"), ink("#1e1f22")
PART, GROOVE, STEEL = ink("#18191b"), ink("#0e0f10"), ink("#54575d")
TAN, TAN_DARK, TAN_LIGHT = ink("#8a7350"), ink("#6c5940"), ink("#a48b62")
BRONZE, BRONZE_DARK, BRONZE_LIGHT = ink("#5c4029"), ink("#432d1d"), ink("#7a583a")
GOLD, GOLD_DARK, GOLD_LIGHT = ink("#c79a3a"), ink("#94702a"), ink("#e6c266")
RED, RED_DARK, RED_LIGHT = ink("#b02a22"), ink("#7c1d18"), ink("#d84a3a")
RUBBER, RUBBER_LIGHT = ink("#222324"), ink("#303234")
GLASS = ink("#c8863a")                                                # the game leaves this away
LENS, LENS_DARK, WHITE, GREEN = ink("#e8ecd8"), ink("#a8b0a0"), ink("#c9c9c0"), ink("#3fae5a")


class Part:
    def __init__(self, name, place, foot, **points):
        self.name, self.place, self.foot, self.points = name, place, foot, points
        self.v = np.zeros(SIZE, np.uint8)

    def put(self, where, color):
        """color 0 takes away. Several colours are for `paint`."""
        self.v[np.broadcast_to(where, self.v.shape)] = color
        return self

    def paint(self, where, color):
        self.v[np.broadcast_to(where, self.v.shape) & (self.v > 0)] = color
        return self

    def save(self, pack):
        at = np.argwhere(self.v > 0)
        low, high = at.min(0), at.max(0) + 1
        cells = self.v[tuple(slice(a, b) for a, b in zip(low, high))]
        size = high - low
        folder = Path(pack) / "items" / self.name
        folder.mkdir(parents=True, exist_ok=True)
        at = np.argwhere(cells > 0)
        voxels = np.c_[at, cells[tuple(at.T)]].astype(np.uint8)

        def chunk(name, data):
            return name + struct.pack("<II", len(data), 0) + data
        colors = bytearray(1024)
        for text, i in PALETTE.items():
            colors[4 * (i - 1):4 * i] = bytes.fromhex(text[1:]) + b"\xff"
        body = (chunk(b"SIZE", struct.pack("<III", *map(int, size)))
                + chunk(b"XYZI", struct.pack("<I", len(voxels)) + voxels.tobytes()) + chunk(b"RGBA", bytes(colors)))
        (folder / f"{self.name}.vox").write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
        own = {self.place: self.foot, **self.points}
        points = {n: [float(p - l - m) for p, l, m in zip(at, LOW, low)] for n, at in own.items()}
        whole = {"model": f"{self.name}.vox", "size": size.tolist(), "points": points}
        (folder / f"{self.name}.points.json").write_text(json.dumps(whole, indent=2) + "\n")
        return self.name, size.tolist(), len(voxels)


def box(w, y, z):
    return (abs(X) < w) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def block(x, y, z):
    return (X > x[0]) & (X < x[1]) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def tube(r, y, z, x=0.0):
    return ((X - x) ** 2 + (Z - z) ** 2 < r * r) & (Y > y[0]) & (Y < y[1])


def cross(r, x, y, z):
    """A tube from side to side."""
    return ((Y - y) ** 2 + (Z - z) ** 2 < r * r) & (X > x[0]) & (X < x[1])


def every(n, much, start=0):
    return ((Y - 0.5 - start) % n) < much


SIGHT, GRIP, WELL, TRIGGER = (0, 36, 65), (0, 17, 12), (0, 73, 18), (0, 43, 30)
# These are drawn 3 further ahead than they are on the gun, all by the same.
BARREL, HANDGUARD, STOCK = (0, 117, 52), (0, 93, 51), (0, -3, 48)


def shroud(name, end, colors, rail_low, under):
    """The same outline as the receiver that it goes on."""
    main, dark, light = colors
    y, half = (93, end), (93 + end) // 2 + 4
    p = Part(name, "handguard", HANDGUARD, left=(-8, half, 51), right=(8, half, 51),
             under=(0, under, 36), support=(0, under + 6, 36))
    p.put(box(8, y, (42, 60)) | box(6, y, (38, 42)) | box(5, y, (60, 63)) | box(6, y, (60, 61)), main)
    p.put((abs(X) > 7) & (Y > 93) & (Y < end) & (((Z > 58) & (Z < 60)) | ((Z > 42) & (Z < 43))), 0)
    p.paint(((Z > 56) & (Z < 57)) | ((Z > 42) & (Z < 44)), light).paint((Z > 47) & (Z < 48), dark)
    p.put(tube(5.2, (93, end), 52), 0)                                 # the barrel runs free in it
    p.paint(tube(6.3, (93, end), 52), GROOVE)
    p.put(box(4, (93, end), (63, 64)), PART).put(box(4, (93, end), (64, 65)) & every(4, 2, 1), PART)
    p.put(box(4, rail_low, (36, 38)), PART).put(box(4, rail_low, (36, 37)) & every(4, 2), 0)
    p.paint((Y > end - 1.1), light)
    return p


long_shroud = shroud("long_shroud", 188, (TAN, TAN_DARK, TAN_LIGHT), (104, 184), 142)
for i in range(5):                                                    # long slots that one can look through
    y = (101 + 17 * i, 113 + 17 * i)
    long_shroud.put(((X > 4) | (X < -4)) & (Y > y[0]) & (Y < y[1]) & (Z > 49.5) & (Z < 54.5)
                    & (abs(Y - sum(y) / 2) + abs(Z - 52) < 7.6), 0)
    long_shroud.put(((X > 6.5) | (X < -6.5)) & (abs(X) < 8) & (Y > y[0] + 2) & (Y < y[1] - 2) & (Z > 44.5) & (Z < 46.5), 0)
long_shroud.paint((abs(X) > 6) & (Y > 184) & (Y < 186) & (Z > 44) & (Z < 58), GROOVE)

short_shroud = shroud("short_shroud", 123, (BRONZE, BRONZE_DARK, BRONZE_LIGHT), (99, 119), 109)
for i in range(3):                                                    # slanted cuts, one behind the other
    middle = 100.5 + 8 * i
    short_shroud.put((abs(X) > 4) & (abs(Y - middle - (Z - 52) * 0.5) < 2) & (Z > 46) & (Z < 57), 0)
    short_shroud.paint((abs(X) > 7) & (abs(Y - middle - 2.6 - (Z - 52) * 0.5) < 0.6) & (Z > 46) & (Z < 57), GOLD)
short_shroud.put((Y > 115) & (Z < 38) & (Y + (38 - Z) > 121), 0)

long_pipe = Part("long_pipe", "barrel", BARREL, muzzle=(0, 226, 52))
long_pipe.put(tube(3.2, (114, 226), 52), PART).put(tube(4.2, (130, 137), 52), PART)
long_pipe.paint((abs(X) > 2.4) & (Y > 190) & (Y < 214) & (abs(Z - 52) < 0.6), GROOVE)
long_pipe.put(tube(4.2, (216, 226), 52), PART)
for i in range(3):                                                    # lugs for something on the muzzle
    a = np.radians(90 + 120 * i)
    long_pipe.put(tube(1.6, (218, 222), 52 + 4.2 * np.sin(a), 4.2 * np.cos(a)), STEEL)
long_pipe.put(tube(1.2, (222, 227), 52), 0).put(tube(1.2, (221, 222), 52), GROOVE)

stub_pipe = Part("stub_pipe", "barrel", BARREL, muzzle=(0, 139, 52))
stub_pipe.put(tube(3.4, (112, 139), 52), GOLD)
turn = np.arctan2(Z - 52, X + 0.0)
stub_pipe.paint((Y > 122) & (Y < 134) & (np.sin(4 * (turn + Y * 0.22)) > 0.45), GOLD_DARK)    # twisted flutes
stub_pipe.paint((Y > 122) & (Y < 134) & (np.sin(4 * (turn + Y * 0.22)) < -0.75), GOLD_LIGHT)
stub_pipe.put(tube(4.4, (134, 139), 52), GOLD).paint((Y > 134) & (Y < 135) | (Y > 138), GOLD_LIGHT)
stub_pipe.put(tube(1.3, (135, 140), 52), 0).put(tube(1.3, (134, 135), 52), GROOVE)

hush_can = Part("hush_can", "muzzle", (0, 222, 52), exit=(0, 292, 52))
hush_can.put(tube(7.2, (214, 290), 52), PART).put(tube(6.2, (212, 292), 52), POLY_DARK)
hush_can.put(tube(4.4, (212, 227), 52), 0).paint((Y > 214) & (Y < 224) & (np.sin(9 * turn) > 0.2), GROOVE)
for y in range(232, 284, 9):
    hush_can.paint((Y > y) & (Y < y + 1.1), GROOVE)
hush_can.paint((Y > 226) & (Y < 229), TAN).put(tube(1.6, (286, 293), 52), 0).put(tube(1.6, (285, 286), 52), GROOVE)
hush_can.paint((Y > 262) & (Y < 266) & (abs(X) > 5.5) & (Z > 50) & (Z < 54), STEEL)

cheeky_stock = Part("cheeky_stock", "stock", STOCK)
cheeky_stock.put(box(7, (-3, 0), (38, 60)), PART).put(box(5, (-10, -3), (40, 58)), PART)
cheeky_stock.put(box(6, (-9, -4), (45, 53)), STEEL)
cheeky_stock.put(box(4, (-92, -10), (43, 55)), TAN).put(box(3, (-92, -10), (55, 56)), TAN)
cheeky_stock.put((abs(X) < 4) & (Y > -92) & (Y < -46) & (Z < 44) & (Z > 8) & (Z > 43 + (Y + 46) * 0.76), TAN)
cheeky_stock.put((abs(X) < 5) & (Y > -84) & (Y < -58) & (Z < 41) & (Z > 16) & (Z > 48 + (Y + 46) * 0.76), 0)
cheeky_stock.put(box(5, (-76, -30), (56, 65)), RUBBER).put(box(4, (-78, -28), (57, 66)), RUBBER)      # for the cheek
cheeky_stock.put((abs(X) > 3.9) & (Z > 63.9) & (Y < -28), 0)
for y in (-68, -40):
    cheeky_stock.put(box(1.6, (y - 2, y + 2), (52, 57)), STEEL)
cheeky_stock.put(cross(3, (-6, 6), -54, 49), PART).paint(cross(1.2, (-6, 6), -54, 49) & (abs(X) > 5), STEEL)
cheeky_stock.put(box(5, (-97, -92), (4, 57)), RUBBER).paint(box(5, (-97, -92), (4, 57)) & (((Z - 0.5) % 4) < 1), GROOVE)
cheeky_stock.paint((abs(X) > 3) & (abs(X) < 4) & (Z > 48) & (Z < 50) & (Y < -14) & (Y > -46), TAN_DARK)
cheeky_stock.paint((abs(X) > 3) & (Z > 53) & (Z < 54), TAN_LIGHT)

trombone_stock = Part("trombone_stock", "stock", STOCK)
trombone_stock.put(box(7, (-6, 0), (38, 60)), BRONZE).put((abs(X) > 6) & (Z > 58) & (Y < 0), 0)
trombone_stock.paint((Z > 55) & (Z < 56), BRONZE_LIGHT).paint((abs(X) < 3) & (Z > 44) & (Z < 54) & (Y < -5), GROOVE)
for x in (-9.5, 9.5):                                                 # two rods, pushed all the way in
    trombone_stock.put(tube(1.9, (-34, 46), 50.5, x), STEEL)
    trombone_stock.put(tube(2.6, (-6, 0), 50.5, x), PART).put(tube(2.6, (30, 36), 50.5, x), PART)
    trombone_stock.paint(tube(2, (6, 28), 50.5, x) & every(6, 2), GROOVE)
back = np.round(2.6 * ((Z - 38) / 20) ** 2)                           # hollow, for a shoulder
trombone_stock.put((abs(X) < 11.4) & (Y > -40 - back + 2.6) & (Y < -34) & (Z > 46) & (Z < 55), PART)
trombone_stock.put((abs(X) < 5) & (Y > -41 - back + 2.6) & (Y < -34) & (Z > 14) & (Z < 60), PART)
trombone_stock.put((abs(X) < 2.6) & (Y < -34) & (Y > -46) & (Z > 22) & (Z < 44), 0)
trombone_stock.paint((Y < -38 - back + 2.6) & (((Z - 0.5) % 3) < 1), RUBBER_LIGHT)
trombone_stock.paint((abs(X) > 10) & (Y < -34) & (Z > 49) & (Z < 52), GOLD)

hoagie_grip = Part("hoagie_grip", "grip", GRIP)
skinny_grip = Part("skinny_grip", "grip", GRIP)
for z in range(-8, 31):
    t = (z + 8) / 38
    back, front = round(2 + 12 * t), round(22 + 10 * t)
    if z >= 26:
        back -= z - 25
    if z >= 19:
        front = max(front, 32)
    row = (Z > z) & (Z < z + 1)
    fingers = 1.6 * np.cos((z - 14.5) / 9 * 2 * np.pi) if -7 < z < 18 else 0
    swell = 6 if -4 < z < 20 else 5
    hoagie_grip.put((abs(X) < 5) & (Y > back - 1) & (Y < front + round(fingers)) & row, RUBBER)
    hoagie_grip.put((abs(X) < swell + (1 if 2 < z < 14 else 0)) & (Y > back + 2) & (Y < front - 4) & row, RUBBER)
    skinny_grip.put((abs(X) < 4) & (Y > back + 1) & (Y < front - (1 if z < 18 else 0)) & row, BRONZE)
    skinny_grip.put((abs(X) < 5) & (Y > back + 4) & (Y < front - 5) & row, POLY_DARK)
grain = ((X - 0.5) + (Y - 0.5) * 2 + (Z - 0.5) * 3) % 5 < 1
hoagie_grip.paint((Z > -5) & (Z < 20) & grain, RUBBER_LIGHT).paint((Z < -6), PART)
check = ((Y - Z) % 4 < 1) | ((Y + Z) % 4 < 1)
skinny_grip.paint((abs(X) > 4) & check & (Z > -4) & (Z < 22), GOLD_DARK).paint((Z < -6), GOLD)

timmy_trigger = Part("timmy_trigger", "trigger", TRIGGER)
timmy_trigger.put(box(2, (43, 46), (21, 30)), RED).paint((Y > 45), RED_LIGHT).put(box(2, (41, 45), (28, 30)), RED_DARK)
timmy_trigger.put(box(2, (45, 47), (21, 22)), RED_LIGHT).put(box(2.5, (43, 45), (24, 25)) & (abs(X) < 1), GOLD)

# Two pads with a gap between them, and the block that the bolt pushes above.
dtt = Part("dtt", "trigger", TRIGGER)
dtt.put(box(2, (40, 46), (28, 30)), STEEL).put(box(2, (43, 45), (21, 30)), GOLD_DARK)
dtt.put(box(2, (45, 47), (21, 24)), GOLD).put(box(2, (45, 47), (25, 28)), GOLD)
dtt.paint((Y > 46) & (Z < 28), GOLD_LIGHT).paint((Y < 41), GROOVE)

big_mouth_funnel = Part("big_mouth_funnel", "well", WELL)
for z in range(9, 19):
    out = round((19 - z) * 0.42)
    row = (Z > z) & (Z < z + 1)
    big_mouth_funnel.put((abs(X) < 8 + out) & (Y > 55 - out) & (Y < 90 + out) & row, BRONZE)
    big_mouth_funnel.put((abs(X) < 6 + out) & (Y > 57 - out) & (Y < 88 + out) & row, 0)
big_mouth_funnel.paint((Z < 10), GOLD).paint((Z > 17), BRONZE_LIGHT)
for y in (62, 72, 82):
    big_mouth_funnel.paint((abs(X) > 7) & (Y > y) & (Y < y + 2) & (Z > 11) & (Z < 16), BRONZE_DARK)

slanted_foregrip = Part("slanted_foregrip", "under", (0, 142, 36))
slanted_foregrip.put(box(5, (124, 160), (33, 38)), POLY)
slanted_foregrip.put((abs(X) < 4) & (Y > 124) & (Y < 156) & (Z < 34) & (Z > 34 - (Y - 122) * 0.62) & (Z > 34 - (160 - Y) * 2.6), TAN)
slanted_foregrip.paint((abs(X) > 3) & ((Y + Z * 1.6) % 5 < 1.4) & (Z < 31), TAN_DARK).paint((Z > 32) & (Z < 33), GROOVE)
slanted_foregrip.put(box(4, (124, 160), (36, 38)), 0)
slanted_foregrip.put(cross(1.6, (-6, 6), 130, 35.5), STEEL).put(cross(1.6, (-6, 6), 154, 35.5), STEEL)

finger_stop = Part("finger_stop", "under", (0, 109, 36))
finger_stop.put(box(5, (102, 117), (34, 38)), BRONZE).put(box(4, (102, 117), (36, 38)), 0)
finger_stop.put((abs(X) < 3) & (Y > 106) & (Y < 117) & (Z < 35) & (Z > 24) & (Y - 106 > (34 - Z) * 0.75), BRONZE)
finger_stop.paint((abs(X) > 2) & ((Z - 0.5) % 3 < 1) & (Z < 33), BRONZE_DARK).put(cross(1.3, (-6, 6), 105, 35.5), GOLD)

shurfire_torch = Part("shurfire_torch", "left", (-8, 144, 51))
shurfire_torch.put(block((-11, -8), (134, 156), (47, 55)), POLY).put(block((-9, -7), (136, 154), (48.9, 53)), PART)
shurfire_torch.put(tube(4.2, (120, 164), 51, -15), PART).put(tube(5.7, (156, 172), 51, -15), PART)
shurfire_torch.paint(tube(6, (156, 172), 51, -15) & every(4, 1), GROOVE).paint(tube(5, (124, 134), 51, -15) & every(2, 1), GROOVE)
shurfire_torch.put(tube(4.6, (170, 173), 51, -15), 0).put(tube(4.6, (169, 170), 51, -15), LENS).put(tube(1.7, (169, 170.6), 51, -15), LENS_DARK)
shurfire_torch.put(tube(3.2, (117, 120), 51, -15), RUBBER_LIGHT)

lazer_box = Part("lazer_box", "right", (8, 112, 51))
lazer_box.put(block((8, 16), (102, 122), (46, 57)), BRONZE).paint((Z > 55) | (Z < 47) | (X > 15) & (Y > 121), BRONZE_LIGHT)
lazer_box.paint((X > 15) & (Y > 105) & (Y < 113) & (Z > 49) & (Z < 54), WHITE).paint((X > 15) & (Y > 107) & (Y < 111) & (Z > 51) & (Z < 52), RED)
lazer_box.put(tube(2.4, (122, 124), 53, 12), PART).put(tube(1.3, (122.9, 124), 53, 12), GREEN).put(tube(1.5, (121, 124), 48.5, 12), LENS_DARK)
lazer_box.put(((X - 12) ** 2 + (Y - 107) ** 2 < 6) & (Z > 57) & (Z < 58), RED)

eyeotek_holo = Part("eyeotek_holo", "sight", SIGHT, aim=(0, 34, 84))
eyeotek_holo.put(box(6, (18, 58), (63, 66)), PART).put(box(4, (18, 58), (62, 65)), 0)
eyeotek_holo.put(box(9, (18, 58), (66, 73)), POLY).put((abs(X) > 8) & ((Z < 67) | (Y < 19) | (Y > 57)), 0)
eyeotek_holo.put(block((-12, -9), (44, 58), (66, 74)), POLY).put(cross(3.4, (-13, -9), 51, 70), PART)                # the battery
eyeotek_holo.paint((X < -12) & (abs(Y - 51) < 2) & (Z > 69) & (Z < 71), GROOVE)
hood = (abs(X) < 10) & (Y > 34) & (Y < 57) & (Z > 72) & (Z < 97) & (abs(X) + (Z - 72) * 0.3 < 15.5)
eyeotek_holo.put(hood, POLY).put((abs(X) < 7) & (Y > 33) & (Y < 58) & (Z > 75) & (Z < 94) & (abs(X) + (Z - 75) * 0.3 < 11), 0)
eyeotek_holo.put((abs(X) > 7) & (Y > 38) & (Y < 53) & (Z > 78) & (Z < 90) & (abs(X) < 11), 0)                       # open at the sides
eyeotek_holo.put((abs(X) > 7) & (abs(X) < 8) & (Y > 38) & (Y < 53) & (Z > 78) & (Z < 90), PART)
eyeotek_holo.put((abs(X) < 7) & (Y > 52) & (Y < 53) & (Z > 75) & (Z < 94) & (abs(X) + (Z - 75) * 0.3 < 11), GLASS)
eyeotek_holo.paint((Y > 35) & (Y < 36) & (Z > 95), EDGE).paint((abs(X) > 8) & (Z > 68) & (Z < 69), EDGE)
for x in (-5, 2):                                                     # two buttons that look back at one
    eyeotek_holo.put(block((x, x + 3), (17, 18), (68, 71)), STEEL)
eyeotek_holo.put(cross(3, (6, 11), 28, 66), STEEL).paint(cross(1.2, (10, 11), 28, 66), GROOVE)

maelstrom_sparq = Part("maelstrom_sparq", "sight", SIGHT, aim=(0, 38, 84))
maelstrom_sparq.put(box(6, (28, 50), (63, 67)), PART).put(box(4, (28, 50), (62, 65)), 0)
maelstrom_sparq.put(box(4, (30, 48), (67, 76)), POLY)                                                                    # the riser
maelstrom_sparq.put((abs(X) < 5) & (abs(Y - 39) + abs(Z - 71) < 4.5), 0)
maelstrom_sparq.put(tube(9, (24, 56), 84), POLY).put(tube(9.6, (24, 29), 84), PART).put(tube(9.6, (50, 56), 84), PART)
maelstrom_sparq.paint(tube(10, (50, 56), 84) & (np.sin(10 * np.arctan2(Z - 84, X + 0.0)) > 0.4), GROOVE)
maelstrom_sparq.paint(tube(10, (29, 30), 84) | tube(10, (49, 50), 84), RED)
maelstrom_sparq.put(tube(7.2, (20, 60), 84), 0).put(tube(7.2, (47, 48), 84), GLASS)
maelstrom_sparq.put(((X) ** 2 + (Y - 39) ** 2 < 16) & (Z > 92) & (Z < 96), PART).put(cross(4, (8, 13), 39, 84), PART)
maelstrom_sparq.paint(((X) ** 2 + (Y - 39) ** 2 < 5) & (Z > 95), GOLD).paint(cross(2, (12, 13), 39, 84), GOLD)
maelstrom_sparq.put(cross(2, (5, 9), 33, 66), STEEL)

maelstrom_venim = Part("maelstrom_venim", "sight", SIGHT, aim=(0, 40, 77))
maelstrom_venim.put(box(7, (26, 47), (65, 69)), POLY).put(box(6, (24, 28), (65, 71)), PART)
hood = (abs(X) < 7.5) & (Y > 37) & (Y < 43) & (Z > 68) & (Z < 85) & (abs(X) + (Z - 78) * 0.7 < 10.5)
maelstrom_venim.put(hood, POLY).put((abs(X) < 5.5) & (Y > 36) & (Y < 44) & (Z > 71) & (Z < 83) & (abs(X) + (Z - 78) * 0.7 < 8.5), 0)
maelstrom_venim.put((abs(X) < 5.5) & (Y > 41) & (Y < 42) & (Z > 71) & (Z < 83) & (abs(X) + (Z - 78) * 0.7 < 8.5), GLASS)
maelstrom_venim.paint((Y > 37) & (Y < 38) & (Z > 83), EDGE).paint((abs(X) > 6) & (Z > 66) & (Z < 67), RED)
maelstrom_venim.put(block((-1, 1), (28, 31), (69, 70)), STEEL).put(cross(1.2, (7, 8), 33, 67), STEEL)

maelstrom_hughie = Part("maelstrom_hughie", "sight", SIGHT, aim=(0, 36, 84))
maelstrom_hughie.put(box(6, (20, 56), (63, 66)), PART).put(box(4, (20, 56), (62, 65)), 0)
maelstrom_hughie.put(box(9, (20, 56), (66, 74)), POLY).put((abs(X) > 7) & (Y < 23) & (Z > 66), 0)
hood = (abs(X) < 11) & (Y > 30) & (Y < 57) & (Z > 73) & (Z < 97) & (abs(X) + (Z - 88) * 0.8 < 13)
maelstrom_hughie.put(hood, POLY).put((abs(X) < 7.5) & (Y > 29) & (Y < 58) & (Z > 76) & (Z < 92), 0)
maelstrom_hughie.put((abs(X) < 7.5) & (Y > 50) & (Y < 51) & (Z > 76) & (Z < 92), GLASS)
maelstrom_hughie.paint((abs(X) > 9) & (Y > 34) & (Y < 53) & ((Y + Z) % 6 < 2) & (Z > 78) & (Z < 90), GROOVE)                # ribs
maelstrom_hughie.paint((Y > 30) & (Y < 31) & (Z > 92), EDGE).paint((Z > 94) & (abs(X) < 3) & (Y > 38) & (Y < 48), RED)
maelstrom_hughie.put(cross(3.2, (9, 14), 30, 70), PART).paint(cross(1.4, (13, 14), 30, 70), GOLD)                           # the battery
for y in (22, 26):
    maelstrom_hughie.put(block((-3, 3), (y, y + 2), (74, 75)), RUBBER_LIGHT)

maelstrom_hit_eagle = Part("maelstrom_hit_eagle", "sight", SIGHT, aim=(0, 12, 86))
for y in (28, 62):                                                    # rings on one mount
    maelstrom_hit_eagle.put(block((-7, 7), (y, y + 9), (72, 95)) & ((X ** 2 + (Z - 86) ** 2) < 90), PART)
    maelstrom_hit_eagle.put(cross(1.3, (6, 9), y + 4.5, 86), STEEL)
maelstrom_hit_eagle.put(box(6, (24, 76), (63, 67)), PART).put(box(4, (24, 76), (62, 65)), 0)
maelstrom_hit_eagle.put(box(5, (27, 72), (67, 76)), PART).put((abs(X) < 6) & (Y > 40) & (Y < 60) & (Z > 67) & (Z < 76), 0)
maelstrom_hit_eagle.put(tube(6, (8, 106), 86), POLY).put(tube(8.6, (0, 20), 86), POLY).put(tube(9, (0, 4), 86), RUBBER)
maelstrom_hit_eagle.put(tube(7.4, (92, 107), 86), POLY).put(tube(8.4, (20, 27), 86), RUBBER_LIGHT)                         # the zoom ring
maelstrom_hit_eagle.paint(tube(9, (20, 27), 86) & (np.sin(12 * np.arctan2(Z - 86, X + 0.0)) > 0.3), GROOVE)
maelstrom_hit_eagle.put(block((-15, -7), (21, 25), (84, 88)), PART).paint((X < -13) & (Z > 80), RED)                        # its lever
maelstrom_hit_eagle.put((X ** 2 + (Y - 50) ** 2 < 34) & (Z > 86) & (Z < 98), PART).paint((X ** 2 + (Y - 50) ** 2 > 22) & (Z > 94), EDGE)
maelstrom_hit_eagle.put(cross(5, (6, 13), 50, 86), PART).put(cross(4.4, (-12, -5), 50, 86), PART)
maelstrom_hit_eagle.paint(cross(1.4, (12, 13), 50, 86), GOLD).paint((X ** 2 + (Y - 50) ** 2 < 3) & (Z > 97), GOLD)
maelstrom_hit_eagle.put(tube(6.6, (104, 107), 86), 0).put(tube(6.6, (103, 104), 86), LENS_DARK)
maelstrom_hit_eagle.put(tube(7, (-1, 3), 86), 0).put(tube(7, (2, 3), 86), GROOVE)

PARTS = [long_shroud, short_shroud, long_pipe, stub_pipe, hush_can, cheeky_stock, trombone_stock, hoagie_grip, skinny_grip,
         timmy_trigger, dtt, big_mouth_funnel, slanted_foregrip, finger_stop, shurfire_torch, lazer_box, eyeotek_holo, maelstrom_sparq,
         maelstrom_venim, maelstrom_hughie, maelstrom_hit_eagle]

if __name__ == "__main__":
    for part in PARTS:
        print(*part.save(sys.argv[1]))
