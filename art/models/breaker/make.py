"""make.py PACK [PICTURE]: the breaker, a boss. Bare arms and a bare back, a plate of steel strapped to
his chest, a beard down to it, and a sledgehammer that nobody else could lift. He knows that, and takes his time.

His body comes from ../giant.py, the hammer in his hand from hammer.py and the pack. Run ../mending/mend.py after this:
the clip `mend` is lost when he is made anew."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from giant import ELBOW, GRIP, HIP, KNEE, SHOULDER, SIDE, Giant, by, held, in_torso
from posing import turned

him = Giant(53, ankles=True)
b = him.b
ink, pick, worn, Part = b.ink, b.pick, b.worn, b.Part

SKIN = [ink(178, 128, 104), ink(168, 119, 96), ink(186, 137, 112)]
DEEP = [ink(134, 90, 74), ink(126, 84, 68)]                           # where a muscle ends
SCAR = ink(206, 166, 148)
DIRT = [ink(108, 78, 62), ink(96, 70, 56)]
CLOTH = [ink(70, 48, 44), ink(62, 42, 40), ink(78, 54, 48)]           # trousers, once red
GRIME = [ink(44, 34, 32), ink(52, 40, 36)]
STRAP = [ink(42, 34, 28), ink(52, 42, 34)]
PLATE = [ink(116, 116, 112), ink(102, 104, 102), ink(126, 126, 120)]
RUST = [ink(132, 76, 40), ink(108, 62, 36)]
EDGE = ink(58, 58, 58)
RIVET = ink(168, 166, 156)
BOOT = [ink(38, 32, 28), ink(48, 40, 34)]
SOLE = ink(22, 20, 18)
BROW, EYE, WHITE = ink(66, 42, 32), ink(38, 28, 24), ink(182, 160, 140)
BEARD = [ink(98, 60, 40), ink(84, 50, 34), ink(110, 70, 46)]
STUBBLE = [ink(132, 98, 84), ink(120, 90, 78)]
WRAP = [ink(150, 140, 118), ink(134, 124, 104)]
WOOD = [ink(112, 80, 48), ink(98, 70, 42)]
IRON = [ink(80, 82, 86), ink(70, 72, 76), ink(92, 94, 98)]


def skin(is_line=False, share=0.05):
    if is_line:
        return pick(DEEP)
    return pick(DIRT) if b.rng.random() < share else pick(SKIN)


def torso(x, y, z, is_line):
    side = abs(x + 0.5)
    if z < 45:
        return pick(STRAP) if z >= 42 else worn(x, y, z, CLOTH, GRIME, 0.12)
    # The straps of the plate cross on his back.
    if y < 0 and abs(side - (z - 50) * 0.72) < 1.3 and z < 71:
        return pick(STRAP)
    if y >= 0 and z >= 66 and 6 < side < 9:
        return pick(STRAP)
    if y < 0 and 58 <= z < 60 and -11 <= x < -4 or y < 0 and x == 8 and 47 <= z < 54:
        return SCAR
    return skin(is_line)


def plate(x, y, z):
    """Bent around his chest, from the collar to the belly, of three pieces."""
    side = abs(x + 0.5)
    if not 47 <= z < 68 or side > 12.4 - max(0, 53 - z) * 0.7 or y < 2:
        return 0
    out, inside = in_torso(x, y, z, 2.0), in_torso(x, y, z, 0.2)
    if z >= 66 and side < 4 or out > 1 or inside <= 1:
        return 0
    if z in (53, 60) or z in (47, 67) or side > 11.6:
        return EDGE
    if z in (50, 57, 64) and int(side) in (4, 10):
        return RIVET
    if abs(side - 1) < 0.6 and z > 60:
        return EDGE
    dent = np.hypot(x - 5, z - 57) < 2 or np.hypot(x + 6, z - 63) < 1.6
    return EDGE if dent else pick(RUST) if b.rng.random() < 0.12 + (z in (52, 59)) * 0.4 else pick(PLATE)


def head(side, y, z, x):
    if z < 73:
        return pick(BEARD) if y > 1 else skin(side < 5 and z == 72)
    if y >= 5 and z in (77, 78):
        return skin()                                                 # the nose
    if y >= 3 and z == 79 and 1 < side < 3:
        return EYE if side < 2 else WHITE
    if y >= 3 and z == 80 and 0.9 < side < 3.8:
        return BROW
    if y >= 3 and z == 78 and 1 < side < 3:
        return pick(DEEP)
    if y >= 3 and z == 75 and side < 1:
        return pick(DEEP)                                             # his mouth
    if y > 0 and z < 77 and (z < 76 or side < 2.4 or side > 3.6):
        return pick(BEARD)
    if x == 2 and y > 0 and z >= 81:
        return SCAR
    if z >= 81 and y < 3 or y < 0 and z >= 76:
        return pick(STUBBLE)                                          # shorn
    return skin()


def arm(z, out, dx, dy):
    if z < 37:                                                        # four fingers, wrapped at the knuckles
        if z >= 35:
            return pick(WRAP)
        if dy > 1.5 or dx < -2:
            return pick(DEEP) if z % 2 == 0 else skin()
        return skin()
    if z < 45:
        return pick(WRAP) if (z + int(dx)) % 4 else pick(STRAP)
    if z in (60, 61) and out > 0.8 and dy > -3 or abs(dx) < 0.6 and 52 <= z < 60 and dy < -2:
        return pick(DEEP)
    return skin()


def leg(z, out, dx, dy):
    if z < 9:
        if z < 2:
            return SOLE
        return pick(PLATE) if dy > 6 and z < 6 else pick(STRAP) if z == 7 else pick(BOOT)
    if 17 <= z < 23 and dy > 1.5:
        return pick(STRAP) if z in (17, 22) else pick(GRIME)
    return worn(0, 0, z, CLOTH, GRIME, 0.3 if z < 16 else 0.12)


# What he has in his hands is the thing itself, see hammer.py. It points ahead at rest, and its joint is where his right
# hand is.
HAFT = (17, 0, GRIP)


def core(x, y, z):
    return pick(WOOD)


def like_the_hammer(x, y, z):
    """As large as what he has in his hands, for the pictures of this file alone."""
    dx, dz = x + 0.5 - HAFT[0], z + 0.5 - HAFT[2]
    if 37 <= y < 48 and abs(dx) < 4 and -8 <= dz < 8:
        return EDGE if abs(dz) > 6 else pick(IRON)
    return pick(WOOD) if -9 <= y < 50 and np.hypot(dx, dz) < 1.7 else 0


parts = [
    him.torso(torso),
    Part("plate", (-14, 2, 47), (14, 12, 68), (0, 0, 66), "torso").fill(plate),
    him.head(head),
    *him.limbs(arm, leg),
    Part("hammer", (16, -1, GRIP - 1), (18, 1, GRIP + 1), HAFT, "torso").fill(core),
    # Whatever is held points down in a hand that hangs, so this is turned by a right angle in every clip.
    Part("grasp", (16, -1, GRIP - 1), (18, 1, GRIP + 1), HAFT, "hammer", {"hand": HAFT}).fill(core),
]

def armour():
    """What he has on against rounds, all of it made by himself: iron over the shoulders, straps of leather with studs down
    the thighs, and a quilted vest below the plate. Filled last, so that the dirt on the others stays where it was."""
    hide, stitch = [ink(78, 52, 34), ink(68, 45, 30), ink(88, 60, 40)], ink(40, 27, 20)
    quilt, fold = [ink(66, 64, 66), ink(58, 57, 60), ink(74, 71, 72)], ink(40, 39, 42)
    chest = next(part for part in parts if part.name == "plate")

    def iron(rust):
        return pick(RUST) if b.rng.random() < rust else pick(PLATE)

    def sleeve(off, out, y, z):
        # Three plates of iron, each over the one below it, and leather down to the elbow.
        dome = (out / 9.2) ** 2 + (y / 9.0) ** 2 + ((z - 62) / 11.5) ** 2
        row = (z - 57) // 5
        if 57 <= z and out > -2 and dome <= 1 + 0.10 * (z % 5 == 2) and (off > 1 or z > 70):
            if dome < 0.62:
                return 0
            if (z - 57) % 5 == 0:
                return EDGE
            return RIVET if (z - 57) % 5 == 2 and int(abs(y)) == 4 and row < 3 else iron(0.12 + 0.3 * ((z - 57) % 5 == 1))
        if 52 <= z < 62 and off <= 1.1:
            return pick(STRAP) if z in (54, 55) else stitch if z == 52 or int(y + 20) % 4 == 0 else pick(hide)
        return 0

    def skirt(off, out, y, z):
        # Leather in strips, and iron before them, where his hands do not hang.
        around = np.degrees(np.arctan2(y, out))
        if z >= 39:
            return pick(STRAP) if off <= 1.2 and z < 41 else 0
        gap = int(around + 180) % 30 < 4
        low = 25 + (int(around + 180) // 30) % 2
        if 1.1 < off <= 2.3 and 28 <= z < 37 and 14 < around < 96:
            return EDGE if z in (28, 36) or not 21 < around < 89 else RIVET if z in (30, 34) and not 32 < around < 78 and 24 < around < 86 else iron(0.2)
        if z < low or off > 1.1 or gap:
            return 0
        return RIVET if z in (27, 32, 37) and 14 <= int(around + 180) % 30 < 21 else stitch if z == low else pick(hide)

    def undervest(x, y, z):
        side = abs(x + 0.5)
        if not 45 <= z < 68 or in_torso(x, y, z) <= 1 or in_torso(x, y, z, 1.0) > 1 or z >= 62 and side > 11:
            return 0
        if y >= 2 and chest.cells[tuple(np.array((x, y, z)) - chest.low)]:
            return 0
        # The straps of the plate are over it.
        if y < 0 and abs(side - (z - 50) * 0.72) < 1.5 or y >= 0 and z >= 66 and 6 < side < 9:
            return pick(STRAP)
        return fold if z in (45, 67) or int(side) % 5 == 4 or z % 6 == 0 else pick(quilt)

    return [*him.sleeves(sleeve), *him.skirts(skirt),
            Part("undervest", (-14, -12, 44), (14, 12, 69), (0, 0, 44), "torso").fill(undervest)]


LEFT = 15                                                             # so far along the haft his left hand is


CORNERS = [np.array((x, y, z), float) for x in (-4, 4) for y in (37, 47.5) for z in (-7.8, 7.8)]


def under(body, turn, grip):
    """How far the hammer would be in the floor."""
    return -min(body.at(turned(*turn) @ corner + grip)[2] for corner in CORNERS)


def holds(body, now):
    """Where the hammer is as seen from his torso: `hammer` turns it, `grip` is where his right
    fist is. The left one goes along, or where `left` says."""
    turn, grip = now.pop("hammer"), now.pop("grip")
    for _ in range(90):                                               # it stands on the floor, and not in it
        if under(body, turn, grip) <= 0:
            break
        turn = turn + np.array((1, 0, 0))
    at = turned(*turn) @ np.array((0, LEFT, 0), float) + grip
    free = now.pop("left", None)
    fists = {"right": (grip, (0.8, -0.7, -0.4)), "left": (at if free is None else free, (-0.8, -0.7, -0.4))}
    return {**now, "hammer": turn} | him.reaches(body, fists)


def grips(keys, n=24):
    """The way of the hammer, from where it is at rest."""
    return [(i / n, posing.between(keys, i / n) - np.array(HAFT, float)) for i in range(n + 1)]


def still(v):
    return [(0, v)]


def posed(seconds, keys, loop=False, poses=None):
    poses = poses or max(2, round(seconds * b.POSES))
    made = him.walker.posed(seconds, {k: list(v) for k, v in keys.items()}, loop, poses, holds)
    return held(made, "hammer", grips(keys["grip"], poses))


# Over his right shoulder, one hand on it and the other one free.
CARRIED, CARRY = (148, 0, 8), (10.5, 14, 66.5)
HANGS = (-19, 5, 35)
LOWERED, LOW = (24, 0, 62), (11, 13, 41)                              # across him, in both hands


def carried(lean, swings):
    def rest(body, swing, beat):
        now = {"hammer": np.array(CARRIED, float) + (2 * beat, 0, 0), "grip": np.array(CARRY, float), "head": (-lean * 0.7, 0, -3 * swing),
               "left": np.array(HANGS, float) + (0, -swings * swing, abs(swings * swing) * 0.3)}
        return holds(body, now)
    return rest


def charging(body, swing, beat):
    """The shoulder first, and the hammer dragged behind."""
    now = {"hammer": (-150 + 4 * beat, 0, 14), "grip": np.array((20, -10, 42), float), "head": (24, 0, 16), "left": np.array((-15, 15, 50), float) + (0, 6 * swing, 0)}
    return holds(body, now)


def fixed(clip, grip):
    return held(clip, "hammer", [(0, np.array(grip, float) - np.array(HAFT, float))])


WALK, RUN, CHARGE = 26, 33, 44                                        # voxels from one step to the next
walk = fixed(him.gait(1.0, WALK * 2, 0.62, 1, 4, 1.5, 37.6, -4, 3, 5, 0.8, carried(-4, 6)), CARRY)
run = fixed(him.gait(1.0, RUN * 2, 0.54, 1, 5, 4, 36.6, -9, 4, 8, 1.2, carried(-9, 10)), CARRY)
charge = fixed(him.gait(1.0, CHARGE * 2, 0.38, 2, 8, 12, 34.5, -30, 4, 10, 1.6, charging, (8, 16)), (20, -10, 42))
FEET = {"foot_left": still((-10, 4, 0)), "foot_right": still((10, -4, 0))}
WIDE = {"foot_left": still((-10, 10, 0)), "foot_right": still((11, -9, 0))}
OFF = (0, 0, -0.7)
HELD = {"hammer": still(CARRIED), "grip": still(CARRY)}

# Heavy on one leg, then on the other. He lets the hammer drop on his shoulder, and looks down at whoever is there.
stand = posed(10.0, {
    "torso": [(0, (-1, -2, 0)), (0.1, (1, -2, 5)), (0.25, (-1, -2, 5)), (0.38, (1, 2, 0)), (0.5, (-1, 2, 0)), (0.62, (2, 2, -6)), (0.8, (-1, 2, -6)), (0.92, (1, -2, 0)), (1, (-1, -2, 0))],
    "move": [(0, (2.2, 0, -0.8)), (0.12, (2.2, 0, -0.5)), (0.25, (2.2, 0, -0.8)), (0.38, (-2.2, 0, -0.6)), (0.62, (-2.2, 0, -0.5)), (0.8, (-2.2, 0, -0.8)), (0.92, (2.2, 0, -0.6)), (1, (2.2, 0, -0.8))],
    "head": [(0, (-5, 0, 0)), (0.1, (-5, 0, 24)), (0.26, (-5, 0, 24)), (0.36, (-3, 12, 4)), (0.42, (-3, -12, -4)), (0.5, (-6, 0, 0)), (0.62, (-5, 0, -26)), (0.8, (-5, 0, -26)), (0.92, (-5, 0, 0)), (1, (-5, 0, 0))],
    "hammer": [(0, CARRIED), (0.52, CARRIED), (0.56, (126, 0, 8)), (0.59, CARRIED), (0.61, (143, 0, 8)), (0.63, CARRIED), (1, CARRIED)],
    "grip": still(CARRY), "left": [(0, HANGS), (0.5, (-20, 4, 36)), (1, HANGS)], **FEET,
}, True, 60)
startled = posed(0.6, {
    "torso": [(0, (-3, 0, 0)), (0.5, (5, 0, 10)), (1, (-4, 0, 0))], "move": [(0, OFF), (1, OFF)], "head": [(0, (0, 0, 0)), (0.5, (10, 0, -8)), (1, (-4, 0, 0))],
    **HELD, "left": [(0, HANGS), (0.6, (-20, 14, 48)), (1, (-18, 10, 40))], **FEET,
})
# Off his shoulder and up behind his head, in the one hand, and then down across him from his right to his left. What
# comes first all the way is a face of the hammer: `TILT` turns the plane that it goes round in, not the hammer in it.
TILT = 24
COCKED, COCK = (138, TILT, 0), (21, 8, 79)
wind_up = posed(0.95, {
    "torso": [(0, (-2, 0, 0)), (0.35, (3, 0, -10)), (0.7, (9, 0, -28)), (1, (11, 0, -32))], "move": [(0, OFF), (0.7, (0, -3, -2)), (1, (0, -4, -3))],
    "head": [(0, (0, 0, 0)), (0.6, (-8, 0, 22)), (1, (-10, 0, 28))],
    "hammer": [(0, CARRIED), (0.35, (118, 10, 4)), (0.7, (132, TILT, 0)), (1, COCKED)], "grip": [(0, CARRY), (0.35, (17, 15, 71)), (0.7, (21, 9, 78)), (1, COCK)],
    "left": [(0, HANGS), (0.4, (-20, 18, 50)), (1, (-17, 24, 58))], **WIDE,
})
swing = posed(0.95, {
    "torso": [(0, (11, 0, -32)), (0.06, (0, 0, -10)), (0.12, (-12, 0, 10)), (0.2, (-24, 0, 22)), (0.5, (-22, 0, 20)), (1, (-2, 0, 0))],
    "move": [(0, (0, -4, -3)), (0.12, (0, 1, -4)), (0.2, (0, 3, -7)), (0.5, (0, 3, -6)), (1, OFF)],
    "head": [(0, (-10, 0, 28)), (0.12, (8, 0, -8)), (0.2, (16, 0, -14)), (0.5, (16, 0, -12)), (1, (0, 0, 0))],
    "hammer": [(0, COCKED), (0.06, (74, TILT, 0)), (0.12, (6, TILT, 0)), (0.2, (-42, TILT, 0)), (0.24, (-38, TILT, 0)), (0.28, (-42, TILT, 0)), (0.5, (-40, TILT, 0)), (0.78, (52, 8, 4)), (1, (128, 0, 8))],
    "grip": [(0, COCK), (0.06, (19, 19, 78)), (0.12, (14, 24, 62)), (0.2, (9, 20, 47)), (0.5, (9, 20, 47)), (0.78, (16, 18, 52)), (1, (14, 15, 64))],
    "left": [(0, (-17, 24, 58)), (0.12, (-24, 4, 46)), (0.2, (-25, -8, 44)), (0.5, (-24, -6, 42)), (1, HANGS)], **WIDE,
}, poses=38)
# He ran somebody down: he stops, a foot behind him, and takes the hammer up again.
rammed = posed(0.95, {
    "torso": [(0, (-30, 0, 0)), (0.14, (-8, 0, 6)), (0.3, (9, 0, 4)), (0.6, (4, 0, 0)), (1, (-2, 0, 0))], "move": [(0, (0, 0, -6)), (0.2, (0, -8, -5)), (0.45, (0, -8, -4)), (1, OFF)],
    "head": [(0, (24, 0, 16)), (0.3, (-8, 0, 0)), (1, (0, 0, 0))],
    "hammer": [(0, (210, 0, 14)), (0.3, (204, 0, 16)), (0.6, (160, 0, 34)), (0.85, (126, 0, 14)), (1, CARRIED)], "grip": [(0, (20, -10, 42)), (0.3, (22, -6, 42)), (0.6, (30, 8, 54)), (0.85, (17, 16, 70)), (1, CARRY)],
    "left": [(0, (-15, 15, 50)), (0.3, (-24, 14, 44)), (1, HANGS)],
    "foot_left": [(0, (-9, 9, 0)), (1, (-10, 4, 0))], "foot_right": [(0, (9, -16, 0)), (0.6, (9, -16, 0)), (0.8, (10, -9, 3)), (1, (10, -4, 0))],
})
# The charge. He roars, scrapes with a foot, and gets down.
brace = posed(1.0, {
    "torso": [(0, (-4, 0, 0)), (0.3, (16, 0, 0)), (0.55, (14, 0, 0)), (0.8, (-26, 0, 0)), (1, (-32, 0, 0))], "move": [(0, OFF), (0.3, (0, -1, -1)), (0.8, (0, -3, -6)), (1, (0, -4, -7))],
    "head": [(0, (0, 0, 0)), (0.3, (26, 0, 0)), (0.5, (24, 8, 0)), (0.55, (24, -8, 0)), (0.8, (20, 0, 0)), (1, (26, 0, 10))],
    "hammer": [(0, CARRIED), (0.15, (126, 0, 14)), (0.42, (160, 0, 34)), (1, (210, 0, 14))], "grip": [(0, CARRY), (0.15, (17, 16, 70)), (0.42, (30, 8, 54)), (1, (20, -10, 42))],
    "left": [(0, HANGS), (0.3, (-30, 6, 52)), (0.55, (-30, 4, 52)), (1, (-15, 15, 50))],
    "foot_left": still((-9, 9, 0)), "foot_right": [(0, (9, -5, 0)), (0.45, (9, -5, 0)), (0.52, (9, 2, 4)), (0.62, (9, -13, 0)), (0.7, (9, 0, 4)), (0.8, (9, -13, 0)), (1, (9, -13, 0))],
})
# Against the wall, back from it, and he shakes his head, down on one knee.
dazed = posed(2.4, {
    "torso": [(0, (-34, 0, 0)), (0.06, (18, 0, 8)), (0.2, (-26, 6, 0)), (0.5, (-34, -5, 0)), (0.75, (-30, 5, 0)), (1, (-8, 0, 0))],
    "move": [(0, (0, 0, -7)), (0.06, (0, -7, -4)), (0.2, (0, -6, -13)), (0.75, (0, -5, -14)), (1, (0, 0, -3))],
    "head": [(0, (20, 0, 0)), (0.06, (-24, 10, 0)), (0.2, (-22, 0, 0)), (0.35, (-20, 0, 26)), (0.45, (-20, 0, -26)), (0.55, (-20, 0, 26)), (0.65, (-20, 0, -20)), (0.8, (-14, 0, 0)), (1, (4, 0, 0))],
    "hammer": [(0, (-150, 0, 14)), (0.2, (-28, 0, 10)), (0.75, (-26, 0, 10)), (1, LOWERED)], "grip": [(0, (20, -10, 42)), (0.2, (19, 14, 40)), (0.75, (19, 14, 40)), (1, LOW)],
    "left": [(0, (-15, 15, 50)), (0.06, (-28, 6, 50)), (0.2, (-9, 15, 66)), (0.75, (-9, 15, 66)), (1, (-4, 18, 42))],
    "foot_left": [(0, (-8, 10, 0)), (0.2, (-9, 12, 0)), (1, (-10, 6, 0))], "foot_right": [(0, (9, -12, 0)), (0.2, (9, -14, 0)), (1, (10, -6, 0))],
})
hurt = posed(0.14, {
    "torso": [(0, (9, 4, 12)), (1, (-2, 0, 0))], "move": [(0, (0, -2, -3)), (1, OFF)], "head": [(0, (-14, 8, 6)), (1, (0, 0, 0))],
    **HELD, "left": [(0, (-22, 12, 46)), (1, HANGS)], **FEET,
})


def dying():
    """One knee, both knees, and then the whole length of him."""
    keys = {
        "torso": [(0, (6, 0, 0)), (0.2, (-20, 6, 0)), (0.45, (-10, -3, 0)), (0.55, (-8, 0, 0)), (0.8, (-84, 0, 3)), (0.86, (-80, 0, 3)), (1, (-86, 0, 4))],
        "head": [(0, (14, 0, 0)), (0.2, (-20, 0, 0)), (0.5, (18, 8, 0)), (0.8, (20, 0, 0)), (1, (16, 0, 50))],
        "leg_left": [(0, (8, 0, 0)), (0.2, (74, 0, 0)), (0.45, (14, 0, 0)), (0.55, (10, 0, 0)), (0.8, (2, 5, 0)), (1, (0, 7, 0))],
        "shin_left": [(0, (-14, 0, 0)), (0.2, (-62, 0, 0)), (0.45, (-96, 0, 0)), (0.55, (-98, 0, 0)), (0.8, (-34, 0, 0)), (1, (-6, 0, 0))],
        "leg_right": [(0, (0, 0, 0)), (0.2, (16, 0, 0)), (0.45, (8, 0, 0)), (0.55, (4, 0, 0)), (0.8, (0, -5, 0)), (1, (-2, -7, 0))],
        "shin_right": [(0, (-14, 0, 0)), (0.2, (-92, 0, 0)), (0.45, (-94, 0, 0)), (0.55, (-94, 0, 0)), (0.8, (-38, 0, 0)), (1, (-6, 0, 0))],
        "arm_left": [(0, (30, 20, 0)), (0.2, (40, 10, 0)), (0.5, (4, 16, 0)), (0.8, (164, 34, 0)), (1, (176, 30, 0))], "forearm_left": [(0, (40, 0, 0)), (0.5, (12, 0, 0)), (0.8, (4, 0, 0)), (1, (4, 0, 0))],
        "arm_right": [(0, (30, -20, 0)), (0.2, (36, -10, 0)), (0.5, (4, -16, 0)), (0.7, (30, -36, 0)), (0.8, (4, -40, 0)), (1, (0, -34, 0))], "forearm_right": [(0, (50, 0, 0)), (0.5, (12, 0, 0)), (0.7, (4, 0, 0)), (1, (2, 0, 0))],
        "hammer": [(0, (60, 0, 0)), (0.2, (-20, 0, 0)), (0.45, (-10, 0, -30)), (0.6, (-10, 0, -40)), (0.8, (78, 0, -50)), (1, (86, 0, -50))],
    }
    moves = {"torso": [(0, (0, 0, -1)), (0.2, (0, 0, -16)), (0.45, (0, 0, -19)), (0.55, (0, 0, -19)), (0.8, (0, -4, -31)), (0.86, (0, -4, -30)), (1, (0, -4, -31.5))]}
    grip = [(0, (17, 12, 48)), (0.2, (22, 14, 30)), (0.45, (29, 14, 24)), (0.6, (31, 14, 24)), (0.8, (33, 3, 40)), (1, (33, 7, 40))]
    others = {k: v for k, v in keys.items() if k != "hammer"}
    moves["torso"] = posing.on_floor(parts[:-2], b.clip(2.0, others, moves), "torso")
    # The hammer falls beside him, and stays on the floor.
    line = lambda keys, at: np.array([np.interp(at, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(3)])
    n, turns, ways = 24, [], []
    for i in range(n + 1):
        at = i / n
        body = posing.Body((0, 0, HIP), line(keys["torso"], at), line(moves["torso"], at))
        turn, where = line(keys["hammer"], at), line(grip, at)
        where = where + body.turn.T @ np.array((0, 0, max(0, under(body, turn, where))))
        turns.append((at, tuple(turn.tolist())))
        ways.append((at, where - np.array(HAFT, float)))
    keys["hammer"] = turns
    return held(b.clip(2.0, keys, moves), "hammer", ways)


clips = dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=wind_up, swing=swing, rammed=rammed, brace=brace, charge=charge, dazed=dazed, hurt=hurt, die=dying())
for own in clips.values():
    own["tracks"].append({"part": "grasp", "keys": [[0, [90, 0, 0]]]})

if __name__ == "__main__":
    worn_over = armour()
    posing.save(b, Path(sys.argv[1]) / "npcs/breaker", "breaker", "Breaker", parts + worn_over, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        parts[-1] = Part("grasp", (11, -9, GRIP - 9), (23, 50, GRIP + 9), HAFT, "hammer").fill(like_the_hammer)
        parts += worn_over
        for own in clips.values():
            own["tracks"].pop()
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("stand", 0, 215), ("startled", 0.3, 30)]
        views += [("walk", i / 6, 90) for i in range(6)] + [("charge", i / 6, 90) for i in range(6)]
        views += [("wind_up", 0.95, 0), ("wind_up", 0.95, 90), ("swing", 0.1, 30), ("swing", 0.24, 0), ("brace", 0.35, 60), ("brace", 1.0, 60)]
        views += [("dazed", t, 60) for t in (0.15, 0.6, 1.2)] + [("run", 0.1, 60), ("run", 0.4, 60), ("hurt", 0.05, 60)]
        views += [("die", t, 60) for t in (0.3, 0.7, 1.05, 1.4, 1.65, 2.0)]
        posing.sheet(sys.argv[2], parts, clips, views, 4, 104)
