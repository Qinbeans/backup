"""make.py PACK [PICTURE]: a crawler. A man who went on all fours through pipes and vents for so long
that he does nothing else: thin, bald, in what is left of his work clothes, and with a bandage over
his eyes. His back is no higher than a knee, his elbows and knees stick out to the sides.

Joints come from ../posing.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from posing import Body, Limb, Tracks, angles, between, turned

b = posing.bandit(31)
ink, pick, rounded, Part = b.ink, b.pick, b.rounded, b.Part

CLOTH = [ink(140, 106, 56), ink(126, 94, 50), ink(152, 116, 64)]      # ochre, and never washed
GRIME = [ink(112, 84, 48), ink(120, 92, 52)]
SKIN = [ink(176, 146, 126), ink(166, 137, 118)]
SHADE = [ink(132, 104, 90), ink(120, 94, 82)]
SORE = ink(128, 72, 62)
BAND = [ink(212, 208, 192), ink(196, 190, 172)]
STAIN = [ink(92, 54, 40), ink(72, 42, 34)]
STRAP = ink(48, 42, 36)
GUM = ink(74, 32, 32)
TOOTH = ink(210, 200, 168)
NAIL = ink(88, 76, 62)

JOINT = (0, -4, 12)                                                   # where his body turns
HIP, KNEE_LONG, SHIN_LONG = (3.5, -12, 12), 13, 12
SHOULDER, ARM_LONG, FORE_LONG = (7, 6, 12.5), 11, 10


def trunk(x, y, z):
    """His body from the hips to the shoulders, lying ahead."""
    side, along = abs(x + 0.5), y + 0.5
    wide = 4.4 + 2.4 * np.exp(-((along - 5) / 5.0) ** 2) + 1.2 * np.exp(-((along + 12) / 4.0) ** 2)
    high = 3.0 + 0.9 * np.exp(-((along - 3) / 6.0) ** 2) + 0.4 * np.exp(-((along + 12) / 4.0) ** 2)
    if not -16 <= y < 10 or (side / wide) ** 2.6 + abs((z + 0.5 - 12) / high) ** 2.6 > 1:
        return 0
    if y in (-9, -8):
        return STRAP
    torn = -5 <= y < 4 and z > 13 and side < 3.4 + np.sin(y * 1.7) and y > -5 + side * 0.6
    if torn:                                                          # his spine and ribs show through
        return pick(SHADE) if side < 1 and y % 2 or side > 1.5 and y % 3 == 0 else pick(SKIN)
    return pick(GRIME) if b.rng.random() < (0.4 if z < 11 else 0.16) else pick(CLOTH)


def body(x, y, z):
    return trunk(x, y, z) if y < -3 else 0


def chest(x, y, z):
    return trunk(x, y, z) if y >= -3 else 0


def head(x, y, z):
    """Upright, though he lies, for he listens ahead."""
    side, along = abs(x + 0.5), y + 0.5
    if y < 12 and 10 <= z < 15 and rounded(x, z, 0, 12.6, 2.2, 2.2, 2):
        return pick(SHADE) if z < 11 else pick(SKIN)
    if y == 18 and 12 <= z < 14 and side < 1:                         # the nose
        return pick(SKIN)
    if 3.6 < side < 4.6 and 13 <= y < 15 and 12 <= z < 15:            # the ears
        return SHADE[0] if z == 12 else pick(SKIN)
    top = 3.8 - max(0, z - 17) * 1.0
    if not 10 <= z < 19 or not rounded(x, y, 0, 14, top, top + 0.3, 2.5):
        return 0
    if z == 10:
        if y >= 17 or side > 2.6 or y < 13:                           # the lips hide what is behind them
            return SORE if y >= 17 and side < 2 else pick(SKIN)
        return TOOTH if y == 16 else GUM
    if z in (14, 15):                                                 # the bandage, and what came through
        return pick(STAIN) if y >= 16 and 0.8 < side < 2.8 and b.rng.random() < 0.8 else pick(BAND)
    if z in (12, 11) and side > 2 and y > 13:
        return pick(SHADE)
    return SORE if b.rng.random() < 0.02 else pick(SKIN)


def jaw(x, y, z):
    side = abs(x + 0.5)
    if not 8 <= z < 10 or not rounded(x, y, 0, 14.4, 3.0 - (9 - z) * 0.5, 3.4, 2.4) or y < 12:
        return 0
    if z == 9 and y >= 14:
        return (SORE if side < 1.6 else pick(SKIN)) if y >= 17 else pick(SKIN) if side > 1.8 else TOOTH if y == 16 else GUM
    return pick(SHADE) if side > 1.6 else pick(SKIN)


def bone(name, a, c, thick, thin, parent, paint):
    """A limb from one place to another. paint: what is on it at which part of the way."""
    a, c = np.array(a, float), np.array(c, float)
    way, long = c - a, np.linalg.norm(c - a)

    def what(x, y, z):
        p = np.array((x + 0.5, y + 0.5, z + 0.5))
        part = np.clip((p - a) @ way / long ** 2, 0, 1)
        r = thick + (thin - thick) * part
        return paint(part) if np.linalg.norm(p - a - way * part) <= r else 0

    r = max(thick, thin) + 0.5
    low, high = np.floor(np.minimum(a, c) - r).astype(int), np.ceil(np.maximum(a, c) + r).astype(int)
    return Part(name, low, high, a, parent).fill(what)


def sleeve(until):
    """Cloth as far as there, with a torn end."""
    def paint(part):
        if part < until + b.rng.random() * 0.12:
            return pick(GRIME) if b.rng.random() < 0.2 else pick(CLOTH)
        return SORE if b.rng.random() < 0.05 else pick(SKIN)
    return paint


def hand(x, y, z, cx, cy):
    """Flat on the floor, with four fingers and a thumb, which is on the inside."""
    across, along = (x + 0.5 - cx) * (1 if cx > 0 else -1), y + 0.5 - cy
    if z < 2 and abs(across) < 2 and -2 <= along < 2:
        return pick(SKIN)
    if z == 0 and 2 <= along < 6 - (abs(across) > 1.5) and int(np.floor(across)) in (-2, -1, 0, 1):
        return NAIL if along > 4.4 else pick(SHADE) if int(np.floor(across)) % 2 else pick(SKIN)
    if z == 0 and -3.2 < across < -1.9 and 0 <= along < 3:
        return pick(SHADE)
    return 0


def foot(x, y, z, cx, cy):
    """Bare, and on its toes: the heel is up."""
    along = y + 0.5 - cy
    if abs(x + 0.5 - cx) >= 2 or not -5 <= along < 4:
        return 0
    sole = max(0, -along * 1.1)
    if not sole <= z + 0.5 < sole + (1.4 if along > 1.4 else 2.8):
        return 0
    if along > 2.4:
        return NAIL if z == 1 else pick(SHADE) if x % 2 else pick(SKIN)
    return pick(GRIME) if z < sole + 1 else pick(SKIN)


# Of the limbs on the right: where hands and toes are at rest, and to which side they bend.
RESTS = {"arm": ((10, 12, 0), (1.0, -0.5, 0.55)), "leg": ((9, -20, 0), (1.0, 0.55, 0.35))}
JOINED = {"arm": (0, 0, 2.25), "leg": (0, -3.5, 5.5)}                  # the wrist and the ankle, from there
NAMES = [(end, side) for end in ("arm", "leg") for side in ("left", "right")]
LIMBS, limbs = {}, []
for end, side in NAMES:
    way = 1 if side == "right" else -1
    flip = np.array((way, 1, 1))
    rest, out = (np.array(v, float) * flip for v in RESTS[end])
    begin = np.array(SHOULDER if end == "arm" else HIP, float) * flip
    first, second = (ARM_LONG, FORE_LONG) if end == "arm" else (KNEE_LONG, SHIN_LONG)
    joint = rest + JOINED[end]
    far = joint - begin
    long = np.linalg.norm(far)
    along = (first ** 2 - second ** 2 + long ** 2) / (2 * long)
    far /= long
    middle = begin + far * along + posing.unit(out - far * (out @ far)) * np.sqrt(first ** 2 - along ** 2)
    middle = np.round(middle * 8) / 8                                 # the game wants even places
    upper, lower, last = (f"arm_{side}", f"forearm_{side}", f"hand_{side}") if end == "arm" else (f"leg_{side}", f"shin_{side}", f"foot_{side}")
    LIMBS[end, side] = Limb(upper, lower, begin, middle, joint, out), last
    thick = (2.4, 1.9, 1.8, 1.3) if end == "arm" else (3.0, 2.3, 2.2, 1.5)
    x, y = rest[:2].astype(int)
    shape = hand if end == "arm" else foot
    limbs += [bone(upper, begin, middle, *thick[:2], "body", sleeve(0.75 if end == "arm" else 1.1)),
              bone(lower, middle, joint, *thick[2:], upper, sleeve(-0.2 if end == "arm" else 0.55)),
              Part(last, (x - 4, y - 5, 0), (x + 4, y + 6, 8), joint, lower).fill(lambda *p: shape(*p, x, y))]

parts = [
    Part("body", (-7, -16, 7), (7, -3, 17), JOINT, points={"feet": (0, 0, 0)}).fill(body),
    Part("torso", (-7, -3, 7), (7, 10, 17), (0, -4, 12), "body").fill(chest),
    Part("head", (-5, 8, 10), (5, 19, 19), (0, 9, 12), "torso").fill(head),
    Part("jaw", (-4, 12, 8), (4, 18, 10), (0, 12, 10), "head").fill(jaw),
    *limbs,
]


def feet(**moved):
    """Where all four stand at rest, but for those that are moved."""
    out = {}
    for end, side in NAMES:
        x, y, z = RESTS[end][0]
        by = moved.get(f"{end}_{side}", moved.get(end, (0, 0, 0)))
        way = 1 if side == "right" else -1
        out[end, side] = ((x + by[0]) * way, y + by[1], z + by[2])
    return out


def pose(tracks, at, turn, move, stand, rest):
    """stand: where the hands and toes are. They stay flat, but for those off the floor."""
    whole = Body(JOINT, turn, move)
    turns = {"body": turn, **rest}
    for (end, side), (x, y, z) in stand.items():
        limb, last = LIMBS[end, side]
        hangs = min(z, 6) * (7 if end == "arm" else 5)
        z += np.sin(np.radians(hangs)) * 6                            # so that no finger touches the floor
        found, lower = limb.reach(whole, np.array((x, y, z)) + JOINED[end])
        hangs = turned(-hangs, 0, 0)
        turns |= found | {last: angles(lower.T @ hangs)}
    tracks.add(at, turns, {"body": move})


def gait(metres, carries, lift, low, sway, nod, jaws):
    """A hand and the other side's foot at a time. metres: how far two steps go."""
    tracks, cycle = Tracks(), metres / 0.03
    for i in range(b.POSES + 1):
        at = i / b.POSES
        stand = {}
        for end, side in NAMES:
            own = at + (0.5 if (end == "arm") == (side == "right") else 0)
            x, middle, _ = RESTS[end][0]
            y, z, _ = b.foot(own % 1, cycle, carries, cycle * carries / 2, lift, 0)
            stand[end, side] = (x if side == "right" else -x, middle + y, z)
        turn = np.sin(2 * np.pi * (at - carries / 2 + 0.25))
        beat = np.cos(4 * np.pi * (at - carries / 2))
        pose(tracks, at, (nod * beat - 1, 1.4 * sway * turn, sway * turn), (0, 0, low - 0.6 * beat), stand,
             {"head": (3 - nod * beat, 0, -sway * 1.2 * turn), "jaw": (-jaws - 3 * beat, 0, 0)})
    return b.clip(1.0, tracks.turns, tracks.moves, True)


