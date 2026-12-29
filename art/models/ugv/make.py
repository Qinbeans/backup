"""make.py PACK: the UGVs, small unmanned ground vehicles on tracks that somebody built in the works out of what was there.
Saw: a bare frame with a disc on an arm. Ram: a closed box with a steel head in front. Mast: a flat deck, a lamp up high
and a fork with two prongs.

Voxels of 2 cm, x to the right, y ahead, z up. The parts are made as in ../bandit/make.py. Of each track there are three
pictures, `track_left_0` to `_2`, a third of a link apart: the game shows one after another."""
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import ConvexHull

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing

if len(sys.argv) < 3:                                                 # each of them has colours of its own
    import subprocess
    for kind in ("saw", "ram", "mast"):
        subprocess.run([sys.executable, __file__, sys.argv[1], kind], check=True)
    sys.exit()
KIND = sys.argv[2]
NAME = f"ugv_{KIND}"
b = posing.bandit(41)
ink, pick, rounded, Part = b.ink, b.pick, b.rounded, b.Part
rnd = lambda: b.rng.random()
IRON = [ink(92, 88, 82), ink(82, 78, 74), ink(100, 96, 90)]
RUST = [ink(124, 72, 42), ink(106, 60, 36)]
SHEET = [ink(108, 112, 88), ink(98, 102, 80), ink(116, 120, 96)]
PRIMER = [ink(146, 66, 46), ink(132, 58, 42)]
GREY = [ink(118, 122, 124), ink(108, 112, 114), ink(126, 130, 132)]
DARK = [ink(34, 34, 36), ink(42, 42, 44)]
LINK = [ink(74, 72, 70), ink(66, 64, 62), ink(82, 78, 74)]
LUG = [ink(108, 102, 94), ink(98, 92, 84)]
GAP = ink(22, 21, 20)
MUD = [ink(86, 74, 54), ink(76, 64, 46)]
CASE = [ink(48, 54, 66), ink(56, 62, 74)]
LABEL = ink(186, 180, 156)
RED, BLUE, YELLOW, BLACK = ink(168, 44, 34), ink(48, 82, 146), ink(206, 162, 40), ink(26, 26, 26)
STEEL = [ink(164, 166, 164), ink(148, 150, 150), ink(178, 180, 178)]
COPPER = [ink(178, 104, 56), ink(160, 90, 48)]
GLASS, SHINE = ink(22, 34, 50), ink(110, 150, 180)
LAMP, HOT = ink(150, 142, 112), ink(178, 170, 138)                    # glass; the game puts a light there while it is on
hazard = lambda n: YELLOW if n % 6 < 3 else BLACK


# The track goes around these: y, z and radius. The ends are higher than the wheels it stands on.
SHAPE = {"saw": [(19, 8.5, 4.5), (-19, 8, 4), (12, 4.5, 3.5), (-13, 4.5, 3.5)],
         "ram": [(20, 9, 5), (-20, 9, 5), (12, 4.5, 3.5), (-13, 4.5, 3.5)],
         "mast": [(20, 6, 5), (-20, 6, 5)]}[KIND]
ROAD = {"saw": [(12, 4.5, 3), (4, 4.5, 3), (-5, 4.5, 3), (-13, 4.5, 3)], "ram": [(12, 4.5, 3), (4, 4.5, 3), (-5, 4.5, 3), (-13, 4.5, 3)],
        "mast": [(8, 4, 2.6), (0, 4, 2.6), (-8, 4, 2.6)]}[KIND]
a = np.linspace(0, 2 * np.pi, 240, endpoint=False)
dots = np.concatenate([np.c_[y + r * np.cos(a), z + r * np.sin(a)] for y, z, r in SHAPE])
ring = dots[ConvexHull(dots).vertices]
ring = np.concatenate([ring, ring[:1]])
steps = np.r_[0, np.cumsum(np.hypot(*np.diff(ring, axis=0).T))]
s = np.linspace(0, steps[-1], 900, endpoint=False)
line = np.c_[np.interp(s, steps, ring[:, 0]), np.interp(s, steps, ring[:, 1])]
out = np.c_[np.gradient(line[:, 1]), -np.gradient(line[:, 0])]
out /= np.linalg.norm(out, axis=1)[:, None]
PITCH = steps[-1] / round(steps[-1] / 4.5)                            # two links while a pattern goes by
MID, HALF = 11, 3


