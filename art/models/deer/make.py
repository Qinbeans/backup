"""make.py PACK [PICTURE]: a red deer, as they stand on the hills: a hind, and a stag with antlers
and a mane. Both are in the same file, and what only a stag has is a part of its own.

Joints come from ../posing.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from posing import Body, Limb, Tracks, angles, between, turned

b = posing.bandit(47)
ink, pick, rounded, Part = b.ink, b.pick, b.rounded, b.Part

COAT = [ink(128, 78, 44), ink(116, 70, 40), ink(138, 86, 50)]
BACK = [ink(92, 56, 34), ink(84, 52, 32)]                             # darker along the spine
BELLY = [ink(168, 134, 96), ink(156, 122, 86)]
RUMP = [ink(206, 184, 142), ink(194, 170, 128)]                       # what one sees of them running
MANE = [ink(78, 50, 34), ink(68, 44, 30), ink(90, 58, 38)]
LEGS = [ink(104, 72, 48), ink(96, 66, 44)]
MUZZLE = [ink(84, 62, 48), ink(74, 54, 42)]
NOSE = ink(24, 20, 20)
EYE = ink(14, 12, 12)
INNER = [ink(182, 150, 118), ink(170, 138, 108)]
HOOF = ink(30, 26, 24)
HORN = [ink(120, 94, 66), ink(106, 82, 58)]
TIP = ink(206, 190, 160)

JOINT = (0, 0, 32)
SHOULDER, HIP = (3.5, 11, 27), (3.5, -13, 29)
FRONT = ((3.5, 12, 0), (0, -1, 0.05))                                  # the wrist of a front leg bends back
HIND = ((3.5, -15, 0), (0, -1, 0.05))                                  # and so does the heel of a hind one


def trunk(x, y, z):
    side, along = abs(x + 0.5), y + 0.5
    if not -19 <= y < 17:
        return 0
    deep = 6.6 + 1.6 * np.exp(-((along - 9) / 7) ** 2) - (0.8 if -6 < along < 1 else 0) - max(0, -along - 15) * 0.7 - max(0, along - 13) * 0.8
    wide = 5.2 + 0.8 * np.exp(-((along - 5) / 9) ** 2) + 0.6 * np.exp(-((along + 12) / 4) ** 2) - max(0, -along - 15) * 0.6 - max(0, along - 13) * 0.6
    middle = 32 - 0.6 * np.exp(-((along - 8) / 6) ** 2)
    if (side / wide) ** 2.4 + abs((z + 0.5 - middle) / deep) ** 2.4 > 1:
        return 0
    if y < -15 and side < 4.4 and z > 26:
        return pick(RUMP)
    if z > middle + deep - 2.2 and side < 2.6:
        return pick(BACK)
    if z < middle - deep + 2.4:
        return pick(BELLY)
    return pick(COAT)


def neck(x, y, z):
    """From the shoulders up and ahead."""
    p = np.array((x + 0.5, y + 0.5, z + 0.5))
    a, c = np.array((0, 12, 34.0)), np.array((0, 22, 50.0))
    way = c - a
    part = np.clip((p - a) @ way / (way @ way), 0, 1)
    off = p - a - way * part
    r = 5.0 - 2.0 * part
    if (off[0] / (r * 0.8)) ** 2 + (np.hypot(off[1], off[2]) / r) ** 2 > 1:
        return 0
    return pick(BELLY) if off[1] > r * 0.55 else pick(BACK) if off[1] < -r * 0.7 else pick(COAT)


def mane(x, y, z):
    """Long hair at the throat of a stag."""
    p = np.array((x + 0.5, y + 0.5, z + 0.5))
    a, c = np.array((0, 14, 32.5)), np.array((0, 22.5, 46.0))
    way = c - a
    part = np.clip((p - a) @ way / (way @ way), 0, 1)
    off = p - a - way * part
    r = 6.2 - 2.4 * part
    if (off[0] / (r * 0.86)) ** 2 + (np.hypot(off[1], off[2]) / r) ** 2 > 1 or neck(x, y, z):
        return 0
    return pick(MANE) if off[1] > -r * 0.4 else 0


def head(x, y, z):
    side, along = abs(x + 0.5), y + 0.5
    if 18 <= y < 34:
        thin = np.clip((along - 25) / 8, 0, 1)
        wide, high, middle = 3.0 - 1.1 * thin, 3.3 - 1.4 * thin, 52.4 - 1.4 * thin
        if (side / wide) ** 2.4 + abs((z + 0.5 - middle) / high) ** 2.4 <= 1:
            if y >= 32:
                return NOSE
            if y in (24, 25) and z == 53 and side > 1.8:
                return EYE
            if y >= 29:
                return pick(MUZZLE)
            return pick(BELLY) if z + 0.5 < middle - high * 0.55 else pick(COAT)
    return 0


def ear(way):
    def what(x, y, z):
        out = (x + 0.5) * way - 2.4
        if not 0 <= out < 5.5 or not 19 <= y < 22:
            return 0
        high = 1.7 * np.sin(np.pi * np.clip((out + 1.0) / 6.8, 0, 1))
        middle = 55 + out * 0.45
        if abs(z + 0.5 - middle) > high:
            return 0
        return pick(INNER) if y == 21 and abs(z + 0.5 - middle) < high - 0.6 else pick(COAT)
    return what


def antlers(x, y, z):
    """Two beams that go up and back, with four tines each."""
    p = np.array((abs(x + 0.5), y + 0.5, z + 0.5))
    beam = [np.array(q, float) for q in ((1.4, 22, 55), (4.5, 17.5, 62), (8.5, 15, 69), (8.0, 17, 77))]
    tines = [((1.8, 21.6, 56), (3.2, 28, 60)), ((3.6, 19, 60), (5.0, 24.5, 65)), ((6.6, 16, 66), (8.4, 21.5, 71)), ((8.3, 16, 73), (11.5, 18, 78))]
    best = 9.0
    for i, (a, c) in enumerate([*zip(beam, beam[1:]), *tines]):
        a, c = np.array(a, float), np.array(c, float)
        way = c - a
        part = np.clip((p - a) @ way / (way @ way), 0, 1)
        off = np.linalg.norm(p - a - way * part) - (1.05 if i < 3 else 0.75)
        if off <= 0:
            return TIP if (i >= 3 or i == 2) and part > 0.8 else pick(HORN)
        best = min(best, off)
    return 0


def bone(name, a, c, thick, thin, parent, paint):
    a, c = np.array(a, float), np.array(c, float)
    way, long = c - a, np.linalg.norm(c - a)

    def what(x, y, z):
        p = np.array((x + 0.5, y + 0.5, z + 0.5))
        part = np.clip((p - a) @ way / long ** 2, 0, 1)
        r = thick + (thin - thick) * part
        return paint(part, z) if np.linalg.norm((p - a - way * part) * (1.15, 0.9, 1)) <= r else 0

    r = max(thick, thin) + 1
    low, high = np.floor(np.minimum(a, c) - r).astype(int), np.ceil(np.maximum(a, c) + r).astype(int)
    low[2] = max(low[2], 0)
    return Part(name, low, high, a, parent).fill(what)


def upper_coat(part, z):
    return pick(LEGS) if part > 0.75 else pick(COAT)


def lower_coat(part, z):
    return HOOF if z < 2 else pick(LEGS)


NAMES = [(end, side) for end in ("arm", "leg") for side in ("left", "right")]
LIMBS, limbs = {}, []
for end, side in NAMES:
    way = 1 if side == "right" else -1
    flip = np.array((way, 1, 1))
    begin = np.array(SHOULDER if end == "arm" else HIP, float) * flip
    rest, out = (np.array(v, float) * flip for v in (FRONT if end == "arm" else HIND))
    first, second = (13.6, 13.6) if end == "arm" else (14.4, 15.6)
    joint = rest + (0, 0, 0.0)
    far = joint - begin
    long = np.linalg.norm(far)
    along = (first ** 2 - second ** 2 + long ** 2) / (2 * long)
    far = far / long
    bend = posing.unit(out - far * (out @ far)) * np.sqrt(max(0.0, first ** 2 - along ** 2))
    middle = np.round((begin + far * along + bend) * 8) / 8
    upper, lower = (f"arm_{side}", f"forearm_{side}") if end == "arm" else (f"leg_{side}", f"shin_{side}")
    LIMBS[end, side] = Limb(upper, lower, begin, middle, joint, out)
    thick = (3.2, 1.7, 1.6, 1.25) if end == "arm" else (4.4, 1.9, 1.7, 1.3)
    limbs += [bone(upper, begin, middle, *thick[:2], "torso", upper_coat),
              bone(lower, middle, joint + (0, 0, 0.6), *thick[2:], upper, lower_coat)]


def tail(x, y, z):
    return pick(RUMP) if abs(x + 0.5) < 1.6 and -21 <= y < -18 and 29 <= z < 36 - (y == -21) else 0


parts = [
    Part("torso", (-7, -19, 23), (7, 17, 42), JOINT, points={"feet": (0, 0, 0)}).fill(trunk),
    Part("tail", (-2, -21, 29), (2, -18, 36), (0, -18, 35), "torso").fill(tail),
    Part("neck", (-6, 6, 28), (6, 28, 55), (0, 12, 34), "torso").fill(neck),
    Part("mane", (-7, 6, 25), (7, 31, 53), (0, 12, 34), "neck").fill(mane),
    Part("head", (-4, 18, 48), (4, 34, 57), (0, 21, 51), "neck").fill(head),
    Part("ear_left", (-9, 19, 52), (-2, 22, 61), (-2, 20, 55), "head").fill(ear(-1)),
    Part("ear_right", (2, 19, 52), (9, 22, 61), (2, 20, 55), "head").fill(ear(1)),
    Part("antlers", (-14, 13, 54), (14, 30, 80), (0, 21, 55), "head").fill(antlers),
    *limbs,
]


def pose(tracks, at, turn, move, stand, rest):
    """stand: where the four hooves are."""
    whole = Body(JOINT, turn, move)
    turns = {"torso": turn, **rest}
    for (end, side), place in stand.items():
        turns |= LIMBS[end, side].reach(whole, np.array(place, float))[0]
    tracks.add(at, turns, {"torso": move})


def at_rest():
    out = {}
    for end, side in NAMES:
        x, y, z = (FRONT if end == "arm" else HIND)[0]
        out[end, side] = (x if side == "right" else -x, y, z)
    return out


VOXEL = 0.026


def gait(metres, carries, lift, low, phases, nod, pitch, neck_down):
    """phases: when in the cycle each hoof begins to carry. metres: how far one cycle goes."""
    tracks, cycle = Tracks(), metres / VOXEL
    for i in range(b.POSES + 1):
        at = i / b.POSES
        stand = {}
        for (end, side), (x, middle, _) in at_rest().items():
            y, z, _ = b.foot((at + phases[end, side]) % 1, cycle, carries, cycle * carries / 2, lift, 0)
            stand[end, side] = (x, middle + y, z)
        beat = 2 * np.pi * at
        pose(tracks, at, (pitch * np.sin(beat), 0, 0), (0, 0, low + abs(pitch) * 0.35 * np.cos(beat)), stand,
             {"neck": (-neck_down + nod * np.sin(beat + 0.6), 0, 0), "head": (neck_down * 0.6 - nod * 0.7 * np.sin(beat + 0.6), 0, 0), "tail": (-6 if pitch < 4 else -70, 0, 0)})
    return b.clip(1.0, tracks.turns, tracks.moves, True)


def posed(seconds, keys, loop=False, poses=None):
    tracks = Tracks()
    n = poses or max(2, round(seconds * b.POSES))
    for i in range(n + 1):
        at = i / n
        now = {name: between(own, at) for name, own in keys.items()}
        turn, move = now.pop("torso"), now.pop("move")
        pose(tracks, at, turn, move, at_rest(), now)
    return b.clip(seconds, tracks.turns, tracks.moves, loop)


STILL = {"torso": [(0, (0, 0, 0)), (1, (0, 0, 0))], "move": [(0, (0, 0, -0.6)), (1, (0, 0, -0.6))]}
# Two steps of the clip are one cycle of all four legs.
walk = gait(1.10, 0.64, 3.5, -1.0, {("leg", "left"): 0.0, ("arm", "left"): 0.75, ("leg", "right"): 0.5, ("arm", "right"): 0.25}, 3, 0.8, 24)
run = gait(3.40, 0.30, 9.0, -1.4, {("leg", "left"): 0.0, ("leg", "right"): 0.92, ("arm", "left"): 0.55, ("arm", "right"): 0.45}, 8, 9, 30)
GRAZING, CHEWS = (-112, 0, 0), (-104, 0, 0)
stand = posed(3.2, {
    "torso": [(0, (-3, 0, 0)), (1, (-3, 0, 0))], "move": STILL["move"],
    # Its head is down most of the time, and goes from one side to the other.
    "neck": [(0, GRAZING), (0.3, (-110, 0, 10)), (0.5, CHEWS), (0.75, (-111, 0, -8)), (1, GRAZING)],
    "head": [(0, (46, 0, 0)), (0.12, (52, 0, 4)), (0.24, (44, 0, 0)), (0.5, (52, 0, 0)), (0.62, (44, 0, -4)), (0.8, (52, 0, 0)), (1, (46, 0, 0))],
    "ear_left": [(0, (0, 0, 0)), (0.4, (0, 0, 0)), (0.45, (0, 24, 0)), (0.52, (0, 0, 0)), (1, (0, 0, 0))],
    "ear_right": [(0, (0, 0, 0)), (0.68, (0, 0, 0)), (0.72, (0, -24, 0)), (0.8, (0, 0, 0)), (1, (0, 0, 0))],
    "tail": [(0, (0, 0, 0)), (0.2, (0, 0, 0)), (0.24, (0, 0, 26)), (0.28, (0, 0, -26)), (0.32, (0, 0, 0)), (1, (0, 0, 0))],
}, True, 39)
alert = posed(3.2, {
    **STILL, "neck": [(0, (10, 0, 0)), (0.3, (10, 0, 5)), (0.6, (12, 0, 0)), (1, (10, 0, 0))],
    "head": [(0, (-6, 0, 0)), (0.3, (-6, 0, 8)), (0.6, (-8, 0, -4)), (1, (-6, 0, 0))],
    "ear_left": [(0, (0, 0, 20)), (0.5, (0, 14, 34)), (1, (0, 0, 20))], "ear_right": [(0, (0, 0, -20)), (0.4, (0, -14, -34)), (1, (0, 0, -20))],
    "tail": [(0, (-10, 0, 0)), (1, (-10, 0, 0))],
}, True, 39)
startled = posed(0.35, {
    "torso": [(0, (0, 0, 0)), (0.5, (5, 0, 0)), (1, (2, 0, 0))], "move": [(0, (0, 0, -0.6)), (0.5, (0, -2, -2)), (1, (0, -1, -1))],
    "neck": [(0, (-40, 0, 0)), (0.5, (14, 0, 0)), (1, (10, 0, 0))], "head": [(0, (20, 0, 0)), (1, (-8, 0, 0))], "tail": [(0, (0, 0, 0)), (1, (-60, 0, 0))],
}, poses=5)
hurt = posed(0.14, {
    "torso": [(0, (-6, 10, 4)), (1, (0, 0, 0))], "move": [(0, (1, 0, -3)), (1, (0, 0, -0.6))], "neck": [(0, (18, 0, 16)), (1, (0, 0, 0))], "head": [(0, (-16, 0, 10)), (1, (0, 0, 0))], "tail": [(0, (-60, 0, 0)), (1, (0, 0, 0))],
})


def dying():
    """Its legs give way, and it falls on its side."""
    tracks, seconds, n = Tracks(), 0.95, 13
    roll = [(0, (0, 0, 0)), (0.25, (-8, 6, 0)), (0.65, (0, 82, 6)), (0.75, (0, 90, 6)), (1, (0, 88, 6))]
    move = [(0, (0, 0, 0)), (0.25, (1, 1, -9)), (0.65, (10, 2, -25)), (0.75, (11, 2, -26.5)), (1, (11, 2, -26))]
    for i in range(n + 1):
        at = i / n
        whole = Body(JOINT, between(roll, at), between(move, at))
        turns = {"torso": between(roll, at), "tail": (0, 0, 0),
                 "neck": between([(0, (10, 0, 0)), (0.3, (20, 0, -20)), (0.75, (-24, 0, -4)), (1, (-34, 0, 0))], at),
                 "head": between([(0, (0, 0, 0)), (0.4, (-20, 0, 0)), (1, (10, 0, 0))], at)}
        for (end, side), limb in LIMBS.items():
            x, y, _ = limb.end
            ahead = 9 if end == "arm" else -4
            keys = [(0, (x, y, 0)), (0.25, (x, y + ahead * 0.3, 9)), (0.7, (x, y + ahead, 9)), (1, (x, y + ahead * 1.3, 5))]
            turns |= limb.reach(whole, whole.at(between(keys, at)), whole.turn @ limb.out)[0]
        tracks.add(at, turns, {"torso": between(move, at)})
    return posing.laid(parts, b.clip(seconds, tracks.turns, tracks.moves), "torso")


clips = dict(stand=stand, alert=alert, walk=walk, run=run, startled=startled, hurt=hurt, die=dying())

if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/deer", "deer", "Deer", parts, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        views = [("alert", 0, v) for v in (0, 90, 180, 30)] + [("stand", 0, 90), ("stand", 1.0, 30), ("startled", 0.17, 60), ("hurt", 0.05, 60)]
        views += [(c, i / 6, 90) for c in ("walk", "run") for i in range(6)]
        views += [("die", t, 30) for t in (0.15, 0.3, 0.45, 0.6, 0.75, 0.95)]
        posing.sheet(sys.argv[2], parts, clips, views, 3)
