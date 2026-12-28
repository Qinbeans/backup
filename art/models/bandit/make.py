"""make.py PACK: a bandit, and the hats, vests and backpack one can wear and the wrench, as models with joints and clips.

Everything is in voxels of 3 cm, x to his right, y ahead, z up, with z 0 under his soles.
A part is a function of a place, so it can be round, worn and dirty without a list of boxes."""
import json
import struct
import sys
from pathlib import Path

import numpy as np

rng = np.random.default_rng(7)
PALETTE = {}


def ink(r, g, b):
    return PALETTE.setdefault((r, g, b), len(PALETTE) + 1)


SUIT = [ink(62, 70, 66), ink(54, 62, 58), ink(70, 76, 70)]         # oily overalls
GRIME = [ink(38, 40, 36), ink(46, 42, 34)]
BOOT = [ink(30, 28, 26), ink(38, 34, 30)]
SOLE = ink(18, 17, 16)
GLOVE = [ink(96, 74, 44), ink(82, 62, 38)]
SKIN = [ink(146, 142, 126), ink(132, 130, 114)]                     # pale, and long out of the sun
RUBBER = [ink(26, 28, 28), ink(34, 36, 35)]
GLASS = [ink(206, 178, 84), ink(244, 220, 130)]                     # the eyes of the mask catch the lamps
CAN = [ink(104, 108, 96), ink(84, 88, 80)]
HAT = [ink(196, 136, 30), ink(178, 120, 26), ink(212, 154, 42)]
SCRAPE = ink(116, 92, 52)
VEST = [ink(158, 74, 30), ink(142, 64, 28), ink(170, 84, 36)]
STRIPE = ink(196, 190, 150)
STRAP = ink(40, 38, 34)
PAD = [ink(66, 60, 52), ink(54, 50, 44), ink(78, 70, 58)]
STEEL = [ink(118, 120, 120), ink(96, 98, 100), ink(140, 142, 140)]
RUST = ink(120, 66, 36)
BLOOD = ink(92, 22, 18)
CANVAS = [ink(94, 92, 62), ink(82, 80, 54), ink(106, 102, 70)]
ROLL = [ink(70, 62, 48), ink(80, 72, 56)]


def pick(shades):
    return shades[rng.integers(len(shades))]


class Part:
    def __init__(self, name, low, high, joint, parent=None, points=None):
        self.name, self.low, self.high = name, np.array(low), np.array(high)
        self.joint, self.parent, self.points = np.array(joint, float), parent, points or {}
        self.cells = np.zeros(self.high - self.low, int)

    def fill(self, what):
        """what(x, y, z) in the whole gives a colour, 0 for nothing, or None to leave it."""
        for i in np.ndindex(*self.cells.shape):
            color = what(*(self.low + i))
            if color is not None:
                self.cells[i] = color
        return self


def rounded(x, y, cx, cy, rx, ry, p=3.0):
    """Between a circle and a box."""
    return abs((x + 0.5 - cx) / rx) ** p + abs((y + 0.5 - cy) / ry) ** p <= 1


def worn(x, y, z, clean, dirty, share):
    return pick(dirty) if rng.random() < share else pick(clean)


def leg(side):
    c = 3.6 * side
    def thigh(x, y, z):
        r = 3.1 + (z - 15) * 0.05
        return worn(x, y, z, SUIT, GRIME, 0.18 if z < 19 else 0.06) if rounded(x, y, c, 0, r, r + 0.4) else 0
    def shin(x, y, z):
        if z < 7:                                                     # the boot, with a toe
            front = 5.6 if z < 4 else 3.4
            inside = abs(x + 0.5 - c) <= 3.0 and -3.4 <= y + 0.5 <= front
            return (SOLE if z == 0 else pick(BOOT)) if inside else 0
        if 10 <= z < 14 and abs(x + 0.5 - c) <= 2.4 and 2 <= y < (4 if 11 <= z < 13 else 3):
            return pick(PAD)                                          # so that one sees where the knee is
        r = 2.7 + (z - 7) * 0.03
        if z == 12 and rounded(x, y, c, 0, r + 0.3, r + 0.3):
            return STRAP
        return worn(x, y, z, SUIT, GRIME, 0.24) if rounded(x, y, c, 0, r, r) else 0
    n = "right" if side > 0 else "left"
    lo, hi = int(np.floor(c - 4)), int(np.ceil(c + 4))
    return [Part(f"leg_{n}", (lo, -4, 14), (hi, 4, 29), (round(c), 0, 28), "torso").fill(thigh),
            Part(f"shin_{n}", (lo, -4, 0), (hi, 6, 15), (round(c), 0, 14), f"leg_{n}").fill(shin)]


