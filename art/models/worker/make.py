"""make.py PACK [PICTURE]: a worker. A man in an overall, pale and grey, who was at work for much too
long: he stoops, his eyes have sunk in, cables go in at his neck, and he drags one foot behind.

He is built as the bandit is, with his way of making parts. Joints come from ../posing.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from posing import Tracks

b = posing.bandit(23)
ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part

SUIT = [ink(82, 98, 122), ink(74, 89, 112), ink(92, 107, 130)]        # grey-blue, and long unwashed
GRIME = [ink(60, 70, 88), ink(68, 74, 84)]
OIL = [ink(38, 40, 44), ink(46, 46, 46)]
SEAM = ink(48, 58, 74)
BOOT = [ink(34, 30, 28), ink(42, 38, 34)]
SOLE = ink(20, 19, 18)
SKIN = [ink(172, 160, 144), ink(162, 151, 136)]
SHADE = [ink(116, 102, 94), ink(104, 90, 84)]                         # under the eyes and in the cheeks
HAIR = [ink(52, 44, 38), ink(62, 54, 46)]
SOCKET = ink(34, 28, 28)
EYE = ink(214, 214, 196)
LIPS = ink(92, 66, 62)
COPPER = [ink(158, 92, 50), ink(136, 76, 42)]
CABLE = [ink(120, 36, 30), ink(34, 34, 38)]
ZIP = ink(170, 172, 168)
PATCH = [ink(176, 172, 140), ink(156, 152, 124)]
SHIRT = [ink(126, 120, 108), ink(112, 106, 96)]
CAP = [ink(52, 62, 82), ink(44, 54, 72)]
MASK = [ink(202, 198, 186), ink(180, 174, 160)]
STEEL = [ink(118, 120, 120), ink(96, 98, 100), ink(140, 142, 140)]
RUST = ink(120, 66, 36)

HIP, KNEE = 28, 14
SIDE = 3.6                                                            # from the middle to each leg
SHOULDER, ELBOW, WRIST = (9.5, 1, 47), 35, 27
FACE = 2                                                              # so far ahead his head is


def ahead(z):
    """How far his back is bent ahead there."""
    return max(0, z - 36) * 0.13


def torso(x, y, z):
    middle = ahead(z)
    wide = 6.2 + max(0, z - 34) * 0.12 - max(0, z - 46) * 0.9
    if z >= 48:                                                       # the collar, open in front
        ring = rounded(x, y, 0, middle, 3.7, 3.8, 2.4)
        return 0 if not ring else (pick(SHIRT) if y > middle + 1.6 and abs(x + 0.5) < 1.6 else pick(SUIT))
    if not rounded(x, y, 0, middle, wide, 4.1):
        return 0
    side, front = abs(x + 0.5), y > middle
    if z in (29, 30):
        return ZIP if front and side < 1.5 else OIL[0]
    if front and side < 1:
        return pick(SHIRT) if z > 45 else ZIP if z % 2 else SEAM
    if front and side < z - 44:
        return pick(SHIRT)
    if not front and 40 <= z < 43 and side < 4.5:
        return pick(PATCH) if b.rng.random() < 0.8 else pick(GRIME)   # what was written there is gone
    if front and 40 <= z < 44 and 2 < side < 5.4:                     # pockets with flaps
        return SEAM if z == 43 or side < 2.6 else pick(SUIT)
    return worn(x, y, z, SUIT, GRIME, 0.16 if z < 36 else 0.08)


def cables(x, y, z):
    """From under his collar into the back of his neck."""
    y -= FACE
    for cx, color, high in ((-2, CABLE[0], 53), (0, CABLE[1], 55), (1, COPPER[0], 52)):
        out = -6 if z < high - 2 else -5
        if x == cx and (47 <= z < high and y == out or z == high - 1 and -5 <= y <= -4):
            return color
    return 0


def head(x, y, z):
    y -= FACE
    side = abs(x + 0.5)
    if z < 50:
        return pick(SKIN) if rounded(x, y, 0, -0.4, 2.3, 2.3, 2) else 0
    if y == 4 and 53 <= z < 55 and side < 1:                          # the nose
        return pick(SKIN)
    if 3.6 < side < 4.6 and -1 <= y < 1 and 53 <= z < 56:             # the ears
        return SHADE[0] if z == 53 else pick(SKIN)
    wide = 3.7 - max(0, 53 - z) * 0.35
    deep = 4.0 if z > 51 else 3.6
    if not rounded(x, y, 0, 0.2 if z < 53 else 0, wide, deep, 2.5) or (z == 60 and not rounded(x, y, 0, 0, 2.8, 3.0, 2)):
        return 0
    if y >= 3 and z == 55 and 0.9 < side < 2.6:                       # the eyes, deep in
        return EYE if 1 < side < 2 else SOCKET
    if y >= 2 and z == 56 and 0.4 < side < 3.2:
        return SOCKET                                                 # under the brows
    if y >= 2 and z == 54 and 0.9 < side < 2.6:
        return pick(SHADE)
    if y >= 2 and z == 51 and side < 1.6:                             # his mouth hangs open
        return SOCKET if side < 1 else LIPS
    if y >= 1 and z in (52, 53) and side > 2:
        return pick(SHADE)
    if z >= 58 or y < -1 and z >= 53 or (side > 3 and y < 1 and z >= 56):
        return pick(HAIR)
    return pick(SHADE) if z < 52 and b.rng.random() < 0.5 else pick(SKIN)


def cap(x, y, z):
    """A soft one with a peak, down over his brow."""
    y -= FACE
    if z == 57 and 3 <= y < 7 and abs(x + 0.5) < 4 - max(0, y - 4) * 0.5:
        return OIL[0]
    r = 4.6 - max(0, z - 59) * 0.7
    if not 57 <= z < 62 or not rounded(x, y, 0, 0, r, r + 0.3, 2.4) or (z < 61 and rounded(x, y, 0, 0, 3.7, 4.0, 2.5)):
        return 0
    return SEAM if z == 57 else pick(CAP)


def dust_mask(x, y, z):
    """Over nose and mouth, with a band around the head."""
    y -= FACE
    side = abs(x + 0.5)
    if z == 53 and rounded(x, y, 0, 0, 4.3, 4.6, 2.5) and not rounded(x, y, 0, 0, 3.7, 4.0, 2.5) and y < 3:
        return pick(MASK)
    if not 50 <= z < 55 or not 2 <= y < 6 or side > 2.9 - abs(z - 52) * 0.5:
        return 0
    if y > 5.4 - side * 0.7 - abs(z - 52) * 0.4 or rounded(x, y, 0, 0, 3.7, 4.0, 2.5):
        return 0
    return STEEL[0] if z == 54 and side < 1 else OIL[1] if z == 51 and side < 1 and y == 5 else pick(MASK)


def leg(way):
    c = SIDE * way
    n = "right" if way > 0 else "left"

    def thigh(x, y, z):
        r = 3.2 + (z - 15) * 0.05
        if not rounded(x, y, c, 0, r, r + 0.4):
            return 0
        if way > 0 and x + 0.5 - c > r - 1 and 18 <= z < 23:
            return SEAM if z == 22 else pick(GRIME)                   # the pocket for a rule
        return worn(x, y, z, SUIT, GRIME, 0.2 if z < 20 else 0.08)

    def shin(x, y, z):
        if z < 7:
            inside = abs(x + 0.5 - c) <= 3.0 and -3.4 <= y + 0.5 <= (5.6 if z < 4 else 3.4)
            return (SOLE if z == 0 else pick(BOOT)) if inside else 0
        r = 2.9 + (0.4 if z in (7, 8) else 0)
        if 11 <= z < 14 and y > 1:
            return pick(OIL) if rounded(x, y, c, 0, r, r) else 0
        return worn(x, y, z, SUIT, GRIME, 0.3) if rounded(x, y, c, 0, r, r) else 0

    lo, hi = int(np.floor(c - 4)), int(np.ceil(c + 4))
    return [Part(f"leg_{n}", (lo, -4, KNEE), (hi, 4, HIP + 1), (round(c), 0, HIP), "torso").fill(thigh),
            Part(f"shin_{n}", (lo, -4, 0), (hi, 6, KNEE + 1), (round(c), 0, KNEE), f"leg_{n}").fill(shin)]


def arm(way):
    c, cy = SHOULDER[0] * way, SHOULDER[1]
    n = "right" if way > 0 else "left"

    def upper(x, y, z):
        return worn(x, y, z, SUIT, GRIME, 0.08) if rounded(x, y, c, cy, 2.5, 2.7) else 0

    def fore(x, y, z):                                                # the sleeve is rolled up
        if z >= 32:
            r = 2.6 if z < 34 else 2.3
            return (pick(GRIME) if z < 34 else pick(SUIT)) if rounded(x, y, c, cy, r, r + 0.1) else 0
        r = 1.6 + (z - 27) * 0.06
        if way < 0 and x == round(c) + 1 and y == cy:
            return COPPER[z % 2]                                      # a wire that goes in under the skin
        return pick(SKIN) if rounded(x, y, c, cy, r, r + 0.1, 2.4) else 0

    def hand(x, y, z):                                                # the game shows its own instead
        return pick(SKIN) if abs(x + 0.5 - c) <= 1.4 and abs(y + 0.5 - cy) <= 2 else 0

    lo, hi = int(np.floor(c - 3)), int(np.ceil(c + 3))
    x = round(c)
    points = {"hand": (x, cy, 24)} if way > 0 else {"loose": (x, cy, WRIST)}
    return [Part(f"arm_{n}", (lo, cy - 3, ELBOW), (hi, cy + 3, 49), (x, cy, SHOULDER[2]), "torso").fill(upper),
            Part(f"forearm_{n}", (lo, cy - 3, WRIST), (hi, cy + 3, ELBOW + 1), (x, cy, ELBOW), f"arm_{n}").fill(fore),
            Part(f"hand_{n}", (lo, cy - 3, 22), (hi, cy + 3, WRIST), (x, cy, WRIST), f"forearm_{n}", points).fill(hand)]


def wrench(x, y, z):
    """In his right fist, pointing ahead."""
    y -= SHOULDER[1]
    if x not in (9, 10):
        return 0
    if -4 <= y < 13 and 23 <= z < 25:
        return RUST if b.rng.random() < 0.3 else pick(STEEL[:2])
    if 13 <= y < 19 and 22 <= z < 28:
        return 0 if 15 <= y < 17 and z >= 25 else pick(STEEL)
    return 0


parts = [
    Part("torso", (-9, -5, 28), (9, 7, 50), (0, 0, HIP), points={"feet": (0, 0, 0)}).fill(torso),
    Part("head", (-5, -3, 47), (5, 8, 61), (0, FACE, 48), "torso").fill(head),
    Part("cables", (-3, -5, 47), (3, 0, 56), (0, FACE, 48), "head").fill(cables),
    Part("cap", (-5, -3, 57), (5, 9, 62), (0, FACE, 57), "head").fill(cap),
    Part("dust_mask", (-5, -3, 50), (5, 8, 55), (0, FACE, 52), "head").fill(dust_mask),
    *arm(-1), *arm(1),
    *leg(-1), *leg(1),
    Part("wrench", (9, -3, 22), (11, 20, 28), (9, 1, 24), "hand_right").fill(wrench),
]

SOLE_CORNERS = [(x, y, 0) for x in (-3, 3) for y in (-3.4, 5.6)]
WALKER = posing.Biped(b, round(SIDE), HIP, KNEE, SOLE_CORNERS)
posed = WALKER.posed


def gait(metres, left, right, hip, lean, sag, arms):
    """metres: how far two steps go. left, right: how much of the time a foot is on the floor,
    how far ahead it lands, how high it is lifted, and how far it kicks up behind. sag: how far
    it goes down on the foot that drags."""
    tracks = Tracks()
    for i in range(b.POSES + 1):
        at = i / b.POSES
        feet = {}
        for name, own, (carries, lands, lift, kick) in (("left", at, left), ("right", at + 0.5, right)):
            y, z, on = b.foot(own % 1, metres / 0.03, carries, lands, lift, kick)
            feet[name] = (round(SIDE) * (-1 if name == "left" else 1), y, z, on)
        # Lowest while the right foot carries it.
        by = np.cos(2 * np.pi * (at - 0.5 - right[0] / 2))
        swing = np.cos(2 * np.pi * (at + 0.45))
        rest = {
            "head": (-lean * 0.5 + 5 * by, 7 * by, 4 * by),
            "arm_left": (arms[0] + arms[1] * swing, 5, 0), "forearm_left": (arms[2] + 5 * swing, 0, 0),
            "arm_right": (arms[0] - arms[1] * 0.6 * swing, -7, 0), "forearm_right": (arms[2] - 5 * swing, 0, 0),
            "hand_left": (6, 0, 0), "hand_right": (6, 0, 0),
        }
        WALKER.pose(tracks, at, (lean - 3 * by, 5 * by, 5 * swing), (1.1 * by, 0, hip - HIP - sag * (by + 1) / 2), feet, rest)
    return b.clip(1.0, tracks.turns, tracks.moves, True)


def still(v):
    return [(0, v)]


walk = gait(0.84, (0.62, 9, 2.0, 0.6), (0.66, 5, 0.0, 0.0), 25.4, -5, 1.6, (4, 9, 10))
run = gait(1.10, (0.58, 11, 3.0, 2.0), (0.62, 6.5, 0.0, 0.0), 24.6, -13, 2.2, (30, 17, 26))
FEET = {"foot_left": still((-4, 3, 0)), "foot_right": still((5, -4, 0))}
HANG = {"hand_left": still((6, 0, 0)), "hand_right": still((6, 0, 0))}
stand = posed(3.2, {
    "torso": [(0, (-6, 2, 0)), (0.5, (-3, -3, 4)), (1, (-6, 2, 0))], "move": [(0, (0, 0, -2)), (0.5, (-1.2, 0, -1.6)), (1, (0, 0, -2))],
    # It looks at nothing, and then at once somewhere else.
    "head": [(0, (-12, 6, 0)), (0.42, (-12, 6, 0)), (0.47, (6, -16, 24)), (0.78, (4, -16, 24)), (0.83, (-14, 8, -6)), (1, (-12, 6, 0))],
    "arm_left": [(0, (6, 4, 0)), (0.5, (2, 6, 0)), (1, (6, 4, 0))], "arm_right": [(0, (6, -5, 0)), (0.5, (3, -3, 0)), (1, (6, -5, 0))],
    "forearm_left": still((8, 0, 0)), "forearm_right": still((12, 0, 0)), **HANG, **FEET,
}, True, 39)
startled = posed(0.5, {
    "torso": [(0, (-6, 0, 0)), (0.4, (8, 0, 0)), (1, (2, 0, 0))], "move": [(0, (0, 0, -2)), (0.4, (0, -1, -1)), (1, (0, 0, -2))],
    "head": [(0, (-12, 6, 0)), (0.35, (22, -8, 0)), (0.6, (18, 18, 0)), (1, (8, -4, 0))],
    "arm_left": [(0, (6, 4, 0)), (0.4, (-8, 20, 0)), (1, (22, 8, 0))], "arm_right": [(0, (6, -5, 0)), (0.4, (-8, -20, 0)), (1, (22, -8, 0))],
    "forearm_left": [(0, (8, 0, 0)), (1, (26, 0, 0))], "forearm_right": [(0, (12, 0, 0)), (1, (26, 0, 0))], **HANG, **FEET,
})
wind_up = posed(0.8, {
    "torso": [(0, (-10, 0, 0)), (0.6, (14, 0, -4)), (1, (18, 0, -6))], "move": [(0, (0, 0, -3)), (0.6, (0, -2, -1.5)), (1, (0, -2.5, -1.5))],
    "head": [(0, (4, 0, 0)), (0.6, (-16, 6, 4)), (1, (-20, 10, 6))],
    "arm_left": [(0, (30, 5, 0)), (0.6, (150, 10, 0)), (1, (166, 12, 0))], "arm_right": [(0, (30, -7, 0)), (0.6, (156, -10, 0)), (1, (172, -12, 0))],
    "forearm_left": [(0, (26, 0, 0)), (1, (34, 0, 0))], "forearm_right": [(0, (26, 0, 0)), (1, (40, 0, 0))],
    "hand_left": still((-14, 0, 0)), "hand_right": still((-8, 0, 0)), "foot_left": still((-4, 6, 0)), "foot_right": still((5, -5, 0)),
})
swing = posed(0.75, {
    "torso": [(0, (18, 0, -6)), (0.16, (-34, 0, 4)), (0.45, (-38, 0, 4)), (1, (-10, 0, 0))], "move": [(0, (0, -2.5, -1.5)), (0.16, (0, 3, -5)), (0.45, (0, 3, -6)), (1, (0, 0, -3))],
    "head": [(0, (-20, 10, 6)), (0.16, (24, 0, 0)), (0.45, (26, 0, 0)), (1, (4, 0, 0))],
    "arm_left": [(0, (166, 12, 0)), (0.16, (62, 0, 0)), (0.45, (42, 0, 0)), (1, (30, 5, 0))], "arm_right": [(0, (172, -12, 0)), (0.16, (62, 0, 0)), (0.45, (42, 0, 0)), (1, (30, -7, 0))],
    "forearm_left": [(0, (34, 0, 0)), (0.16, (6, 0, 0)), (0.45, (10, 0, 0)), (1, (26, 0, 0))], "forearm_right": [(0, (40, 0, 0)), (0.16, (6, 0, 0)), (0.45, (10, 0, 0)), (1, (26, 0, 0))],
    "hand_left": [(0, (-14, 0, 0)), (0.16, (20, 0, 0)), (1, (6, 0, 0))], "hand_right": [(0, (-8, 0, 0)), (0.16, (10, 0, 0)), (1, (6, 0, 0))],
    "foot_left": still((-4, 6, 0)), "foot_right": still((5, -5, 0)),
}, poses=18)
hurt = posed(0.14, {
    "torso": [(0, (12, 6, 16)), (1, (0, 0, 0))], "move": [(0, (0, -1.5, -3)), (1, (0, 0, -2))], "head": [(0, (-22, 14, 10)), (1, (0, 0, 0))],
    "arm_left": [(0, (26, 24, 0)), (1, (6, 4, 0))], "arm_right": [(0, (-20, -24, 0)), (1, (6, -5, 0))],
    "forearm_left": still((30, 0, 0)), "forearm_right": still((10, 0, 0)), **HANG, **FEET,
})
# To its knees, and then over on its side, where it draws itself together.
die = b.clip(1.25, {
    "torso": [(0, (4, 0, 0)), (0.24, (-16, 0, 0)), (0.42, (-24, 8, 0)), (0.72, (-20, 82, 0)), (0.8, (-20, 80, 0)), (1, (-20, 84, 0))],
    "head": [(0, (12, 0, 0)), (0.24, (-24, 0, 0)), (0.72, (-10, -14, 0)), (0.8, (-14, 16, 0)), (1, (-40, 14, 0))],
    "arm_left": [(0, (20, 16, 0)), (0.4, (6, 8, 0)), (0.72, (66, 20, 0)), (0.8, (60, -4, 0)), (1, (84, -14, 0))], "forearm_left": [(0, (16, 0, 0)), (0.72, (30, 0, 0)), (1, (74, 0, 0))],
    "arm_right": [(0, (20, -16, 0)), (0.4, (0, -8, 0)), (0.72, (74, -2, 0)), (1, (80, 8, 0))], "forearm_right": [(0, (16, 0, 0)), (0.72, (10, 0, 0)), (1, (52, 0, 0))],
    "leg_left": [(0, (8, 0, 0)), (0.24, (58, 0, 0)), (0.42, (36, 0, 0)), (0.72, (34, 0, 0)), (1, (92, 0, 0))], "shin_left": [(0, (-12, 0, 0)), (0.24, (-98, 0, 0)), (0.42, (-104, 0, 0)), (0.72, (-70, 0, 0)), (1, (-104, 0, 0))],
    "leg_right": [(0, (0, 0, 0)), (0.24, (50, 0, 0)), (0.42, (28, 0, 0)), (0.72, (30, 0, 0)), (1, (70, 0, 0))], "shin_right": [(0, (-12, 0, 0)), (0.24, (-92, 0, 0)), (0.42, (-100, 0, 0)), (0.72, (-80, 0, 0)), (1, (-92, 0, 0))],
}, {"torso": [(0, (0, 0, -1)), (0.24, (0, 1, -8.5)), (0.42, (0, 0, -10)), (0.72, (4, 0, -17.5)), (0.8, (4, 0, -16.5)), (1, (4, 0, -18))]})
clips = dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=wind_up, swing=swing, hurt=hurt, die=posing.laid(parts, die, "torso"))

if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/worker", "worker", "Worker", parts, clips)
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (180, 90, 0, 225)] + [("stand", 1.7, 200), ("startled", 0.2, 200)]
        views += [(c, i / 6, 90) for c in ("walk", "run") for i in range(6)]
        views += [("wind_up", 0.8, 90), ("wind_up", 0.8, 200), ("swing", 0.12, 90), ("swing", 0.3, 200), ("hurt", 0.07, 200), ("hurt", 0.07, 90)]
        views += [("die", t, 200) for t in (0.3, 0.52, 0.75, 0.95, 1.1, 1.25)]
        posing.sheet(sys.argv[2], parts, clips, views, 4)
