"""make.py PACK [PICTURE]: a worker. A man in an overall at the end of a shift that was much too long: unshaven, with
rings under his eyes and heavy shoulders, and angry at whoever keeps him from going home.

He is built as the bandit is, with his way of making parts. Joints come from ../posing.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import faces
import posing

b = posing.bandit(23)
ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part

SUIT = [ink(82, 98, 122), ink(74, 89, 112), ink(92, 107, 130)]        # grey-blue, and long unwashed
GRIME = [ink(60, 70, 88), ink(68, 74, 84)]
OIL = [ink(38, 40, 44), ink(46, 46, 46)]
SEAM = ink(48, 58, 74)
BOOT = [ink(34, 30, 28), ink(42, 38, 34)]
SOLE = ink(20, 19, 18)
FACE_OF = faces.Face(b, 24, ((172, 134, 108), (160, 122, 97)), (72, 60, 50))
SKIN = FACE_OF.skin
RINGS = ink(134, 100, 86)                                             # under the eyes
CUPS = [ink(150, 44, 34), ink(130, 38, 30)]
ZIP = ink(170, 172, 168)
PATCH = [ink(176, 172, 140), ink(156, 152, 124)]
SHIRT = [ink(126, 120, 108), ink(112, 106, 96)]
CAP = [ink(52, 62, 82), ink(44, 54, 72)]
MASK = [ink(150, 152, 148), ink(138, 140, 136)]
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


def ear_defenders(x, y, z):
    """Pushed down around his neck: he has no use for them outside the hall."""
    y -= FACE
    side = abs(x + 0.5)
    if 48 <= z < 52 and 3.6 < side < 6 and -1 <= y < 3:
        return OIL[0] if side < 4.6 else pick(CUPS)
    band = rounded(x, y, 0, 0, 4.9, 5.2, 2.4) and not rounded(x, y, 0, 0, 3.9, 4.2, 2.4)
    return OIL[0] if band and z in (49, 50) and y < 0 else 0


plain = FACE_OF.bare()


def head(x, y, z):
    y -= FACE
    side = abs(x + 0.5)
    if 3.6 < side < 4.6 and -1 <= y < 1 and 53 <= z < 56:             # the ears
        return FACE_OF.shadow if z == 53 else FACE_OF.light
    if y == 3 and z == 54 and 1 < side < 3:
        return RINGS
    if z == 60:
        return pick(FACE_OF.hair) if rounded(x, y, 0, 0, 2.8, 3.0, 2) else 0
    return plain(x, y, z)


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
    if not 50 <= z < 54 or rounded(x, y, 0, 0, 3.7, 4.0, 2.5):
        return 0
    if y == 5 and side < 2 and z < 53:
        return OIL[1] if z == 51 and side < 1 else pick(MASK)         # the valve
    return (STEEL[0] if z == 53 and side < 1 else pick(MASK)) if 2 <= y < 5 and side < 4.6 - (z == 50) else 0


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
    Part("ear_defenders", (-6, -4, 48), (6, 6, 52), (0, FACE, 48), "torso").fill(ear_defenders),
    Part("cap", (-5, -3, 57), (5, 9, 62), (0, FACE, 57), "head").fill(cap),
    Part("dust_mask", (-5, -3, 50), (5, 8, 55), (0, FACE, 52), "head").fill(dust_mask),
    *arm(-1), *arm(1),
    *leg(-1), *leg(1),
    Part("wrench", (9, -3, 22), (11, 20, 28), (9, 1, 24), "hand_right").fill(wrench),
]

ANKLE = 4
parts = posing.with_feet(b, parts, ANKLE)
WALKER = posing.Walker(b, round(SIDE), HIP, KNEE, ANKLE, 3.4, 4.6, 3)
posed = WALKER.posed


def gait(metres, carries, lands, lift, hip, lean, strikes, leaves, arms):
    """Heavy: he hardly lifts his feet, and goes over from one to the other with all of his weight.
    metres: how far two steps go. arms: how far they are ahead, how much they swing, and the same of the elbows."""
    ahead, swings, bent, bends = arms

    def rest(swing, beat):
        # He looks at the floor before him, and up again with each step.
        return {
            "head": (-lean * 0.6 - 3 + 2 * beat, 0, 2 * swing),
            "arm_left": (ahead - swings * swing, 7, 0), "forearm_left": (bent - bends * swing, 0, 0),
            "arm_right": (ahead + swings * 0.8 * swing, -8, 0), "forearm_right": (bent + bends * swing, 0, 0),
            "hand_left": (6, 0, 0), "hand_right": (6, 0, 0),
        }
    return WALKER.gait(metres / 0.03, carries, lands, lift, hip, 0.55, lean, 1.7, 2.8, 5, 4.4, rest, strikes, leaves)


def still(v):
    return [(0, v)]


walk = gait(0.84, 0.64, 9.5, 0.9, 26.7, -4, 10, 26, (0, 9, 14, 4))
run = gait(1.10, 0.60, 11.5, 1.6, 26.3, -11, 14, 36, (6, 24, 38, 14))
FEET = {"foot_left": still((-5, 1.5, 0)), "foot_right": still((5, -1.5, 0))}
HANG = {"hand_left": still((6, 0, 0)), "hand_right": still((6, 0, 0))}
SET = {"foot_left": still((-5, 6, 0)), "foot_right": still((5.4, -5, 0))}
# He rubs his neck, breathes out, and looks who is coming.
stand = posed(10.0, {
    "torso": [(0, (-4, -2, 0)), (0.2, (-1, -2, 0)), (0.32, (-3, 1, 2)), (0.55, (-2, 2, 2)), (0.68, (-6, 2, 0)), (0.84, (-4, -2, 0)), (1, (-4, -2, 0))],
    "move": [(0, (1.5, 0, -0.4)), (0.26, (1.5, 0, -0.3)), (0.34, (-1.5, 0, -0.4)), (0.74, (-1.5, 0, -0.5)), (0.84, (1.5, 0, -0.4)), (1, (1.5, 0, -0.4))],
    "head": [(0, (2, 0, 0)), (0.08, (4, 0, 30)), (0.2, (4, 0, 30)), (0.3, (-14, 0, 6)), (0.4, (-18, 5, -8)), (0.5, (-16, -5, 8)), (0.6, (-10, 0, 0)), (0.7, (3, 0, -30)), (0.86, (3, 0, -30)), (1, (2, 0, 0))],
    "arm_left": [(0, (-1, 7, 0)), (0.26, (2, 7, 0)), (0.36, (84, 34, 0)), (0.55, (84, 34, 0)), (0.66, (-1, 7, 0)), (1, (-1, 7, 0))],
    "forearm_left": [(0, (12, 0, 0)), (0.26, (16, 0, 0)), (0.36, (142, 0, 0)), (0.42, (136, 0, 0)), (0.48, (142, 0, 0)), (0.55, (136, 0, 0)), (0.66, (14, 0, 0)), (1, (12, 0, 0))],
    "arm_right": [(0, (0, -8, 0)), (0.5, (-2, -8, 0)), (1, (0, -8, 0))], "forearm_right": still((14, 0, 0)), **HANG, **FEET,
}, True, 60)
startled = posed(0.5, {
    "torso": [(0, (-4, 0, 0)), (0.4, (5, 0, -8)), (1, (-6, 0, -4))], "move": [(0, (0, 0, -0.4)), (0.4, (0, -1, -0.4)), (1, (0, 0, -0.8))],
    "head": [(0, (2, 0, 0)), (0.35, (6, 0, 8)), (1, (6, 0, 4))],
    "arm_left": [(0, (0, 7, 0)), (0.4, (16, 18, 0)), (1, (26, 9, 0))], "arm_right": [(0, (0, -8, 0)), (0.4, (12, -18, 0)), (1, (26, -10, 0))],
    "forearm_left": [(0, (12, 0, 0)), (1, (46, 0, 0))], "forearm_right": [(0, (14, 0, 0)), (1, (44, 0, 0))], **HANG, **FEET,
})
# A blow with the right, from as far back as he can, and the other fist before his chest.
wind_up = posed(0.8, {
    "torso": [(0, (-8, 0, 0)), (0.6, (6, 0, -30)), (1, (8, 0, -36))], "move": [(0, (0, 0, -0.7)), (0.6, (0, -2.5, -0.8)), (1, (0, -3, -1))],
    "head": [(0, (4, 0, 0)), (0.6, (-4, 0, 28)), (1, (-5, 0, 33))],
    "arm_left": [(0, (26, 9, 0)), (0.6, (52, 6, -10)), (1, (54, 6, -10))], "arm_right": [(0, (26, -10, 0)), (0.6, (138, -26, 0)), (1, (150, -28, 0))],
    "forearm_left": [(0, (46, 0, 0)), (1, (84, 0, 0))], "forearm_right": [(0, (44, 0, 0)), (1, (70, 0, 0))],
    "hand_left": still((0, 0, 0)), "hand_right": still((-6, 0, 0)), **SET,
})
swing = posed(0.75, {
    "torso": [(0, (8, 0, -36)), (0.16, (-24, 0, 26)), (0.45, (-27, 0, 30)), (1, (-8, 0, 0))], "move": [(0, (0, -3, -1)), (0.16, (0, 5, -2.4)), (0.45, (0, 5, -2.6)), (1, (0, 1, -0.7))],
    "head": [(0, (-5, 0, 33)), (0.16, (16, 0, -20)), (0.45, (18, 0, -22)), (1, (4, 0, 0))],
    "arm_left": [(0, (54, 6, -10)), (0.16, (-16, 20, 0)), (0.45, (-18, 20, 0)), (1, (26, 9, 0))], "arm_right": [(0, (150, -28, 0)), (0.16, (62, 8, 0)), (0.45, (36, 12, 0)), (1, (26, -10, 0))],
    "forearm_left": [(0, (84, 0, 0)), (0.16, (50, 0, 0)), (1, (46, 0, 0))], "forearm_right": [(0, (70, 0, 0)), (0.16, (10, 0, 0)), (0.45, (14, 0, 0)), (1, (44, 0, 0))],
    "hand_left": still((0, 0, 0)), "hand_right": [(0, (-6, 0, 0)), (0.16, (8, 0, 0)), (1, (6, 0, 0))],
    "foot_left": [(0, (-5, 6, 0)), (0.16, (-5, 11, 0)), (0.6, (-5, 11, 0)), (1, (-5, 5, 0))], "foot_right": still((5.4, -5, 0)),
}, poses=18)
hurt = posed(0.14, {
    "torso": [(0, (8, 5, 20)), (1, (-7, 0, 0))], "move": [(0, (-0.8, -3, -2)), (1, (0, -1, -0.8))], "head": [(0, (-20, -6, -12)), (1, (2, 0, 0))],
    "arm_left": [(0, (-10, 28, 0)), (1, (10, 9, 0))], "arm_right": [(0, (50, -6, 0)), (1, (20, -10, 0))],
    "forearm_left": [(0, (40, 0, 0)), (1, (26, 0, 0))], "forearm_right": [(0, (98, 0, 0)), (1, (44, 0, 0))], **HANG,
    "foot_left": still((-5, 2, 0)), "foot_right": still((5.4, -7, 0)),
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