WRIST = 27


def with_hands(parts, left):
    """The gloves become parts of their own, which turn at the wrist. The game shows its own hands
    instead of them, the left one in the pose with the name that its point has."""
    out = []
    for part in parts:
        out.append(part)
        if not part.name.startswith("forearm"):
            continue
        side = part.name.split("_")[1]
        x = int(part.joint[0])
        points = part.points or {left: (x, 0, WRIST)}
        own = Part(f"hand_{side}", part.low, (part.high[0], part.high[1], WRIST), (x, 0, WRIST), part.name, points)
        own.cells[:] = part.cells[:, :, :WRIST - part.low[2]]
        part.cells = part.cells[:, :, WRIST - part.low[2]:]
        part.low = np.array([*part.low[:2], WRIST])
        part.points = {}
        out.append(own)
    return out


def arm(side):
    c = 9.5 * side
    def upper(x, y, z):
        return worn(x, y, z, SUIT, GRIME, 0.06) if rounded(x, y, c, 0, 2.5, 2.7) else 0
    def fore(x, y, z):
        if z < 27:                                                    # the glove
            return pick(GLOVE) if abs(x + 0.5 - c) <= 2.1 and -2.4 <= y + 0.5 <= 2.4 else 0
        return worn(x, y, z, SUIT, GRIME, 0.18) if rounded(x, y, c, 0, 2.2, 2.3) else 0
    n = "right" if side > 0 else "left"
    lo, hi = int(np.floor(c - 3)), int(np.ceil(c + 3))
    hand = {"hand": (round(c), 0, 24)} if side > 0 else {}
    return [Part(f"arm_{n}", (lo, -3, 35), (hi, 3, 49), (round(c), 0, 47), "torso").fill(upper),
            Part(f"forearm_{n}", (lo, -3, 22), (hi, 3, 36), (round(c), 0, 35), f"arm_{n}", hand).fill(fore)]


def torso(x, y, z):
    wide = 6.3 + max(0, z - 34) * 0.10 - max(0, z - 46) * 0.9
    if not rounded(x, y, 0, 0, wide, 4.0):
        return 0
    if z in (29, 30):
        return STEEL[0] if abs(x + 0.5) < 1.5 and y > 0 else STRAP   # the belt
    if rng.random() < 0.02 and y > 0:
        return BLOOD
    return worn(x, y, z, SUIT, GRIME, 0.08)


def vest(x, y, z):
    wide = 7.3 + max(0, z - 34) * 0.10 - max(0, z - 46) * 0.8
    shell = rounded(x, y, 0, 0, wide, 5.0) and not rounded(x, y, 0, 0, wide - 1.1, 3.9)
    if not shell or (abs(x + 0.5) > 5.6 and z > 40):                  # room for the arms
        return 0
    if abs(x + 0.5) < 1 and y > 0:
        return STRAP
    if z in (36, 37, 42) or (z > 42 and abs(abs(x + 0.5) - 4) < 1):
        return STRIPE if rng.random() < 0.85 else pick(GRIME)
    return worn(x, y, z, VEST, GRIME, 0.12)


def head(x, y, z):
    if z < 50:
        return pick(SKIN) if rounded(x, y, 0, -0.4, 2.2, 2.2, 2) else 0
    if not rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
        # the mask's two cans and what one breathes through
        for cx in (-2.6, 2.6):
            if 4 <= y < 6 and 50 <= z < 53 and abs(x + 0.5 - cx) <= 1.6:
                return pick(CAN)
        return pick(RUBBER) if 3 <= y < 5 and 50 <= z < 54 and abs(x + 0.5) <= 1.5 else 0
    if y >= 1 and z < 58:                                             # the mask over the face
        if y >= 3 and 54 <= z < 57 and 0.9 < abs(x + 0.5) < 3.2:
            return GLASS[1] if z == 56 else GLASS[0]
        return pick(RUBBER)
    if z in (54, 55):
        return STRAP
    return pick(SKIN)