def track(way, phase):
    def what(x, y, z):
        off = (x + 0.5) * way - MID                                   # to the outer side
        if abs(off) > HALF:
            return 0
        at = np.array((y + 0.5, z + 0.5))
        near = np.argmin(((line - at) ** 2).sum(1))
        deep = (at - line[near]) @ out[near]
        # It goes back below, so the pattern does as well.
        part = ((s[near] + phase * PITCH / 3) / PITCH) % 1
        if deep > 0:
            return pick(LUG) if deep <= 1.05 and part < 0.36 else 0
        if deep > -1.9:
            if part > 0.86 and abs(off) > 1:
                return GAP
            return pick(MUD) if rnd() < 0.12 else pick(LINK)
        if off < 0:
            return pick(DARK) if deep > -3 else 0
        for i, (cy, cz, r) in enumerate([*ROAD, *((y, z, r - 1.9) for y, z, r in SHAPE[:2])]):
            u, v = at - (cy, cz)
            far, turn = np.hypot(u, v), (np.degrees(np.arctan2(v, u)) + 40 * phase) % 120
            if far <= r:
                if far > r - 1:
                    return pick(LUG)
                return pick(STEEL) if far < 1 else (pick(PRIMER) if turn < 50 else BLACK) if off < 2 else 0
        return (pick(IRON) if off < 1.5 else 0) if 4 <= z < 6 and abs(y) < 18 else GAP if off < 1 else 0
    return what


def tracks():
    out = []
    for side, way in (("left", -1), ("right", 1)):
        low = (-14 if way < 0 else 8, -26, 0)
        out += [Part(f"track_{side}_{k}", low, (low[0] + 6, 27, 17), (low[0] + 3, 0, 5), "hull").fill(track(way, k)) for k in range(3)]
    return out


def split(what, low, high):
    """Two of one: what is in this box, and the rest."""
    inside = lambda x, y, z: all(l <= v < h for v, l, h in zip((x, y, z), low, high))
    return (lambda x, y, z: what(x, y, z) if inside(x, y, z) else 0), (lambda x, y, z: 0 if inside(x, y, z) else what(x, y, z))


def tin_camera(cy, cz):
    """A box with a hood and one eye of glass, on a short post."""
    def what(x, y, z):
        side = abs(x + 0.5)
        if z < cz - 4:
            return pick(STEEL) if side < 1 and abs(y + 0.5 - cy) < 1 else 0
        if z == cz + 3:
            return pick(PRIMER) if side < 4 and cy - 5 <= y < cy + 6 else 0
        if side > 3 or not cy - 4 <= y < cy + 4:
            return 0
        if y >= cy + 2:
            own = rounded(x, z, 0, cz - 0.5, 1.8, 1.8, 2)
            return (SHINE if (x, z) == (-1, cz) else GLASS) if own and y == cy + 2 else 0 if own else pick(DARK) if y == cy + 3 and rounded(x, z, 0, cz - 0.5, 2.8, 2.8, 2) else pick(SHEET) if y == cy + 2 else 0
        return pick(SHEET)
    return what


def lamp(cx, cy, cz, r):
    def what(x, y, z):
        far = np.hypot(x + 0.5 - cx, z + 0.5 - cz)
        if far > r or not cy - 3 <= y <= cy:
            return 0
        return (HOT if far < r - 2.2 else LAMP) if y == cy - 1 and far < r - 0.9 else 0 if y == cy and far < r - 0.9 else pick(DARK)
    return what