def posed(seconds, keys, loop=False, poses=None):
    """keys: for the turn and move of the body, its feet and every other part, what it is at
    which part of the time. A foot is moved from where it stands at rest."""
    tracks = Tracks()
    n = poses or max(2, round(seconds * b.POSES))
    for i in range(n + 1):
        at = i / n
        now = {name: between(own, at) for name, own in keys.items()}
        moved = {name: now.pop(name) for name in list(now) if name.startswith(("arm", "leg"))}
        turn, move = now.pop("body"), now.pop("move")
        pose(tracks, at, turn, move, feet(**moved), now)
    return b.clip(seconds, tracks.turns, tracks.moves, loop)


walk = gait(0.72, 0.60, 2.5, -1.2, 5, 1.0, 4)
run = gait(1.50, 0.34, 4.0, -0.4, 7, 4.0, 14)
stand = posed(3.2, {
    "body": [(0, (0, 0, 0)), (0.5, (2, 0, 3)), (1, (0, 0, 0))], "move": [(0, (0, 0, -1.5)), (0.25, (0, 0, -0.8)), (0.5, (0, 0, -1.5)), (0.75, (0, 0, -0.8)), (1, (0, 0, -1.5))],
    # It listens, and clicks.
    "head": [(0, (0, 0, 0)), (0.2, (0, 0, 0)), (0.24, (10, 20, 28)), (0.5, (10, 20, 28)), (0.54, (-6, -14, -24)), (0.8, (-6, -14, -24)), (0.85, (0, 0, 0)), (1, (0, 0, 0))],
    "jaw": [(0, (-3, 0, 0)), (0.3, (-3, 0, 0)), (0.34, (-20, 0, 0)), (0.38, (-2, 0, 0)), (0.42, (-16, 0, 0)), (0.46, (-3, 0, 0)), (1, (-3, 0, 0))],
}, True, 39)
startled = posed(0.35, {
    "body": [(0, (0, 0, 0)), (0.5, (16, 0, 0)), (1, (8, 0, 0))], "move": [(0, (0, 0, -1.5)), (0.5, (0, -2, 1)), (1, (0, -1, 0))],
    "head": [(0, (0, 0, 0)), (0.5, (14, 24, 0)), (1, (4, 0, 0))], "jaw": [(0, (-3, 0, 0)), (0.5, (-34, 0, 0)), (1, (-12, 0, 0))],
}, poses=5)
wind_up = posed(0.33, {
    "body": [(0, (0, 0, 0)), (0.7, (22, 0, 0)), (1, (26, 0, 0))], "move": [(0, (0, 0, -0.5)), (0.7, (0, -5, -1)), (1, (0, -6, -1))],
    "head": [(0, (4, 0, 0)), (1, (12, 0, 0))], "jaw": [(0, (-14, 0, 0)), (1, (-34, 0, 0))],
    "arm_left": [(0, (0, 0, 0)), (1, (1, 2, 5))], "arm_right": [(0, (0, 0, 0)), (1, (1, 0, 7))],
}, poses=4)
swing = posed(0.6, {
    "body": [(0, (26, 0, 0)), (0.18, (12, 0, 0)), (0.45, (6, 0, 0)), (1, (0, 0, 0))], "move": [(0, (0, -6, -1)), (0.18, (0, 9, 4)), (0.45, (0, 6, 1)), (1, (0, 0, -0.5))],
    "head": [(0, (12, 0, 0)), (0.18, (16, 0, 0)), (0.32, (4, 22, 8)), (0.45, (4, -22, -8)), (1, (4, 0, 0))],
    "jaw": [(0, (-34, 0, 0)), (0.18, (-32, 0, 0)), (0.28, (0, 0, 0)), (0.6, (0, 0, 0)), (1, (-14, 0, 0))],
    "arm": [(0, (1, 1, 6)), (0.18, (0, 9, 3)), (0.45, (0, 7, 0)), (1, (0, 0, 0))],
}, poses=14)
hurt = posed(0.14, {
    "body": [(0, (-8, 18, 14)), (1, (0, 0, 0))], "move": [(0, (1, -3, -2.5)), (1, (0, 0, -1.5))], "head": [(0, (-10, -20, 24)), (1, (0, 0, 0))], "jaw": [(0, (-30, 0, 0)), (1, (-6, 0, 0))],
})