def hard_hat(x, y, z):
    r = 4.9 - max(0, z - 59) * 0.75
    dome = rounded(x, y, 0, 0, r, r + 0.4, 2.3) and z >= 58
    brim = z == 57 and (rounded(x, y, 0, 0.3, 5.4, 6.2, 2.2))
    inside = z < 60 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6)
    if inside or not (dome or brim):
        return 0
    if abs(x + 0.5) < 1 and z >= 60:
        return HAT[2]                                                 # the ridge
    return SCRAPE if rng.random() < 0.10 else pick(HAT)


def helmet(x, y, z):
    """An old steel one: round, down to the ears, with a lip."""
    drab = [ink(74, 84, 52), ink(66, 76, 46), ink(82, 92, 58)]
    side = abs(x + 0.5)
    r = 5.3 - max(0, z - 59) ** 2 * 0.28
    lip = z == 55 and rounded(x, y, 0, 0, 5.8, 6.0, 2) and not rounded(x, y, 0, 0, 4.4, 4.6, 2)
    low = 57 if y > 2 else 55                                         # higher over the eyes
    dome = z >= low and rounded(x, y, 0, 0, r, r + 0.3, 2)
    if rounded(x, y, 0, 0, 3.8, 4.1, 2.6) and z < 60 or not (dome or lip and y <= 2):
        return 0
    return SCRAPE if rng.random() < 0.05 else pick(drab)


def padded_jacket(x, y, z):
    """Quilted and thick, with a collar that stands up. The sleeves are cut off."""
    cloth = [ink(104, 78, 50), ink(92, 68, 44), ink(114, 86, 56)]
    stitch = ink(58, 42, 30)
    side = abs(x + 0.5)
    wide = 7.6 + max(0, z - 34) * 0.08 - max(0, z - 46) * 0.8
    shell = rounded(x, y, 0, 0, wide, 5.4) and not rounded(x, y, 0, 0, wide - 1.6, 3.9)
    if z >= 48:                                                       # the collar, open in front
        ring = rounded(x, y, 0, 0, 4.2, 4.6, 2.4) and not rounded(x, y, 0, 0, 2.8, 3.0, 2.4)
        return pick(cloth) if ring and z < 51 and not (y > 1 and side < 2) else 0
    if not shell or (side > 5.8 and z > 40):
        return 0
    if side < 0.6 and y > 0:
        return stitch                                                 # the opening
    if z % 4 == 0 or (side % 4 > 3 and y > 0):
        return stitch
    return worn(x, y, z, cloth, GRIME, 0.08)


def soft_vest(x, y, z):
    """Thin and blue, close to the body, with wide straps that close it."""
    cloth = [ink(76, 104, 156), ink(68, 94, 142), ink(86, 114, 166)]
    tab = ink(30, 36, 52)
    edge = ink(146, 164, 196)
    side = abs(x + 0.5)
    wide = 7.0 + max(0, z - 34) * 0.10 - max(0, z - 45) * 0.8
    if 46 <= z < 49 and 2.6 < side < 5 and -5 <= y < 5 and not (z < 48 and abs(y + 0.5) < 4):
        return tab                                                    # over the shoulders
    if not 33 <= z < 46 or not rounded(x, y, 0, 0, wide, 5.0) or rounded(x, y, 0, 0, wide - 1.1, 3.9):
        return 0
    if side > 5.4 and z > 41:
        return 0
    if z in (35, 36, 39) and (side > 3.2 or y < 0):
        return tab
    if z in (33, 45):
        return edge
    if y > 0 and 41 <= z < 44 and side < 3:
        return edge if z == 43 else pick(cloth)                       # the flap of a pocket
    return pick(cloth)