def saw():
    def hull(x, y, z):
        side = abs(x + 0.5)
        lit = lamp(-4.5, 20, 13, 2.9)(x, y, z)
        if lit:
            return lit
        if side < 8 and z in (6, 7) and y in (-13, -12, 11, 12):
            return pick(STEEL)
        if 6 <= side < 8 and 9 <= abs(y) < 19 and z in (14, 15):
            return hazard(y + z)
        if 6 <= side < 8 and -19 <= y < 19 and z in (7, 8, 14, 15):   # two ladders of angle iron
            return pick(RUST) if rnd() < 0.35 else pick(IRON)
        if 6 <= side < 8 and 8 < z < 14 and y in (-19, -18, -7, 5, 17, 18):
            return pick(RUST) if rnd() < 0.35 else pick(IRON)
        if side < 6 and y in (17, 18) and (8 < z < 16) or side < 6 and y in (-19, -18) and z in (13, 14, 15):
            return hazard(x + z)                                      # so that nobody in the works falls over it
        if side < 6 and y in (-19, -18, 17, 18) and z in (7, 8):
            return pick(IRON)
        if side < 6 and -18 <= y < 17 and z == 6:
            return pick(IRON) if (x + y) % 3 else 0
        if -6 <= x < 4 and -16 <= y < -4 and 7 <= z < 17:             # the battery out of a car
            return pick(MUD) if y in (-11, -10) else LABEL if y == -5 and 10 <= z < 14 and side < 3 else pick(CASE)
        if z in (17, 18) and -8 <= y < -6 and side in (3.5, 2.5):
            return RED if x > 0 else BLUE
        if rounded(x, z, 0, 10.5, 3.6, 3.6, 2) and -2 <= y < 8:       # the motor
            return pick(COPPER) if y in (1, 2, 3, 4) else pick(GREY)
        if z == 9 and side < 6 and 9 <= y < 15:                       # a board with its lights
            return RED if (x, y) == (3, 11) else YELLOW if (x, y) == (3, 13) else ink(46, 92, 60)
        path = 17 - abs(y - 1) // 3
        if x in (3, 4) and -8 <= y < 12 and z == path:
            return RED
        if x in (-4, -3) and -8 <= y < 12 and z == path:
            return BLUE
        return 0

    def arm(x, y, z):
        if x in (2, 3) and 13 <= y < 31 and z in (14, 15, 16):
            return pick(PRIMER) if y < 27 else pick(IRON)
        if 4 <= x < 9 and 22 <= y < 31 and rounded(x, z, 6.5, 15, 2.6, 2.6, 2.5):
            return YELLOW if y < 28 else pick(DARK)
        return 0

    def guard(x, y, z):                                               # over the half of the disc that is behind
        return hazard(y + z) if x != 0 and rounded(y, z, 30, 15, 8, 8, 2) and z > 17 and y < 31 else 0

    def disc(x, y, z):
        far, turn = np.hypot(y + 0.5 - 30, z + 0.5 - 15), np.degrees(np.arctan2(z - 14.5, y - 29.5)) % 360
        if far > 7.6 or (far > 6.4 and turn % 45 < 20):
            return 0
        return pick(DARK) if far < 1.6 else STEEL[1] if turn < 40 or 180 < turn < 220 else pick(STEEL)
    low, high = (-6, -16, 7), (4, -4, 19)
    battery, rest = split(hull, low, high)
    return [Part("hull", (-8, -20, 5), (8, 22, 20), (0, 0, 9), points={"feet": (0, 0, 0), "smoke": (0, -8, 17), "lamp": (-4.5, 20, 13)}).fill(rest),
            Part("battery", low, high, (0, -10, 7), "hull").fill(battery),
            Part("camera", (-4, 3, 12), (4, 15, 25), (0, 9, 14), "hull").fill(tin_camera(9, 21)),
            Part("arm", (2, 13, 12), (9, 31, 18), (3, 14, 15), "hull").fill(arm),
            Part("guard", (-1, 22, 18), (2, 31, 24), (0, 30, 18), "arm").fill(guard),
            Part("disc", (0, 22, 7), (1, 38, 23), (0.5, 30, 15), "arm").fill(disc)]


