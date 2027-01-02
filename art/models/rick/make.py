"""make.py PACK [PICTURE]: Rick, the boss of Carpathia. A coat of sheepskin down to the knees, a fur hat, a beard, and the
green scarf of Solenya. In front hangs an apron of steel plates. The shells are in a rack behind, where nothing covers
them. What throws them is a launcher of the pack. Whoever is close he rams with his shoulder.

The body comes from ../giant.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from giant import HIP, Giant, held, in_torso
from posing import turned

who = Giant(91, ankles=True)
b = who.b
ink, pick, worn, Part = b.ink, b.pick, b.worn, b.Part

HIDE = [ink(148, 112, 74), ink(136, 102, 66), ink(160, 122, 82)]
WOOL = [ink(204, 194, 168), ink(190, 180, 154), ink(216, 206, 182)]
SEAM = ink(92, 68, 46)
GRIME = [ink(104, 80, 54), ink(116, 92, 62)]
GREEN = [ink(74, 112, 38), ink(62, 98, 32), ink(88, 126, 46)]
FUR = [ink(62, 50, 40), ink(52, 42, 34), ink(74, 60, 46)]
BEARD = [ink(128, 118, 104), ink(112, 102, 90), ink(144, 134, 120)]
SKIN = [ink(182, 134, 110), ink(170, 122, 100)]
EYE, IRIS, NOSE_TIP = ink(204, 196, 182), ink(58, 54, 46), ink(196, 142, 116)
PLATE = [ink(88, 96, 100), ink(78, 86, 90), ink(98, 106, 110)]
RUST = [ink(116, 78, 52), ink(104, 68, 46)]
EDGE = ink(50, 54, 56)
RIVET = ink(150, 152, 148)
STRAP = [ink(58, 46, 34), ink(48, 38, 30)]
TROUSERS = [ink(64, 66, 58), ink(56, 58, 52), ink(72, 74, 64)]
BOOT = [ink(84, 70, 54), ink(74, 60, 46), ink(94, 80, 62)]            # of felt
SOLE = ink(28, 26, 24)
GLOVE = [ink(66, 52, 40), ink(56, 44, 34)]
STEEL = [ink(74, 82, 66), ink(66, 74, 58), ink(84, 92, 74)]           # painted once
BARE = ink(138, 142, 138)
DARK = ink(30, 32, 32)
SHELL = [ink(178, 84, 34), ink(162, 74, 30), ink(192, 98, 44)]
NOSE = ink(212, 202, 172)


def torso(x, y, z, _):
    return pick(STRAP) if 41 <= z < 44 else worn(x, y, z, HIDE if z >= 44 else TROUSERS, GRIME, 0.1)


def coat(x, y, z):
    """Leather outside and wool inside, which shows at every edge."""
    side = abs(x + 0.5)
    if z >= 66:                                                       # the collar, turned up
        ring = b.rounded(x, y, 0, 1, 9.0, 8.2, 2.4) and not b.rounded(x, y, 0, 1, 6.4, 6.0, 2.4)
        return pick(WOOL) if ring and z < 73 and not (y > 4 and side < 4) else 0
    if z < 42:                                                        # down to the knees, open in front
        out = (42 - z) * 0.12
        if not b.rounded(x, y, 0, 0, 13.0 + out, 9.4 + out, 2.8) or b.rounded(x, y, 0, 0, 11.2 + out, 7.6 + out, 2.8):
            return 0
        if y > 0 and side < 2.5 + (42 - z) * 0.18:
            return 0
        return pick(WOOL) if z < 24 or y > 0 and side < 4.5 + (42 - z) * 0.18 else worn(x, y, z, HIDE, GRIME, 0.12)
    if in_torso(x, y, z, 1.9) > 1 or in_torso(x, y, z, 0) <= 1:
        return 0
    if z in (42, 43, 44):
        return pick(STRAP)
    if y > 0 and side < 2.2:
        return pick(WOOL)
    return SEAM if int(side) == 9 and y < 0 else worn(x, y, z, HIDE, GRIME, 0.08)


def apron(x, y, z):
    """Three plates, one over the other, on straps around the neck."""
    side = abs(x + 0.5)
    if 60 <= z < 68 and 7 < side < 9.5 and 7 <= y < 10:
        return pick(STRAP)
    if not (30 <= z < 61 and 9 <= y < 13 and side < 11.5 - max(0, z - 54) * 0.5):
        return 0
    row = (z - 30) // 10
    front = 11 + (row == 1)
    if y not in (front, front - 1) or side > 10.5 - max(0, z - 54) * 0.5 and y == front:
        return 0
    low = (z - 30) % 10
    if low in (0, 9):
        return EDGE
    if low in (2, 7) and side > 8 and int(side) == 9:
        return RIVET
    if row == 1 and low in (4, 5):
        return pick(GREEN)                                            # a stripe, painted on by hand
    return pick(RUST) if (x * 7 + z * 3) % 19 < 3 else pick(PLATE)


def scarf(x, y, z):
    side = abs(x + 0.5)
    if 69 <= z < 74 and b.rounded(x, y, 0, 1.6, 7.6, 7.4, 2.4) and not b.rounded(x, y, 0, 1.6, 5.2, 5.0, 2.4):
        return GREEN[1] if (x + z) % 4 == 0 else pick(GREEN)
    if -12 <= y < -10 and 36 <= z < 70 and -9 <= x < -2:
        return 0 if z == 36 and x % 2 else GREEN[1] if z % 5 == 0 else pick(GREEN)
    return 0


def head(side, y, z, x):
    """Weathered, and calm: eyes under heavy brows, and grey hair behind."""
    if y >= 3 and z == 79 and 1 < side < 3.4:
        return IRIS if side < 2.2 else EYE
    if y >= 3 and side < 1 and 76 <= z < 79:
        return NOSE_TIP
    if y < 0 or y < 2 and side > 4:
        return pick(BEARD)
    if y >= 3 and z == 80 and side < 3.6:
        return BEARD[1]                                               # brows
    if z < 77 and (y >= 1 or z < 74) and not (z == 76 and side < 1.4 and y >= 3):
        return pick(BEARD)
    return pick(SKIN)


def beard(x, y, z):
    """Broad, and down to the chest."""
    side = abs(x + 0.5)
    wide = 5.0 - max(0, 72 - z) * 0.55
    return pick(BEARD) if 5 <= y < 9 and side < wide and 65 <= z < 77 and not (z > 74 and side < 1.4) else 0


def fur_hat(x, y, z):
    y -= 2
    side = abs(x + 0.5)
    if 74 <= z < 81 and 4.8 < side < 7.2 and -4 <= y < 2:             # its flaps
        return pick(FUR)
    size = 6.8 - max(0, z - 85) * 0.6
    if not 80 <= z < 88 or not b.rounded(x, y, 0, 0, size, size + 0.4, 2.6) or z < 84 and b.rounded(x, y, 0, 0, 4.7, 5.3, 2.6):
        return 0
    return SEAM if z >= 85 and side < 5 and y < 4 and (x + y) % 6 == 0 else pick(FUR)


RACK = [(-6.5, 0), (0, 0), (6.5, 0)]


def rack(x, y, z):
    """Three shells side by side, in a frame of wire that covers nothing."""
    side = abs(x + 0.5)
    if -13 <= y < -11 and 4 < side < 6 and 44 <= z < 66:
        return EDGE
    if z in (46, 60) and -20 <= y < -12 and side < 10.5 and (y in (-20, -13) or side > 9.5):
        return EDGE
    for cx, _ in RACK:
        out = np.hypot(x + 0.5 - cx, y + 0.5 + 16.3)
        thick = 2.9 if 50 <= z < 62 else 2.9 - (z - 61) * 0.55 if z >= 62 else 1.4
        if 46 <= z < 66 and out < thick:
            return NOSE if z >= 62 else DARK if z in (49, 55) else pick(SHELL)
        if 46 <= z < 49 and (abs(x + 0.5 - cx) < 0.8 or abs(y + 16.8) < 0.8) and out < 3:
            return pick(STEEL)                                        # its fins
    return 0


def arm(z, out, dx, dy):
    if z < 37:
        return pick(GLOVE)
    if z in (37, 38, 39, 40):
        return pick(WOOL)
    return SEAM if z == 55 else worn(0, 0, z, HIDE, GRIME, 0.1)


def leg(z, out, dx, dy):
    if z < 9:
        return SOLE if z < 2 else pick(BOOT)
    return pick(BOOT) if z < 17 else pick(STRAP) if z == 17 else worn(0, 0, z, TROUSERS, GRIME, 0.08)


# What he lobs his shells with is a gun of the pack, which the game puts into his hand. Here is only where its grip is,
# with the gun pointing ahead at rest, and how far ahead of that its muzzle is.
TUBE = (13, 6, 40)
LONG = 20


def core(x, y, z):
    return DARK


parts = [
    who.torso(torso),
    Part("coat", (-19, -15, 22), (19, 15, 74), (0, 0, 44), "torso").fill(coat),
    Part("apron", (-12, 6, 30), (12, 14, 69), (0, 9, 60), "torso").fill(apron),
    Part("scarf", (-10, -13, 36), (10, 11, 75), (0, 0, 70), "torso").fill(scarf),
    who.head(head),
    Part("beard", (-6, 5, 65), (6, 9, 77), (0, 5, 74), "head").fill(beard),
    Part("fur_hat", (-8, -6, 74), (8, 10, 89), (0, 2, 78), "head").fill(fur_hat),
    Part("rack", (-11, -21, 44), (11, -11, 67), (0, -11, 50), "torso").fill(rack),
    *who.limbs(arm, leg),
    Part("tube", (12, 5, 39), (14, 7, 41), TUBE, "torso").fill(core),
    # A gun points down in a hand that hangs, so this is turned by a right angle in every clip.
    Part("grasp", (12, 5, 39), (14, 7, 41), TUBE, "tube", {"hand": TUBE}).fill(core),
]
def armour():
    """What belongs to the apron: plates one over the other at the shoulders, on wool, and down the outside of the thighs, over
    the coat. Filled last, so that the dirt on the others stays where it was."""
    def plates(z, low, high, edge, painted):
        row, at = (z - low) // high, (z - low) % high
        if at == 0 or edge:
            return EDGE
        if row == painted and at in (high // 2, high // 2 + 1):
            return pick(GREEN)
        return pick(RUST) if b.rng.random() < (0.3 if at == 1 else 0.1) else pick(PLATE)

    def sleeve(off, out, y, z):
        if 52 <= z < 55 and off <= 2.0:
            return pick(WOOL)
        if not 55 <= z < 76 or out < -2:
            return 0
        # Each plate is wider at its lower end, and the uppermost is round.
        at = (z - 55) % 6
        size = 8.6 - at * 0.28 - max(0, z - 69) ** 1.5 * 0.42
        far = np.hypot(out, y)
        if far > size or far <= size - 1.5 and z < 71 or off <= 0.5 and z < 70:
            return pick(WOOL) if off <= 1.0 and z < 70 else 0
        return RIVET if at == 3 and int(abs(y)) == 5 and z < 70 else plates(z, 55, 6, False, 1)

    def skirt(off, out, y, z):
        x = out + 7
        low = (42 - z) * 0.12
        coat = lambda more: (x / (13.0 + low + more)) ** 2.8 + (abs(y) / (9.4 + low + more)) ** 2.8
        if not 25 <= z < 41 or x < 6.5 or not -7.5 < y or coat(0) <= 1:
            return 0
        at = (z - 25) % 5
        if coat(2.2 - at * 0.3) > 1:
            return 0
        edge = x < 7.6 or y < -6.6
        return RIVET if at == 2 and (int(y) in (-4, 5)) else plates(z, 25, 5, edge, 1)

    return [*who.sleeves(sleeve), *who.skirts(skirt)]


TOP = (0, 12, -1)                                                     # where the left hand has it, from the grip


def holds(body, now):
    """Both hands on the tube, but for when the left one has something else to do: `free` is how much it is where
    `left` says, as seen from the body."""
    turn, move = now.pop("tube"), now.pop("tube_move")
    free, own = now.pop("free", [0])[0], now.pop("left", (0, 0, 0))
    right = np.array(TUBE, float) + move
    left = (turned(*turn) @ np.array(TOP, float) + right) * (1 - free) + np.array(own, float) * free
    fists = {"right": (right, (1.0, -0.8, -0.2)), "left": (left, (-0.8, -0.3, -0.8))}
    return {**now, "tube": turn} | who.reaches(body, fists)


def still(v):
    return [(0, v)]


def posed(seconds, keys, loop=False, poses=None):
    poses = poses or max(2, round(seconds * b.POSES))
    made = who.walker.posed(seconds, {k: list(v) for k, v in keys.items()}, loop, poses, holds)
    return held(made, "tube", [(i / poses, posing.between(keys["tube_move"], i / poses)) for i in range(poses + 1)])


# Before his belly and across it, so that both arms get around it.
LOW, LOW_MOVE = (2, 0, 46), (-3, 9, 6)


def carried(lean):
    def rest(body, swing, beat):
        turn = np.array(LOW, float) + (3 * beat, 0, 2 * swing)
        return holds(body, {"tube": turn, "tube_move": np.array(LOW_MOVE, float), "head": (-lean * 0.7, 0, -2 * swing)})
    return rest


def fixed(clip):
    return held(clip, "tube", [(0, LOW_MOVE)])


WALK, RUN = 25, 29                                                    # voxels from one step to the next
walk = fixed(who.gait(1.0, WALK * 2, 0.64, 1, 3, 1, 38.0, -3, 4, 3, 0.8, carried(-3)))
run = fixed(who.gait(1.0, RUN * 2, 0.60, 1, 4, 2, 37.4, -7, 5, 5, 1.3, carried(-7)))
OFF = (0, 0, -1.6)
FEET = {"foot_left": still((-10, 4, 0)), "foot_right": still((10, -4, 0))}
WIDE = {"foot_left": still((-11, 9, 0)), "foot_right": still((11, -8, 0))}
stand = posed(3.2, {
    "torso": [(0, (-2, 0, 0)), (0.5, (1, 0, 0)), (1, (-2, 0, 0))], "move": [(0, OFF), (0.5, (0, 0, -1)), (1, OFF)],
    "head": [(0, (0, 0, 0)), (0.3, (0, 0, 26)), (0.5, (0, 0, 26)), (0.75, (3, 0, -28)), (0.9, (3, 0, -28)), (1, (0, 0, 0))],
    "tube": [(0, LOW), (0.5, (5, 0, 46)), (1, LOW)], "tube_move": still(LOW_MOVE), **FEET,
}, True, 39)
startled = posed(0.7, {
    "torso": [(0, (-2, 0, 0)), (0.5, (5, 0, -8)), (1, (-3, 0, 0))], "move": [(0, OFF), (1, OFF)],
    "head": [(0, (0, 0, 0)), (0.5, (10, 0, 8)), (1, (0, 0, 0))],
    "tube": [(0, LOW), (0.5, (16, 0, 48)), (1, (6, 0, 42))], "tube_move": [(0, LOW_MOVE), (1, LOW_MOVE)], **FEET,
})
# The tube goes up, a shell from behind goes in, and the left hand is back on it: long enough to see and hear it.
UP, UP_MOVE = (62, 0, 6), (-8, 7, 0)
MOUTH = tuple(turned(*UP) @ np.array((0, LONG + 3, 0.0)) + np.array(TUBE) + UP_MOVE)
BEHIND = (-17, -8, 74)
brace = posed(1.6, {
    "torso": [(0, (-2, 0, 0)), (0.25, (6, 0, 14)), (0.5, (2, 0, -6)), (0.75, (4, 0, 0)), (1, (7, 0, 0))],
    "move": [(0, OFF), (0.4, (0, 0, -2.5)), (1, (0, 0, -5))],
    "head": [(0, (0, 0, 0)), (0.25, (-6, 0, 8)), (0.55, (-10, 0, 0)), (1, (14, 0, 0))],
    "tube": [(0, LOW), (0.25, UP), (1, UP)], "tube_move": [(0, LOW_MOVE), (0.25, UP_MOVE), (1, UP_MOVE)],
    "free": [(0, (0,)), (0.15, (1,)), (0.72, (1,)), (0.9, (0,)), (1, (0,))],
    "left": [(0, (-20, 6, 44)), (0.3, BEHIND), (0.38, BEHIND), (0.6, (MOUTH[0] - 3, MOUTH[1], min(MOUTH[2], 74))), (0.72, (MOUTH[0] - 3, MOUTH[1] - 2, min(MOUTH[2], 74) - 3)), (1, (-10, 14, 50))],
    "foot_left": [(0, (-10, 4, 0)), (0.12, (-10, 7, 4)), (0.25, (-11, 9, 0)), (1, (-11, 9, 0))],
    "foot_right": [(0, (10, -4, 0)), (0.25, (10, -4, 0)), (0.33, (11, -6, 3)), (0.42, (11, -8, 0)), (1, (11, -8, 0))],
})
lob = posed(0.85, {
    "torso": [(0, (-9, 0, -5)), (0.25, (6, 0, 0)), (1, (-2, 0, 0))], "move": [(0, (0, -2, -8)), (0.3, (0, 0, -5)), (1, OFF)],
    "head": [(0, (-14, 0, 0)), (0.3, (16, 0, 0)), (0.7, (14, 0, 0)), (1, (0, 0, 0))],
    "tube": [(0, (72, 0, 8)), (0.25, UP), (0.55, UP), (1, LOW)], "tube_move": [(0, (-8, 6, -4)), (0.25, UP_MOVE), (0.55, UP_MOVE), (1, LOW_MOVE)], **WIDE,
})
# With both hands over the head, and down.
# Beside his head, with the left hand at the stock.
HIGH, HIGH_MOVE, BUTT = (108, 0, -4), (1, 7, 32), (11, 16, 64)
DOWN, DOWN_MOVE = (-34, 0, 30), (-9, 12, 3)
wind_up = posed(0.95, {
    "torso": [(0, (-2, 0, 0)), (0.6, (14, 0, -16)), (1, (16, 0, -18))], "move": [(0, OFF), (0.6, (0, -2, -2)), (1, (0, -2, -2))],
    "head": [(0, (0, 0, 0)), (0.6, (-10, 0, 14)), (1, (-12, 0, 14))],
    "tube": [(0, LOW), (0.35, (66, 0, 6)), (0.65, HIGH), (1, HIGH)], "tube_move": [(0, LOW_MOVE), (0.35, (-1, 12, 18)), (0.65, HIGH_MOVE), (1, HIGH_MOVE)],
    "free": [(0, (0,)), (0.35, (1,)), (1, (1,))], "left": [(0, (6, 20, 50)), (0.35, (9, 19, 54)), (0.65, BUTT), (1, BUTT)], **WIDE,
})
swing = posed(1.0, {
    "torso": [(0, (6, 0, -10)), (0.12, (-30, 0, 10)), (0.35, (-30, 0, 10)), (1, (-2, 0, 0))], "move": [(0, (0, 0, -2)), (0.12, (0, 3, -7)), (0.35, (0, 3, -7)), (1, OFF)],
    "head": [(0, (0, 0, 8)), (0.12, (18, 0, -6)), (0.35, (18, 0, -6)), (1, (0, 0, 0))],
    "free": [(0, (1,)), (0.12, (0,)), (1, (0,))], "left": still((9, 20, 58)),
    "tube": [(0, (70, 0, 4)), (0.12, DOWN), (0.35, DOWN), (1, LOW)], "tube_move": [(0, (-1, 14, 24)), (0.12, DOWN_MOVE), (0.35, DOWN_MOVE), (1, LOW_MOVE)], **WIDE,
})
# The ram. He gets the launcher out of the way, lowers his left shoulder and scrapes the floor, and then he comes.
TUCKED, TUCKED_MOVE = (-50, 0, -12), (11, -8, 0)
SHOULDER = (-15, 14, 52)
lower = posed(0.85, {
    "torso": [(0, (-2, 0, 0)), (0.3, (10, 0, 10)), (0.65, (-24, 0, -10)), (1, (-30, 0, -14))], "move": [(0, OFF), (0.3, (0, -2, -2)), (0.65, (0, -3, -7)), (1, (0, -4, -8))],
    "head": [(0, (0, 0, 0)), (0.3, (14, 0, -8)), (0.65, (20, 0, 10)), (1, (26, 0, 14))],
    "tube": [(0, LOW), (0.4, TUCKED), (1, TUCKED)], "tube_move": [(0, LOW_MOVE), (0.4, TUCKED_MOVE), (1, TUCKED_MOVE)],
    "free": [(0, (0,)), (0.3, (1,)), (1, (1,))], "left": [(0, SHOULDER), (1, SHOULDER)],
    "foot_left": still((-10, 9, 0)), "foot_right": [(0, (10, -4, 0)), (0.3, (10, -10, 0)), (0.45, (10, -4, 4)), (0.6, (10, -14, 0)), (0.75, (10, -4, 4)), (0.9, (10, -14, 0)), (1, (10, -14, 0))],
})


def charging(body, swing, beat):
    """The shoulder first, and the launcher behind."""
    return holds(body, {"tube": np.array(TUCKED, float) + (4 * beat, 0, 0), "tube_move": np.array(TUCKED_MOVE, float), "head": (26, 0, 16),
                        "free": np.array((1.0,)), "left": np.array(SHOULDER, float) + (0, 4 * swing, 0)})


CHARGE = 42
charge = held(who.gait(1.0, CHARGE * 2, 0.40, 2, 8, 11, 34.5, -28, 4, 9, 1.6, charging, (8, 16)), "tube", [(0, TUCKED_MOVE)])
# He ran somebody down: he stops with a foot behind him and gets up straight, or he would be all over them.
rammed = posed(1.0, {
    "torso": [(0, (-28, 0, -10)), (0.12, (-6, 0, 2)), (0.28, (10, 0, 6)), (0.6, (4, 0, 2)), (1, (-2, 0, 0))], "move": [(0, (0, 0, -6)), (0.16, (0, -8, -5)), (0.5, (0, -8, -4)), (1, OFF)],
    "head": [(0, (26, 0, 14)), (0.28, (-10, 0, -4)), (1, (0, 0, 0))],
    "tube": [(0, TUCKED), (0.4, TUCKED), (1, LOW)], "tube_move": [(0, TUCKED_MOVE), (0.4, TUCKED_MOVE), (1, LOW_MOVE)],
    "free": [(0, (1,)), (0.6, (1,)), (1, (0,))], "left": [(0, SHOULDER), (0.3, (-22, 14, 46)), (0.6, (-14, 15, 46)), (1, (-6, 18, 46))],
    "foot_left": [(0, (-10, 9, 0)), (1, (-11, 9, 0))], "foot_right": [(0, (10, -16, 0)), (0.6, (10, -16, 0)), (0.8, (11, -12, 3)), (1, (11, -8, 0))],
})
# He ran into a wall, and shakes his head.
dazed = posed(1.8, {
    "torso": [(0, (-30, 0, -10)), (0.08, (14, 0, 6)), (0.3, (-18, 5, 0)), (0.6, (-22, -5, 0)), (1, (-4, 0, 0))],
    "move": [(0, (0, 0, -7)), (0.08, (0, -7, -4)), (0.3, (0, -6, -9)), (0.7, (0, -5, -9)), (1, OFF)],
    "head": [(0, (20, 0, 0)), (0.08, (-22, 8, 0)), (0.3, (-18, 0, 22)), (0.45, (-18, 0, -22)), (0.6, (-18, 0, 20)), (0.75, (-14, 0, -12)), (1, (0, 0, 0))],
    "tube": [(0, TUCKED), (0.3, (-40, 0, -8)), (0.7, (-34, 0, -4)), (1, LOW)], "tube_move": [(0, TUCKED_MOVE), (0.3, (11, 0, -2)), (0.7, (10, 2, -2)), (1, LOW_MOVE)],
    "free": [(0, (1,)), (0.75, (1,)), (1, (0,))], "left": [(0, SHOULDER), (0.3, (-6, 14, 66)), (0.7, (-6, 14, 66)), (1, (-12, 14, 46))], **WIDE,
})
hurt = posed(0.14, {
    "torso": [(0, (8, -4, -12)), (1, (-2, 0, 0))], "move": [(0, (0, -2, -3)), (1, OFF)], "head": [(0, (-12, -8, 0)), (1, (0, 0, 0))],
    "tube": [(0, (12, 0, 40)), (1, LOW)], "tube_move": still(LOW_MOVE), **FEET,
})


def dying():
    """To the knees, and then forward on the face, with the tube beside it."""
    keys = {
        "torso": [(0, (8, 0, 0)), (0.25, (-12, 0, 0)), (0.5, (-4, 0, 0)), (0.78, (-82, 0, 4)), (0.84, (-78, 0, 4)), (1, (-82, 0, 5))],
        "head": [(0, (16, 0, 0)), (0.25, (-20, 0, 0)), (0.5, (14, 0, 0)), (0.8, (20, 0, 0)), (1, (16, 0, 34))],
        "leg_left": [(0, (8, 0, 0)), (0.25, (38, 0, 0)), (0.5, (12, 0, 0)), (0.78, (-4, 6, 0)), (1, (-6, 8, 0))],
        "shin_left": [(0, (-14, 0, 0)), (0.25, (-96, 0, 0)), (0.5, (-100, 0, 0)), (0.78, (-24, 0, 0)), (1, (-6, 0, 0))],
        "leg_right": [(0, (0, 0, 0)), (0.25, (32, 0, 0)), (0.5, (8, 0, 0)), (0.78, (2, -8, 0)), (1, (0, -12, 0))],
        "shin_right": [(0, (-14, 0, 0)), (0.25, (-94, 0, 0)), (0.5, (-96, 0, 0)), (0.78, (-30, 0, 0)), (1, (-14, 0, 0))],
        "arm_left": [(0, (50, 10, 0)), (0.3, (24, 16, 0)), (0.6, (80, 20, 0)), (0.8, (150, 24, 0)), (1, (160, 30, 0))], "forearm_left": [(0, (50, 0, 0)), (0.6, (40, 0, 0)), (1, (30, 0, 0))],
        "arm_right": [(0, (30, -10, 0)), (0.3, (16, -16, 0)), (0.6, (70, -26, 0)), (0.8, (120, -34, 0)), (1, (126, -46, 0))], "forearm_right": [(0, (60, 0, 0)), (0.6, (36, 0, 0)), (1, (26, 0, 0))],
    }
    moves = {"torso": [(0, (0, 0, -1)), (0.25, (0, 0, -16)), (0.5, (0, 0, -19)), (0.78, (0, 6, -30)), (1, (0, 6, -34))]}
    seconds, n = 2.1, 25
    moves["torso"] = posing.on_floor(parts[:-2], b.clip(seconds, keys, moves), "torso")
    line = lambda keys, at: np.array([np.interp(at, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(3)])
    # The tube slips out of the hands, and rolls aside.
    falls = [(0, (*LOW, *(np.array(TUBE) + LOW_MOVE))), (0.25, (-24, 30, 30, 22, 16, 26)), (0.45, (0, 84, 32, 31, 12, 6)), (1, (0, 88, 38, 35, 10, 3))]
    turns, ways = [], []
    corners = [np.array((x, y, z), float) for x in (-2, 2) for y in (-9, 25) for z in (-4.4, 14)]
    for i in range(n + 1):
        at = i / n
        body = posing.Body((0, 0, HIP), line(keys["torso"], at), line(moves["torso"], at))
        now = posing.between(falls, at)
        own, where = turned(*now[:3]), now[3:].copy()
        where[2] += max(0, -min((own @ c + where)[2] for c in corners))
        turns.append((at, tuple(posing.angles(body.turn.T @ own).tolist())))
        ways.append((at, body.turn.T @ (where - body.move - body.joint) + body.joint - np.array(TUBE, float)))
    for i in range(1, n + 1):                                         # the short way round
        before, now = np.array(turns[i - 1][1]), np.array(turns[i][1])
        turns[i] = turns[i][0], tuple((now + 360 * np.round((before - now) / 360)).tolist())
    keys["tube"] = turns
    return held(b.clip(seconds, keys, moves), "tube", ways)


clips = dict(stand=stand, walk=walk, run=run, startled=startled, brace=brace, lob=lob, wind_up=wind_up, swing=swing, hurt=hurt, lower=lower, charge=charge, rammed=rammed, dazed=dazed, die=dying())
for own in clips.values():
    own["tracks"].append({"part": "grasp", "keys": [[0, [90, 0, 0]]]})


def like_the_gun(x, y, z):
    """About as large as what he has in his hand, for the pictures of this file alone."""
    dx, dy, dz = x + 0.5 - TUBE[0], y - TUBE[1], z + 0.5 - TUBE[2]
    return EDGE if abs(dx) < 1.6 and -5 <= dy < 8 and 0 < dz < 5 or np.hypot(dx, dz - 1) < 2 and 6 <= dy < LONG else 0


if __name__ == "__main__":
    worn_over = armour()
    posing.save(b, Path(sys.argv[1]) / "npcs/rick", "rick", "Rick", parts + worn_over, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        parts[-1] = Part("grasp", (8, 0, 34), (18, 30, 47), TUBE, "tube").fill(like_the_gun)
        parts += worn_over
        for own in clips.values():
            own["tracks"].pop()
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("stand", 0, 215), ("startled", 0.35, 30)]
        views += [("walk", i / 6, 90) for i in range(3)] + [("run", i / 6, 90) for i in range(3)]
        views += [("brace", t, 330) for t in (0.4, 0.6, 1.0, 1.55)] + [("lob", 0.0, 330), ("lob", 0.4, 60)]
        views += [("wind_up", 0.9, 30), ("swing", 0.05, 60), ("swing", 0.2, 60), ("wind_up", 0.9, 90), ("swing", 0.2, 330), ("hurt", 0, 30)]
        views += [("lower", t, 330) for t in (0.3, 0.8)] + [("charge", t, 30) for t in (0.1, 0.6)] + [("charge", 0.3, 90), ("dazed", 0.7, 330)]
        views += [("die", t, 60) for t in (0.3, 0.8, 1.2, 1.5, 1.7, 2.1)]
        posing.sheet(sys.argv[2], parts, clips, views, 3, 110)