def backpack(x, y, z):
    """On his back, over the overalls, with a roll on top."""
    if z >= 46:
        return pick(ROLL) if rounded(y, z, -6.6, 47.6, 1.9, 1.9, 2) and abs(x + 0.5) < 6 else 0
    if not (rounded(x, z, 0, 38, 5.6, 8.2, 4) and -9 <= y < -4):
        return 0
    if y == -9 and 32 <= z < 38 and abs(x + 0.5) < 3.4:
        return pick(CANVAS[1:])                                       # a pocket
    if abs(abs(x + 0.5) - 3) < 0.6 and y <= -8:
        return STRAP
    return worn(x, y, z, CANVAS, GRIME, 0.12)


def wrench(x, y, z):
    """Held in the fist, pointing ahead: a pipe wrench as long as his forearm."""
    cx = 9
    if abs(x + 0.5 - cx - 0.5) > 1:
        return 0
    if -4 <= y < 13 and 23 <= z < 25:
        return RUST if rng.random() < 0.25 else pick(STEEL[:2])
    if 13 <= y < 19 and 22 <= z < 28:                                 # the jaws, open upwards
        return 0 if 15 <= y < 17 and z >= 25 else (BLOOD if z > 25 and rng.random() < 0.5 else pick(STEEL))
    return 0


parts = [
    Part("torso", (-9, -4, 28), (9, 4, 50), (0, 0, 28), points={"feet": (0, 0, 0)}).fill(torso),
    Part("vest", (-9, -5, 31), (9, 5, 49), (0, 0, 31), "torso").fill(vest),
    Part("head", (-4, -4, 48), (4, 6, 60), (0, 0, 49), "torso").fill(head),
    Part("hard_hat", (-6, -6, 57), (6, 7, 64), (0, 0, 57), "head").fill(hard_hat),
    *arm(-1), *arm(1),
    Part("wrench", (8, -4, 22), (11, 19, 28), (9, 0, 24), "forearm_right").fill(wrench),
    Part("backpack", (-6, -9, 29), (6, -4, 50), (0, -4, 30), "torso").fill(backpack),
    *leg(-1), *leg(1),
    # Added later, and filled last, so that the dirt on the others stays where it was.
    Part("helmet", (-6, -6, 50), (6, 7, 64), (0, 0, 57), "head").fill(helmet),
    Part("padded_jacket", (-9, -6, 31), (9, 6, 51), (0, 0, 31), "torso").fill(padded_jacket),
    Part("soft_vest", (-9, -5, 31), (9, 5, 49), (0, 0, 31), "torso").fill(soft_vest),
]
parts = with_hands(parts, "loose")


def vox(path, models):
    chunk = lambda name, body: name + struct.pack("<II", len(body), 0) + body
    body = b""
    for cells in models:
        at = np.argwhere(cells)
        body += chunk(b"SIZE", struct.pack("<III", *cells.shape))
        body += chunk(b"XYZI", struct.pack("<I", len(at)) + b"".join(bytes([*map(int, a), int(cells[tuple(a)])]) for a in at))
    colors = b"".join(bytes([*c, 255]) for c in PALETTE).ljust(1024, b"\0")
    body += chunk(b"RGBA", colors)
    path.write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)


def rig(parts):
    lows = {p.name: p.low for p in parts}
    out = []
    for i, p in enumerate(parts):
        parent = lows[p.parent] if p.parent else np.zeros(3)
        one = {"name": p.name, "model": f"bandit.vox#{i}", "joint": (p.joint - p.low).tolist(), "attach": (p.joint - parent).tolist()}
        if p.parent:
            one["parent"] = p.parent
        if p.points:
            one["points"] = {n: (np.array(at) - p.low).tolist() for n, at in p.points.items()}
        out.append(one)
    return out


# Clips. x swings a limb ahead (more) or back, y tips to a side, z turns. Moves are in voxels.
REST = {"arm_left": (0, 6, 0), "arm_right": (0, -6, 0), "forearm_left": (14, 0, 0), "forearm_right": (24, 0, 0)}