def ram():
    def hull(x, y, z):
        side = abs(x + 0.5)
        roof = 23 - max(0, y - 6) * 0.75 - max(0, -15 - y) * 1.2      # sloped plates in front and behind
        wide = 14 if z >= 17 else 8
        if z >= 17:
            wide -= (z - 17) * 0.8
        lit = lamp(6.5, 17, 20, 3.2)(x, y, z)
        if lit:
            return lit
        if side > wide or not -22 <= y < 20 or z >= roof or z < 5:
            return 0
        skin = z + 1.6 >= roof or side > wide - 1.2 or y in (-22, 19) or z in (5, 17)
        if not skin:
            return 0
        if y > 6 and z + 1.6 >= roof and z > 16 and side < 5 and 11 <= y < 13:
            return SHINE if x == 1 else GLASS                         # a slit, with the camera behind it
        if (y in (-8, 6) or side < 0.6) and z > 16:
            return pick(IRON)                                         # seams
        if (y % 5 == 2 and side > wide - 1.2 and z in (18, 21)):
            return pick(STEEL)
        if z > 17 and -20 <= y < -10 and side < 5 and y % 2:
            return pick(DARK)                                         # vents
        if -7 <= y < 0 and z > 16 and x > 1:
            return pick(PRIMER)                                       # a plate off something else
        return pick(RUST) if rnd() < 0.06 else pick(SHEET)

    def head(x, y, z):
        side = abs(x + 0.5)
        if y < 26:
            return pick(STEEL) if 18 <= y and 3 <= side < 5 and 8 <= z < 10 else 0   # two rods
        if y < 29:
            return (hazard(x + z) if y == 28 and z < 15 else pick(IRON)) if side < 13 - max(0, z - 13) and 3 <= z < 16 else 0
        if y < 34:                                                    # blunt teeth, off a digger
            tooth = (x + 14) % 7
            return pick(STEEL) if side < 13 and 1 <= tooth < 5 and abs(z + 0.5 - 7) < 3.4 - (y - 29) * 0.5 else 0
        return 0

    def stub(x, y, z):
        return pick(DARK) if z < 26 else IRON[0] if z < 50 else RED

    def which(x, y, z):
        """The plate in front, the vents behind, and the eye on top are hit for themselves."""
        if z >= 16 and 10 <= y and -6 <= x < 11:
            return "camera"
        return "front" if y >= 8 else "vents" if y < -10 and z >= 17 else "hull"
    of = lambda name: lambda x, y, z: hull(x, y, z) if which(x, y, z) == name else 0
    return [Part("hull", (-14, -22, 5), (14, 8, 24), (0, 0, 9), points={"feet": (0, 0, 0), "smoke": (0, -12, 23)}).fill(of("hull")),
            Part("front", (-14, 8, 5), (14, 20, 23), (0, 8, 9), "hull").fill(of("front")),
            Part("vents", (-13, -22, 17), (13, -10, 24), (0, -10, 17), "hull").fill(of("vents")),
            Part("camera", (-6, 10, 16), (11, 20, 24), (2, 10, 17), "hull", points={"lamp": (6.5, 17, 20)}).fill(of("camera")),
            Part("arm", (0, 14, 3), (14, 35, 17), (0, 14, 9), "hull").fill(head),
            Part("arm_beside", (-14, 14, 3), (0, 35, 17), (0, 14, 9), "arm").fill(head),
            Part("antenna", (-9, -14, 22), (-8, -13, 53), (-8.5, -13.5, 22), "hull").fill(stub)]