def dying():
    """He is thrown over on his back, and his arms and legs draw together over him."""
    tracks, seconds, n = Tracks(), 0.95, 13
    roll = [(0, (0, 0, 0)), (0.15, (8, -14, 0)), (0.5, (0, 172, 6)), (0.6, (0, 186, 8)), (1, (0, 180, 8))]
    move = [(0, (0, 0, -1)), (0.15, (0, 0, 0)), (0.33, (5, -1, 9)), (0.5, (8, -1, -6)), (1, (8, -1, -7.4))]
    for i in range(n + 1):
        at = i / n
        whole = Body(JOINT, between(roll, at), between(move, at))
        turns = {"body": between(roll, at), "head": between([(0, (0, 0, 0)), (0.33, (-30, 0, 10)), (0.5, (-66, 0, 16)), (1, (-70, 0, 26))], at),
                 "jaw": between([(0, (-30, 0, 0)), (0.6, (-8, 0, 0)), (1, (-20, 0, 0))], at)}
        for (end, side), (limb, last) in LIMBS.items():
            way = 1 if side == "right" else -1
            x, y, _ = limb.begin
            # As seen from his own body: out to the sides first, and then over his belly.
            far = -6 if end == "leg" else 2
            keys = [(0, limb.end), (0.2, (15 * way, y + 2, 6)), (0.55, (19 * way, y + far, 9)),
                    (0.72, (10 * way, y + far, 0)), (0.8, (12 * way, y + far, 3)), (1, (5 * way, y + far, 1 - 2 * (way > 0)))]
            out = whole.turn @ np.array((way, 0.5 if end == "leg" else -0.5, between([(0, (0.5, 0, 0)), (1, (-0.3, 0, 0))], at)[0]))
            turns |= limb.reach(whole, whole.at(between(keys, at)), out)[0]
            turns[last] = between([(0, (0, 0, 0)), (1, (-50 if end == "arm" else 20, 0, 0))], at)
        tracks.add(at, turns, {"body": between(move, at)})
    return b.clip(seconds, tracks.turns, tracks.moves)


clips = dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=wind_up, swing=swing, hurt=hurt, die=dying())

if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/crawler", "crawler", "Crawler", parts, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("stand", 1.05, 0), ("startled", 0.17, 30)]
        views += [(c, i / 6, 60) for c in ("walk", "run") for i in range(6)]
        views += [("wind_up", 0.33, 90), ("wind_up", 0.33, 0), ("swing", 0.1, 90), ("swing", 0.27, 30), ("hurt", 0.05, 30), ("hurt", 0.05, 90)]
        views += [("die", t, 30) for t in (0.15, 0.3, 0.45, 0.6, 0.75, 0.95)]
        posing.sheet(sys.argv[2], parts, clips, views, 4)