def clip(seconds, tracks, moves=None, loop=False):
    names = {**{n: [(0, v)] for n, v in REST.items()}, **tracks}
    moves = moves or {}
    out = []
    for name in sorted(set(names) | set(moves)):
        track = {"part": name, "keys": [[round(t * seconds, 4), list(v)] for t, v in names.get(name, [(0, (0, 0, 0))])]}
        if name in moves:
            track["moves"] = [[round(t * seconds, 4), list(v)] for t, v in moves[name]]
        out.append(track)
    return {"duration": seconds, "loop": loop, "tracks": out}


# Walking and running. The feet are placed first, and the legs follow from them, so that no
# foot slides: while it carries him, a foot goes back exactly as fast as he goes ahead.
POSES = 12                                                            # the game shows no more
BONE = 14.0                                                           # thigh, and shin with the boot
TOE, HEEL = 5.6, 3.4


def smooth(t):
    return t * t * (3 - 2 * t)


def foot(at, cycle, carries, ahead, lift, kick):
    """Where the sole is at a part of the cycle: ahead of the hip, and off the floor."""
    goes = cycle * carries                                            # how far it goes back on the floor
    if at < carries:
        return ahead - at * cycle, 0.0, True
    t = (at - carries) / (1 - carries)
    back, slope = ahead - goes, -cycle * (1 - carries)                # leaves and lands at the floor's speed
    h = ((2 * t**3 - 3 * t**2 + 1) * back + (t**3 - 2 * t**2 + t) * slope
         + (-2 * t**3 + 3 * t**2) * ahead + (t**3 - t**2) * slope)
    return h, lift * np.sin(np.pi * t) ** 1.2 + kick * np.sin(np.pi * min(1, t * 1.7)) ** 2, False


def legs(hip, y, z, carries):
    """How far thigh and shin are swung ahead, for a sole at y and z. The sole tips with the
    shin, so a heel or toe may be what stands on the floor."""
    up = z
    for _ in range(30):
        high = hip - up
        far = min(np.hypot(y, high), 2 * BONE - 0.01)
        knee = np.arccos(far / (2 * BONE))
        way = np.arctan2(y, high)
        thigh, shin = way + knee, way - knee
        under = max(TOE * np.sin(-shin), HEEL * np.sin(shin), 0.0)
        up += 0.5 * ((z + under if carries else max(z, under + 0.6)) - up)
    return np.degrees(thigh), np.degrees(shin)


def gait(metres, carries, ahead, lift, kick, hip, bounce, peak, lean, sway, turn, arms):
    """metres: how far two steps go. carries: how much of the time a foot is on the floor.
    hip, bounce, peak: how high he is, how much that changes, and when he is highest."""
    cycle = metres / 0.03
    tracks = {n: [] for n in ("leg_left", "leg_right", "shin_left", "shin_right", "arm_left", "arm_right",
                              "forearm_left", "forearm_right", "torso", "head")}
    moves = []
    for i in range(POSES + 1):
        at = i / POSES
        high = hip + bounce * np.cos(4 * np.pi * (at - peak))
        mid = 2 * np.pi * (at - carries / 2)                          # 0 when he stands on the left foot
        side, roll, yaw = -sway * np.cos(mid), -1.2 * sway * np.cos(mid), turn * np.cos(2 * np.pi * at)
        for name, own in (("left", at), ("right", (at + 0.5) % 1)):
            y, z, on = foot(own % 1, cycle, carries, ahead, lift, kick)
            thigh, shin = legs(high, y, z, on)
            tracks[f"leg_{name}"].append((at, (thigh - lean, -roll, 0)))    # the body leans, not the leg
            tracks[f"shin_{name}"].append((at, (shin - thigh, 0, 0)))
        swing = -np.cos(2 * np.pi * (at - 0.04))                      # each arm goes with the other leg
        for name, way, out in (("left", swing, 1), ("right", -swing, -1)):
            mean, most, elbow, more, off = arms[name]
            tracks[f"arm_{name}"].append((at, (mean + most * way, out * off, 0)))
            tracks[f"forearm_{name}"].append((at, (elbow + more * way, 0, 0)))
        tracks["torso"].append((at, (lean, roll, yaw)))
        tracks["head"].append((at, (-lean * 0.9, -roll, -yaw)))       # he keeps his eyes on where he goes
        moves.append((at, (side, 0, high - 28)))
    return clip(1.0, tracks, {"torso": moves}, True)