def mast():
    def hull(x, y, z):
        side = abs(x + 0.5)
        if side > 8 or not -20 <= y < 19:
            return 0
        if 5 <= z < 11:
            if y in (-20, 18):
                return hazard(x + z) if z > 7 else pick(GREY)
            return pick(GREY) if z == 10 or side > 7 else pick(DARK)
        if z == 11 and side < 7 and (y in (-18, 16) or abs(side - 6.5) < 0.6):
            return pick(IRON)
        if -17 <= y < -5 and -7 <= x < 5 and 11 <= z < 19:               # an old ammunition box with the battery
            return LABEL if y == -6 and z in (14, 15) and side < 4 and x % 3 else pick(DARK) if z == 17 else pick(SHEET)
        if 2 <= y < 11 and side < 4.5 and 11 <= z < 16:               # a coil, for what the arm does
            return pick(COPPER) if y % 2 and rounded(x, z, 0, 13, 3.8, 2.8, 2.4) else pick(DARK) if y in (2, 10) else 0
        return 0

    def pole(x, y, z):
        side = abs(x + 0.5)
        if z < 40:
            if side < 1 and -4 <= y < -2:
                return pick(STEEL) if z % 9 else pick(DARK)
            return (RED if z % 2 else BLACK) if (x, y) == (1, -4) else 0
        return 0

    def top(x, y, z):
        lit = lamp(-3.5, 4, 43, 4.4)(x, y, z)
        if lit:
            return lit
        if 1 <= x < 7 and -4 <= y < 4 and 40 <= z < 46:
            own = rounded(x, z, 4, 43, 1.9, 1.9, 2)
            return (SHINE if (x, z) == (3, 43) else GLASS) if own and y == 3 else pick(SHEET)
        if z in (39, 46) and abs(x + 0.5) < 8 and -4 <= y < 5:
            return pick(IRON) if z == 39 else pick(PRIMER)
        return 0

    def arm(x, y, z):
        side = abs(x + 0.5)
        if side < 1.6 and 14 <= y < 28 and 11 <= z < 14:
            return pick(PRIMER) if y < 24 else pick(DARK)
        if side < 5 and 28 <= y < 30 and 11 <= z < 14:
            return BLACK
        if 3 <= side < 5 and 30 <= y < 39 and z in (12, 13):          # two prongs, with a coil behind each
            return pick(COPPER) if y < 34 else pick(STEEL)
        return SHINE if side < 3 and y in (37, 38) and z == 12 + (x % 2) else 0
    low, high = (-7, -17, 11), (5, -5, 19)
    battery, rest = split(hull, low, high)
    return [Part("hull", (-8, -20, 5), (8, 20, 16), (0, 0, 9), points={"feet": (0, 0, 0), "smoke": (0, -10, 19)}).fill(rest),
            Part("battery", low, high, (0, -10, 11), "hull").fill(battery),
            Part("mast", (-2, -5, 11), (3, -1, 40), (0, -3, 11), "hull").fill(pole),
            Part("camera", (-9, -5, 38), (8, 6, 48), (0, -3, 39), "mast", points={"lamp": (-3.5, 4, 43)}).fill(top),
            Part("arm", (-5, 14, 10), (6, 40, 15), (0, 15, 12), "hull").fill(lambda x, y, z: arm(x, y, z) if x < 5 else 0)]  # The right arm in the rules: not quite in the middle.


parts = [*{"saw": saw, "ram": ram, "mast": mast}[KIND](), *tracks()]
if KIND != "ram":
    x, y, z = {"saw": (-7, -18, 15), "mast": (6, -18, 11)}[KIND]
    parts.append(Part("antenna", (x, y, z), (x + 1, y + 1, z + 34), (x + 0.5, y + 0.5, z), "hull").fill(lambda x, y, k: RED if k > z + 31 else pick(DARK) if k < z + 3 else IRON[0]))
UP = {"saw": 16, "ram": 0, "mast": 18}[KIND]                          # how the arm is carried
HIGH = {"saw": 84, "ram": 0, "mast": 78}[KIND]                        # and before it strikes
BACK, OUT = (-6, 9) if KIND == "ram" else (0, 0)                      # a ram goes back and out instead


def still(v):
    return [(0, v)]


def clip(seconds, turns, arm=(), hull=(), loop=False):
    """arm, hull: how far each is ahead and up, at which part of the time."""
    names = {part.name for part in parts}
    moves = {"arm": [(t, (0, y, 0)) for t, y in arm] if KIND == "ram" else [], "hull": [(t, (0, y, z)) for t, y, z in hull]}
    return b.clip(seconds, {name: keys for name, keys in turns.items() if name in names}, {name: keys for name, keys in moves.items() if keys}, loop)


def spinning(seconds, times, slows=1.0):
    n = max(2, round(seconds * b.POSES))
    return [(i / n, (-360 * times * (1 - (1 - i / n) ** slows), 0, 0)) for i in range(n + 1)]


def drives(shakes, up, trails, out=0):
    """On its way: a frame that shakes, and an antenna that trails."""
    n = b.POSES
    beat = [float(np.sin(4 * np.pi * i / n)) for i in range(n + 1)]
    return clip(1.0, {
        "hull": [(i / n, (0.5 * shakes * v, 0.5 * shakes * beat[(i + 2) % n], 0)) for i, v in enumerate(beat)],
        "arm": [(i / n, (up + shakes * v, 0, 0)) for i, v in enumerate(beat)],
        "mast": [(i / n, (0.6 * shakes * v, 0, 0)) for i, v in enumerate(beat)],
        "antenna": [(i / n, (trails + 3 * shakes * v, 2 * shakes * beat[(i + 1) % n], 0)) for i, v in enumerate(beat)],
    }, [(0, out)], [(i / n, 0, 0.1 * shakes * abs(v)) for i, v in enumerate(beat)], True)