walk = gait(1.10, 0.60, 11.5, 2.6, 1.0, 26.9, 0.45, 0.30, -5, 0.9, 3,
            {"left": (2, 15, 16, 8, 6), "right": (4, 9, 26, 5, 6)})
run = gait(1.70, 0.36, 8.5, 5.0, 8.0, 25.6, 1.3, 0.43, -15, 0.5, 6,
           {"left": (8, 38, 74, 16, 9), "right": (34, 24, 76, 12, 10)})
stand = clip(3.2, {
    "leg_left": [(0, (9, 3, 0)), (0.5, (7, 4, 0)), (1, (9, 3, 0))], "leg_right": [(0, (3, -4, 0)), (0.5, (5, -3, 0)), (1, (3, -4, 0))],
    "shin_left": [(0, (-18, 0, 0)), (0.5, (-13, 0, 0)), (1, (-18, 0, 0))], "shin_right": [(0, (-7, 0, 0)), (0.5, (-12, 0, 0)), (1, (-7, 0, 0))],
    "torso": [(0, (-5, 0, 0)), (0.4, (-2, 0, 0)), (0.6, (-2, 0, 0)), (1, (-5, 0, 0))],
    "head": [(0, (-6, 7, 0)), (0.35, (-4, 7, 14)), (0.5, (-4, 4, 14)), (0.8, (-6, -4, -12)), (1, (-6, 7, 0))],
    "arm_left": [(0, (2, 5, 0)), (0.4, (-2, 8, 0)), (0.6, (-2, 8, 0)), (1, (2, 5, 0))],
    "arm_right": [(0, (2, -5, 0)), (0.4, (-2, -8, 0)), (0.6, (-2, -8, 0)), (1, (2, -5, 0))],
}, None, True)
startled = clip(0.5, {
    "torso": [(0, (-3, 0, 0)), (0.3, (9, 0, 0)), (1, (-8, 0, 0))],
    "head": [(0, (-5, 0, 0)), (0.3, (14, 0, 0)), (1, (6, 0, 0))],
    "arm_left": [(0, (0, 6, 0)), (0.3, (18, 14, 0)), (1, (22, 8, 0))],
    "arm_right": [(0, (0, -6, 0)), (0.3, (24, -14, 0)), (1, (56, -8, 0))],
    "forearm_right": [(0, (24, 0, 0)), (1, (52, 0, 0))],
    "leg_left": [(0, (9, 3, 0)), (0.3, (26, 4, 0)), (1, (22, 2, 0))], "leg_right": [(0, (3, -4, 0)), (1, (-8, -3, 0))],
    "shin_left": [(0, (-18, 0, 0)), (0.3, (-40, 0, 0)), (1, (-26, 0, 0))], "shin_right": [(0, (-7, 0, 0)), (1, (-22, 0, 0))],
}, {"torso": [(0, (0, 0, 0)), (0.3, (0, -1, -1.4)), (1, (0, 0, -1))]})
wind_up = clip(0.65, {
    "torso": [(0, (-10, 0, 0)), (0.55, (12, 0, -26)), (1, (14, 0, -30))],
    "head": [(0, (8, 0, 0)), (0.55, (-6, 0, 24)), (1, (-6, 0, 28))],
    "arm_right": [(0, (56, -10, 0)), (0.55, (164, -14, 0)), (1, (176, -16, 0))],
    "forearm_right": [(0, (52, 0, 0)), (0.55, (44, 0, 0)), (1, (58, 0, 0))],
    "arm_left": [(0, (22, 10, 0)), (0.55, (52, 14, 0)), (1, (58, 14, 0))],
    "leg_left": [(0, (10, 0, 0)), (1, (20, 0, 0))], "leg_right": [(0, (-10, 0, 0)), (1, (-18, 0, 0))],
    "shin_right": [(0, (-4, 0, 0)), (1, (-14, 0, 0))],
}, {"torso": [(0, (0, 0, 0)), (1, (0, -1, -1))]})
swing = clip(0.75, {
    "torso": [(0, (14, 0, -30)), (0.12, (-30, 0, 24)), (0.4, (-34, 0, 28)), (1, (-10, 0, 0))],
    "head": [(0, (-6, 0, 28)), (0.12, (20, 0, -18)), (0.4, (22, 0, -18)), (1, (8, 0, 0))],
    "arm_right": [(0, (176, -16, 0)), (0.12, (38, 12, 0)), (0.4, (20, 16, 0)), (1, (56, -10, 0))],
    "forearm_right": [(0, (58, 0, 0)), (0.12, (8, 0, 0)), (0.4, (12, 0, 0)), (1, (52, 0, 0))],
    "arm_left": [(0, (58, 14, 0)), (0.12, (-20, 20, 0)), (0.4, (-24, 18, 0)), (1, (22, 10, 0))],
    "leg_left": [(0, (20, 0, 0)), (0.12, (34, 0, 0)), (1, (10, 0, 0))], "leg_right": [(0, (-18, 0, 0)), (0.12, (-24, 0, 0)), (1, (-10, 0, 0))],
    "shin_left": [(0, (0, 0, 0)), (0.12, (-28, 0, 0)), (1, (-4, 0, 0))], "shin_right": [(0, (-14, 0, 0)), (1, (-4, 0, 0))],
}, {"torso": [(0, (0, -1, -1)), (0.12, (0, 3, -3)), (0.4, (0, 3, -3)), (1, (0, 0, 0))]})
# With a pistol in his right hand.
aim = clip(0.7, {
    "torso": [(0, (-10, 0, 0)), (0.3, (-2, 0, 14)), (1, (0, 0, 16))],
    "head": [(0, (8, 0, 0)), (0.3, (0, -4, -14)), (1, (0, -6, -16))],
    "arm_right": [(0, (56, -10, 0)), (0.3, (92, 0, 0)), (0.45, (86, 4, -6)), (1, (88, 4, -6))],
    "forearm_right": [(0, (52, 0, 0)), (0.3, (14, 0, 0)), (0.45, (0, 0, 0)), (1, (0, 0, 0))],
    "arm_left": [(0, (22, 10, 0)), (0.4, (4, 14, 0)), (1, (0, 16, 0))],
    "leg_left": [(0, (18, 0, 0)), (0.4, (30, 6, 0)), (1, (30, 6, 0))], "leg_right": [(0, (-6, 0, 0)), (0.4, (-4, -8, 0)), (1, (-4, -8, 0))],
    "shin_left": [(0, (-20, 0, 0)), (0.4, (-34, 0, 0)), (1, (-34, 0, 0))], "shin_right": [(0, (-20, 0, 0)), (0.4, (-30, 0, 0)), (1, (-30, 0, 0))],
}, {"torso": [(0, (0, 0, -1)), (0.4, (0, 0, -2)), (1, (0, 0, -2))]})
shoot = clip(0.8, {
    "torso": [(0, (6, 0, 20)), (0.2, (0, 0, 16)), (0.7, (0, 0, 16)), (1, (-8, 0, 0))],
    "head": [(0, (-4, -6, -18)), (0.2, (0, -6, -16)), (0.7, (0, -6, -16)), (1, (6, 0, 0))],
    "arm_right": [(0, (101, 4, -6)), (0.2, (88, 4, -6)), (0.7, (86, 4, -6)), (1, (58, -8, 0))],
    "forearm_right": [(0, (5, 0, 0)), (0.2, (0, 0, 0)), (0.7, (0, 0, 0)), (1, (48, 0, 0))],
    "arm_left": [(0, (0, 18, 0)), (1, (14, 12, 0))],
    "leg_left": [(0, (32, 6, 0)), (0.2, (30, 6, 0)), (0.7, (30, 6, 0)), (1, (18, 0, 0))], "leg_right": [(0, (-6, -8, 0)), (0.7, (-4, -8, 0)), (1, (-6, 0, 0))],
    "shin_left": [(0, (-32, 0, 0)), (0.7, (-34, 0, 0)), (1, (-20, 0, 0))], "shin_right": [(0, (-34, 0, 0)), (0.7, (-30, 0, 0)), (1, (-20, 0, 0))],
}, {"torso": [(0, (0, -1, -2)), (0.2, (0, 0, -2)), (0.7, (0, 0, -2)), (1, (0, 0, -1))]})
hurt = clip(0.14, {
    "torso": [(0, (10, 0, 12)), (1, (0, 0, 0))], "head": [(0, (-14, 0, 8)), (1, (0, 0, 0))],
    "arm_left": [(0, (24, 22, 0)), (1, (0, 6, 0))], "arm_right": [(0, (30, -20, 0)), (1, (20, -6, 0))],
    "leg_left": [(0, (22, 4, 0)), (1, (9, 3, 0))], "shin_left": [(0, (-40, 0, 0)), (1, (-18, 0, 0))],
    "leg_right": [(0, (10, -4, 0)), (1, (3, -4, 0))], "shin_right": [(0, (-30, 0, 0)), (1, (-8, 0, 0))],
})
# Knees first, then on his back: what is on him can be seen and taken.
die = clip(1.1, {
    "torso": [(0, (6, 0, 0)), (0.22, (-14, 4, 0)), (0.48, (-6, 6, 0)), (0.78, (78, 4, 6)), (0.86, (84, 3, 7)), (1, (88, 3, 8))],
    "head": [(0, (10, 0, 0)), (0.25, (-26, 0, 8)), (0.78, (-10, 0, 14)), (0.9, (6, 0, 30)), (1, (2, 0, 34))],
    "arm_left": [(0, (24, 20, 0)), (0.4, (10, 14, 0)), (0.78, (60, 50, 0)), (1, (0, 74, 0))],
    "forearm_left": [(0, (14, 0, 0)), (1, (8, 0, 0))],
    "arm_right": [(0, (40, -16, 0)), (0.4, (6, -12, 0)), (0.78, (70, -44, 0)), (1, (0, -58, 0))],
    "forearm_right": [(0, (24, 0, 0)), (1, (6, 0, 0))],
    "leg_left": [(0, (0, 0, 0)), (0.3, (62, 0, 0)), (0.48, (34, 0, 0)), (0.78, (-6, 8, 0)), (1, (2, 10, 0))],
    "leg_right": [(0, (0, 0, 0)), (0.3, (50, 0, 0)), (0.48, (24, 0, 0)), (0.78, (22, -6, 0)), (1, (26, -8, 0))],
    "shin_left": [(0, (0, 0, 0)), (0.3, (-104, 0, 0)), (0.48, (-112, 0, 0)), (0.78, (-34, 0, 0)), (1, (-4, 0, 0))],
    "shin_right": [(0, (0, 0, 0)), (0.3, (-96, 0, 0)), (0.48, (-110, 0, 0)), (0.78, (-70, 0, 0)), (1, (-52, 0, 0))],
}, {"torso": [(0, (0, 0, 0)), (0.3, (0, 1, -12)), (0.48, (0, 0, -14)), (0.78, (0, -2, -22)), (0.84, (0, -2, -21)), (0.9, (0, -2, -23.5)), (1, (0, -2, -23.5))]})

if __name__ == "__main__":
    pack = Path(sys.argv[1])
    out = pack / "npcs/bandit"
    out.mkdir(parents=True, exist_ok=True)
    vox(out / "bandit.vox", [p.cells for p in parts])
    clips = dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=wind_up, swing=swing, aim=aim, shoot=shoot, hurt=hurt, die=die)
    whole = {"name": "Bandit", "parts": rig(parts), "clips": clips}
    (out / "bandit.rig.json").write_text(json.dumps(whole, default=float))
    for name in ("helmet", "hard_hat", "vest", "padded_jacket", "soft_vest", "backpack", "wrench"):
        part = next(p for p in parts if p.name == name)
        folder = pack / "items" / name
        folder.mkdir(parents=True, exist_ok=True)
        # The stash shows things from the right, and these are only something from the front.
        cells = np.rot90(part.cells, -1) if name in ("padded_jacket", "soft_vest") else part.cells
        vox(folder / f"{name}.vox", [cells])
        (folder / f"{name}.points.json").write_text(json.dumps({"size": list(cells.shape), "points": {}}))
    print({p.name: int((p.cells > 0).sum()) for p in parts}, len(PALETTE), "colours")