LOOKS = 24 if KIND == "ram" else 50
clips = dict(
    # Only the camera turns while it waits, from one side to the other, and stops there.
    stand=clip(8.0, {
        "camera": [(0, (0, 0, 0)), (0.10, (0, 0, LOOKS)), (0.44, (0, 0, LOOKS)), (0.62, (0, 0, -LOOKS)), (0.84, (0, 0, -LOOKS)), (0.94, (0, 0, 0)), (1, (0, 0, 0))],
        "arm": still((UP, 0, 0)), "antenna": [(0, (1, 0, 0)), (0.5, (-1, 1, 0)), (1, (1, 0, 0))]}, loop=True),
    walk=drives(1, UP, 4), run=drives(2, UP, 13),
    # The camera jerks round and up, and the frame settles as the motor takes hold.
    startled=clip(0.35, {
        "camera": [(0, (0, 0, 20)), (0.35, (0, 0, 0)), (0.6, (12, 0, 0)), (1, (8, 0, 0))], "arm": still((UP, 0, 0)),
        "hull": [(0, (0, 0, 0)), (0.6, (0, 0, 0)), (0.8, (3, 0, 0)), (1, (1, 0, 0))], "antenna": [(0, (0, 0, 0)), (0.7, (0, 0, 0)), (0.85, (-14, 0, 0)), (1, (8, 0, 0))]}),
    # It stops with its nose down, the arm goes up as far as it can, and what is on it begins to turn.
    wind_up=clip(0.7 if KIND == "ram" else 0.33, {
        "hull": [(0, (0, 0, 0)), (0.3, (-4, 0, 0)), (1, (4, 0, 0))], "arm": [(0, (UP, 0, 0)), (0.55, (HIGH, 0, 0)), (1, (HIGH, 0, 0))],
        "disc": spinning(0.33, 1.4, 0.7), "camera": still((6, 0, 0)), "antenna": [(0, (10, 0, 0)), (0.35, (-20, 0, 0)), (1, (12, 0, 0))],
    }, [(0, 0), (0.6, BACK), (1, BACK)], [(0, 0, 0), (0.6, BACK / 3, 0), (1, BACK / 2, 0)]),
    swing=clip(0.7, {
        "hull": [(0, (4, 0, 0)), (0.14, (-4, 0, 0)), (0.5, (-3, 1.5, 0)), (1, (0, 0, 0))],
        "arm": [(0, (HIGH, 0, 0)), (0.14, (-4 if HIGH else 0, 0, 0)), (0.24, (3 if HIGH else 0, 0, 0)), (0.45, (0, 0, 0)), (1, (UP, 0, 0))],
        "disc": spinning(0.7, 5, 1.8), "antenna": [(0, (12, 0, 0)), (0.14, (-24, 0, 0)), (0.4, (12, 0, 0)), (0.7, (-5, 0, 0)), (1, (3, 0, 0))],
    }, [(0, BACK), (0.12, OUT), (0.45, OUT), (1, 0)], [(0, BACK / 2, 0), (0.14, 5, 0), (0.5, 4, 0), (1, 0, 0)]),
    hurt=clip(0.14, {
        "hull": [(0, (6, 5, 6)), (1, (0, 0, 0))], "camera": [(0, (-12, 0, 20)), (1, (0, 0, 0))],
        "arm": [(0, (UP - 12 if HIGH else 0, 0, 0)), (1, (UP, 0, 0))], "antenna": [(0, (-26, 14, 0)), (1, (8, 0, 0))]}),
    # It rolls out. The frame sinks to a side, the arm falls down, and the camera hangs.
    die=clip(1.1, {
        "hull": [(0, (4, 3, 0)), (0.3, (-3, -4, 5)), (0.5, (2, 3, 8)), (0.7, (-2, 4, 8)), (1, (-2, 4, 8))],
        "arm": [(0, (UP, 0, 0)), (0.35, (UP + 6 if HIGH else 0, 0, 0)), (0.6, (-8 if HIGH else -5, 0, 0)), (1, (-8 if HIGH else -5, 0, 0))],
        "camera": [(0, (0, 0, 20)), (0.4, (6, 0, 26)), (0.75, (-16, 0, 30)), (1, (-14, 0, 30))] if KIND != "ram" else still((0, 0, 0)),
        "mast": [(0, (0, 0, 0)), (0.5, (-4, 6, 0)), (0.75, (-14, 20, 0)), (0.85, (-11, 16, 0)), (1, (-13, 18, 0))],
        "disc": spinning(1.1, 1.5, 2.5), "antenna": [(0, (0, 0, 0)), (0.3, (-26, 8, 0)), (0.5, (18, 20, 0)), (0.75, (-14, 30, 0)), (1, (-10, 32, 0))],
    }, [(0, 0), (1, 0)], [(0, 0, 0), (0.5, 3, 0), (1, 3.5, 0.4)]),
)
if KIND == "ram":
    # It backs into its own springs, head drawn in, and then comes. A wall leaves it shaking.
    clips |= dict(
        brace=clip(1.0, {"hull": [(0, (0, 0, 0)), (0.3, (6, 0, 0)), (0.5, (5, 1, 0)), (0.65, (6, -1, 0)), (0.8, (5, 1, 0)), (1, (7, 0, 0))],
                         "antenna": [(0, (0, 0, 0)), (0.3, (14, 0, 0)), (0.5, (-6, 6, 0)), (0.75, (8, -6, 0)), (1, (14, 0, 0))]},
                   [(0, 0), (0.4, BACK), (1, BACK)], [(0, 0, 0), (0.4, -4, 0), (1, -6, 0)]),
        charge=drives(3, 0, 26, OUT),
        dazed=clip(2.4, {"hull": [(0, (-8, 0, 0)), (0.08, (5, 3, 4)), (0.2, (-2, -2, 6)), (0.5, (0, 1, 5)), (0.55, (1, -1, 5)), (0.8, (0, 1, 3)), (1, (0, 0, 0))],
                         "antenna": [(0, (-40, 0, 0)), (0.08, (30, 10, 0)), (0.16, (-20, -10, 0)), (0.26, (12, 6, 0)), (0.4, (-5, 0, 0)), (1, (0, 0, 0))]},
                   [(0, BACK), (0.3, -2), (1, 0)], [(0, -4, 0), (0.1, -2, 0), (1, 0, 0)]),
    )
posing.save(b, Path(sys.argv[1]) / "npcs" / NAME, NAME, f"UGV {KIND}", parts, clips)
